//! lintel against a real X server: each test starts its own Xvfb
//! (`-displayfd`), runs the window manager in-process, and plays the
//! programs with protolith connections of their own. What is checked is
//! what the server says: parents, positions, sizes, properties.
//!
//! Skips without Xvfb unless `LINTEL_REQUIRE_XVFB` is set (as in CI).

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use lintel::wm::{Place, Wm, BORDER, TITLE};
use protolith::x11::proto::event::{Event as Wire, InputEvent, RawEvent};
use protolith::x11::proto::request as req;
use protolith::x11::{Connection, Event, Modifiers, MouseButton, MouseButtons, WindowId, WindowOptions};
use protolith::Rect;

struct Xvfb {
    child: Child,
    display: String,
}

impl Drop for Xvfb {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn xvfb() -> Option<Xvfb> {
    let spawned =
        Command::new("Xvfb").args(["-displayfd", "1", "-screen", "0", "1024x768x24", "-nolisten", "tcp"]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            assert!(std::env::var_os("LINTEL_REQUIRE_XVFB").is_none(), "Xvfb is required: {e}");
            eprintln!("skipping: no Xvfb ({e})");
            return None;
        }
    };
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).expect("Xvfb display number");
    Some(Xvfb { child, display: format!(":{}", line.trim()) })
}

fn connect(x: &Xvfb) -> Connection {
    Connection::open_display(&x.display, None).expect("connect")
}

/// Run the window manager until `done` holds (or fail after 5 s).
fn run_until(wm: &mut Wm, what: &str, mut done: impl FnMut(&mut Wm) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done(wm) {
        assert!(Instant::now() < deadline, "timed out: {what}");
        wm.step(Some(Duration::from_millis(10))).expect("step");
    }
}

/// Let everything in flight land: the WM's requests, the programs'.
fn settle(wm: &mut Wm, apps: &mut [&mut Connection]) {
    for _ in 0..5 {
        wm.step(Some(Duration::from_millis(10))).unwrap();
        for a in apps.iter_mut() {
            while a.poll_event().unwrap().is_some() {}
        }
    }
    wm.conn.client().sync().unwrap();
}

/// A program's window, mapped, managed.
fn open_app(wm: &mut Wm, app: &mut Connection, opts: WindowOptions) -> WindowId {
    let w = app.create_window(opts).unwrap();
    run_until(wm, "the window managed", |wm| wm.client(w.xid()).is_some());
    settle(wm, &mut [app]);
    w
}

fn parent_of(conn: &mut Connection, w: u32) -> u32 {
    let reply = conn.client().round_trip(&req::query_tree(w)).unwrap();
    req::parse_query_tree(&reply).unwrap().parent
}

/// Where a window is on the screen and how big, as the server has it.
fn on_screen(app: &mut Connection, w: WindowId) -> Rect {
    let (x, y) = app.window_position(w).unwrap();
    let reply = app.client().round_trip(&req::get_geometry(w.xid())).unwrap();
    let g = req::parse_geometry(&reply).unwrap();
    Rect::new(x, y, u32::from(g.width), u32::from(g.height))
}

/// Press on a window's title bar at `at` (bar coordinates), move the
/// pointer to `to` (screen coordinates) in steps, release.
fn drag_bar(wm: &mut Wm, app: &mut Connection, w: WindowId, at: (i32, i32), to: (i32, i32)) {
    // Each press a second after the last: no double clicks.
    static CLOCK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100_000);
    let time = CLOCK.fetch_add(1000, std::sync::atomic::Ordering::Relaxed);
    let r = wm.client(w.xid()).unwrap().rect;
    let bar = bar_of(wm, w);
    let from = (r.x + BORDER as i32 + at.0, r.y + BORDER as i32 + at.1);
    let button = |pressed, (root_x, root_y): (i32, i32)| Event::Button {
        window: bar,
        button: MouseButton::Left,
        pressed,
        x: at.0,
        y: at.1,
        root_x,
        root_y,
        modifiers: Modifiers::default(),
        time,
    };
    wm.handle(button(true, from));
    for k in 1..=6 {
        let p = (from.0 + (to.0 - from.0) * k / 6, from.1 + (to.1 - from.1) * k / 6);
        wm.handle(Event::Motion {
            window: bar,
            x: 0,
            y: 0,
            root_x: p.0,
            root_y: p.1,
            buttons: MouseButtons { left: true, ..Default::default() },
            modifiers: Modifiers::default(),
        });
    }
    wm.handle(button(false, to));
    settle(wm, &mut [app]);
}

/// The title bar: the frame's protolith child.
fn bar_of(wm: &mut Wm, w: WindowId) -> WindowId {
    let frame = wm.client(w.xid()).unwrap().frame;
    let reply = wm.conn.client().round_trip(&req::query_tree(frame)).unwrap();
    let kids = req::parse_query_tree(&reply).unwrap().children;
    WindowId::from_xid(*kids.iter().find(|k| **k != w.xid()).expect("a bar"))
}

fn click_bar(wm: &mut Wm, w: WindowId, at: (i32, i32), time: u32) {
    let bar = bar_of(wm, w);
    for pressed in [true, false] {
        wm.handle(Event::Button {
            window: bar,
            button: MouseButton::Left,
            pressed,
            x: at.0,
            y: at.1,
            root_x: 0,
            root_y: 0,
            modifiers: Modifiers::default(),
            time,
        });
    }
}

const SCREEN: Rect = Rect::new(0, 0, 1024, 768);
const B: i32 = BORDER as i32;
const T: i32 = TITLE as i32;

#[test]
fn frames_a_window_titles_it_and_gives_it_the_keyboard() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    match Wm::new(connect(&x)) {
        Err(e) => assert!(e.to_string().contains("another window manager"), "{e}"),
        Ok(_) => panic!("two window managers"),
    }
    let mut app = connect(&x);
    assert!(app.has_window_manager());
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("Hello"));
    let c = wm.client(w.xid()).unwrap();
    assert_eq!((c.place, c.title.as_str()), (Place::Floating, "Hello"));
    let frame = c.frame;
    assert_eq!(parent_of(&mut app, w.xid()), frame, "reparented into the frame");
    let f = c.rect;
    assert_eq!((f.width, f.height), (200 + 2 * BORDER, 100 + 2 * BORDER + TITLE));
    assert_eq!(on_screen(&mut app, w), Rect::new(f.x + B, f.y + B + T, 200, 100));
    // The title bar is drawn, in the focused color.
    let bar = bar_of(&mut wm, w);
    let px = wm.conn.read_pixels(bar, Rect::new(0, 0, 2, 2)).unwrap();
    assert_eq!(px[0] & 0xffffff, 0x2f5574);
    // The keyboard is the program's.
    let reply = app.client().round_trip(&req::get_input_focus()).unwrap();
    assert_eq!(u32::from_le_bytes(reply[8..12].try_into().unwrap()), w.xid());
    // EWMH: the WM names itself; the window is listed and active.
    let root = app.root();
    let atom = |app: &mut Connection, n: &str| req::parse_intern_atom(&app.client().round_trip(&req::intern_atom(n, false)).unwrap()).unwrap();
    let prop =
        |app: &mut Connection, w: u32, a: u32| req::parse_property(&app.client().round_trip(&req::get_property(false, w, a, 0, 0, 64)).unwrap()).unwrap();
    let check = atom(&mut app, "_NET_SUPPORTING_WM_CHECK");
    let check_win = prop(&mut app, root, check).as_u32s().unwrap()[0];
    let name = atom(&mut app, "_NET_WM_NAME");
    assert_eq!(prop(&mut app, check_win, name).value, b"lintel");
    let list = atom(&mut app, "_NET_CLIENT_LIST");
    assert_eq!(prop(&mut app, root, list).as_u32s().unwrap(), [w.xid()]);
    let active = atom(&mut app, "_NET_ACTIVE_WINDOW");
    assert_eq!(prop(&mut app, root, active).as_u32s().unwrap(), [w.xid()]);
    let extents = atom(&mut app, "_NET_FRAME_EXTENTS");
    assert_eq!(prop(&mut app, w.xid(), extents).as_u32s().unwrap(), [BORDER, BORDER, BORDER + TITLE, BORDER]);
}

#[test]
fn dragging_to_the_edges_tiles_and_dragging_away_floats_again() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let a = open_app(&mut wm, &mut app, WindowOptions::new(300, 200).title("A"));
    // To the left edge: the left half.
    drag_bar(&mut wm, &mut app, a, (40, 8), (0, 400));
    assert_eq!(wm.client(a.xid()).unwrap().place, Place::Tiled);
    assert_eq!(wm.client(a.xid()).unwrap().rect, Rect::new(0, 0, 512, 768));
    assert_eq!(on_screen(&mut app, a), Rect::new(B, B + T, 512 - 2 * BORDER, 768 - 2 * BORDER - TITLE), "the program was resized too");
    // Another, dropped near the tiled one's right edge... no: its bottom edge.
    let b = open_app(&mut wm, &mut app, WindowOptions::new(300, 200).title("B"));
    drag_bar(&mut wm, &mut app, b, (40, 8), (250, 750));
    assert_eq!(wm.client(a.xid()).unwrap().rect, Rect::new(0, 0, 512, 384), "the tiled one keeps the top half");
    assert_eq!(wm.client(b.xid()).unwrap().rect, Rect::new(0, 384, 512, 384));
    assert_eq!(wm.client(b.xid()).unwrap().place, Place::Tiled);
    // B to the top right corner: a quarter.
    drag_bar(&mut wm, &mut app, b, (40, 8), (1023, 5));
    assert_eq!(wm.client(b.xid()).unwrap().rect, Rect::new(512, 0, 512, 384));
    // A off its tile: floating, at its old size, still under the pointer.
    drag_bar(&mut wm, &mut app, a, (40, 8), (600, 500));
    let ca = wm.client(a.xid()).unwrap();
    assert_eq!(ca.place, Place::Floating);
    assert_eq!((ca.rect.width, ca.rect.height), (300 + 2 * BORDER, 200 + 2 * BORDER + TITLE));
    assert!(ca.rect.contains(600, 500), "under the pointer: {:?}", ca.rect);
    assert_eq!(on_screen(&mut app, a).width, 300);
    // To the top: maximized; a double click on the bar restores it.
    drag_bar(&mut wm, &mut app, a, (40, 8), (500, 0));
    assert_eq!((wm.client(a.xid()).unwrap().place, wm.client(a.xid()).unwrap().rect), (Place::Maximized, SCREEN));
    click_bar(&mut wm, a, (40, 8), 5000);
    click_bar(&mut wm, a, (40, 8), 5200);
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(wm.client(a.xid()).unwrap().place, Place::Floating);
    // The maximize button maximizes.
    let w = wm.client(a.xid()).unwrap().rect.width as i32 - 2 * B;
    click_bar(&mut wm, a, (w - 3 - 14 - 2 - 7, 9), 9000);
    assert_eq!(wm.client(a.xid()).unwrap().place, Place::Maximized);
    // Again (the bar is wider now): restored.
    let w = wm.client(a.xid()).unwrap().rect.width as i32 - 2 * B;
    click_bar(&mut wm, a, (w - 3 - 14 - 2 - 7, 9), 12000);
    assert_eq!(wm.client(a.xid()).unwrap().place, Place::Floating);
    // A plain drop in the middle of the screen moves a floating window, no more.
    let before = wm.client(a.xid()).unwrap().rect;
    drag_bar(&mut wm, &mut app, a, (40, 8), (before.x + B + 40 + 100, before.y + B + 8 + 50));
    let after = wm.client(a.xid()).unwrap().rect;
    assert_eq!((after.x, after.y, after.width), (before.x + 100, before.y + 50, before.width));
    assert_eq!(wm.preview_at, None, "the outline is gone");
}

#[test]
fn the_outline_shows_where_a_drop_will_land() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let a = open_app(&mut wm, &mut app, WindowOptions::new(300, 200).title("A"));
    let c = wm.client(a.xid()).unwrap().rect;
    let bar = bar_of(&mut wm, a);
    let from = (c.x + B + 40, c.y + B + 8);
    let press = Event::Button {
        window: bar,
        button: MouseButton::Left,
        pressed: true,
        x: 40,
        y: 8,
        root_x: from.0,
        root_y: from.1,
        modifiers: Modifiers::default(),
        time: 1,
    };
    wm.handle(press);
    let motion =
        |p: (i32, i32)| Event::Motion { window: bar, x: 0, y: 0, root_x: p.0, root_y: p.1, buttons: MouseButtons::default(), modifiers: Modifiers::default() };
    wm.handle(motion((from.0 + 50, from.1)));
    assert_eq!(wm.preview_at, None, "in the open: nothing");
    wm.handle(motion((1023, 300)));
    assert_eq!(wm.preview_at, Some(Rect::new(512, 0, 512, 768)));
    settle(&mut wm, &mut [&mut app]);
    // The outline is on the screen, as four bars above everything.
    let root = app.root();
    let reply = app.client().round_trip(&req::query_tree(root)).unwrap();
    let top: Vec<u32> = req::parse_query_tree(&reply).unwrap().children.into_iter().rev().take(4).collect();
    for w in top {
        let reply = app.client().round_trip(&req::get_window_attributes(w)).unwrap();
        assert_eq!(req::parse_window_attributes(&reply).unwrap().map_state, req::MapState::Viewable);
    }
}

#[test]
fn programs_move_and_resize_themselves_only_while_floating() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("self-sizing"));
    app.set_size(w, 250, 120).unwrap();
    app.set_position(w, 100, 90).unwrap();
    settle(&mut wm, &mut [&mut app]);
    // protolith asks for static gravity: the position is the window's own.
    assert_eq!(on_screen(&mut app, w), Rect::new(100, 90, 250, 120));
    assert_eq!(wm.client(w.xid()).unwrap().rect, Rect::new(100 - B, 90 - B - T, 250 + 2 * BORDER, 120 + 2 * BORDER + TITLE));
    // Tiled: refused (and told where it is).
    drag_bar(&mut wm, &mut app, w, (40, 8), (0, 300));
    let tiled = on_screen(&mut app, w);
    app.set_size(w, 50, 50).unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(on_screen(&mut app, w), tiled);
}

#[test]
fn undecorated_windows_get_no_bar_and_go_exactly_where_they_ask() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    // As phonolite's windows are: no decorations, a position.
    let w = open_app(&mut wm, &mut app, WindowOptions::new(275, 116).decorations(false).position(300, 200));
    let frame = wm.client(w.xid()).unwrap().frame;
    let reply = app.client().round_trip(&req::query_tree(frame)).unwrap();
    assert_eq!(req::parse_query_tree(&reply).unwrap().children, [w.xid()], "no bar");
    assert_eq!(on_screen(&mut app, w), Rect::new(300, 200, 275, 116));
    app.set_position(w, 310, 220).unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(on_screen(&mut app, w), Rect::new(310, 220, 275, 116));
}

#[test]
fn closing_asks_politely_and_a_withdrawn_window_is_let_go() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("Bye"));
    // The close button: WM_DELETE_WINDOW, which protolith reports.
    let width = wm.client(w.xid()).unwrap().rect.width as i32 - 2 * B;
    click_bar(&mut wm, w, (width - 3 - 7, 9), 100);
    settle(&mut wm, &mut []);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(Event::CloseRequested { window }) = app.wait_event_timeout(Duration::from_millis(50)).unwrap() {
            assert_eq!(window, w);
            break;
        }
        assert!(Instant::now() < deadline, "no close request");
    }
    // The program hides the window: lintel lets it go, back to the root.
    app.hide(w).unwrap();
    run_until(&mut wm, "unmanaged", |wm| wm.client(w.xid()).is_none());
    settle(&mut wm, &mut [&mut app]);
    let root = app.root();
    assert_eq!(parent_of(&mut app, w.xid()), root);
    // Shown again: managed again.
    app.show(w).unwrap();
    run_until(&mut wm, "managed again", |wm| wm.client(w.xid()).is_some());
    // Destroyed: its frame goes too.
    let frame = wm.client(w.xid()).unwrap().frame;
    app.destroy_window(w).unwrap();
    run_until(&mut wm, "unmanaged after destruction", |wm| wm.client(w.xid()).is_none());
    settle(&mut wm, &mut [&mut app]);
    assert!(app.client().round_trip(&req::get_geometry(frame)).is_err(), "the frame is destroyed");
}

#[test]
fn a_full_screen_request_and_the_keyboard_shortcuts() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("Video"));
    let atom = |app: &mut Connection, n: &str| req::parse_intern_atom(&app.client().round_trip(&req::intern_atom(n, false)).unwrap()).unwrap();
    let (state, full) = (atom(&mut app, "_NET_WM_STATE"), atom(&mut app, "_NET_WM_STATE_FULLSCREEN"));
    let root = app.root();
    let ask = |app: &mut Connection, action: u32| {
        let m = req::client_message(w.xid(), state, [action, full, 0, 1, 0]);
        app.client().send(&req::send_event(false, root, (1 << 19) | (1 << 20), &m)).unwrap();
        app.client().flush().unwrap();
    };
    ask(&mut app, 1);
    run_until(&mut wm, "full screen", |wm| wm.client(w.xid()).unwrap().place == Place::Fullscreen);
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(on_screen(&mut app, w), SCREEN, "the whole screen, no frame");
    ask(&mut app, 0);
    run_until(&mut wm, "back", |wm| wm.client(w.xid()).unwrap().place == Place::Floating);
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(on_screen(&mut app, w).width, 200);
    // Super+Right: the right half. Super+Down: floating again.
    let key = |wm: &mut Wm, sym: u32, state: u16| {
        let (code, _) = wm.conn.keymap().keycode_for(sym).expect("a keycode");
        let i = InputEvent { detail: code, time: 0, root, event: root, child: 0, root_x: 0, root_y: 0, x: 0, y: 0, state };
        wm.handle(Event::Foreign(Wire { event: RawEvent::KeyPress(i), send_event: false, sequence: None }));
    };
    key(&mut wm, 0xff53, 0x40);
    assert_eq!(wm.client(w.xid()).unwrap().rect, Rect::new(512, 0, 512, 768));
    key(&mut wm, 0xff54, 0x40 | 0x10); // with Num Lock on
    assert_eq!(wm.client(w.xid()).unwrap().place, Place::Floating);
}

#[test]
fn when_lintel_goes_its_windows_stay() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("Survivor"));
    drop(wm);
    let root = app.root();
    let deadline = Instant::now() + Duration::from_secs(5);
    while parent_of(&mut app, w.xid()) != root {
        assert!(Instant::now() < deadline, "not back on the root");
        std::thread::sleep(Duration::from_millis(20));
    }
    // And a new lintel takes it over again.
    let mut wm = Wm::new(connect(&x)).unwrap();
    assert!(wm.client(w.xid()).is_some(), "adopted");
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(parent_of(&mut app, w.xid()), wm.client(w.xid()).unwrap().frame);
}

/// Real input, through XTEST: `xdotool` with these arguments.
fn xdotool(x: &Xvfb, args: &str) {
    let ok = Command::new("xdotool").env("DISPLAY", &x.display).args(args.split_whitespace()).status().is_ok_and(|s| s.success());
    assert!(ok, "xdotool {args}");
}

fn have_xdotool(x: &Xvfb) -> bool {
    let have = Command::new("xdotool").env("DISPLAY", &x.display).arg("version").stdout(Stdio::null()).status().is_ok_and(|s| s.success());
    assert!(have || std::env::var_os("LINTEL_REQUIRE_XVFB").is_none(), "xdotool is required");
    have
}

#[test]
fn real_pointer_and_keyboard() {
    let Some(x) = xvfb() else { return };
    // Xvfb resets when its last client leaves; the xdotool probe must not be that client, so hold a connection for the whole test.
    let _hold = connect(&x);
    if !have_xdotool(&x) {
        return;
    }
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let a = open_app(&mut wm, &mut app, WindowOptions::new(300, 200).title("A"));
    let b = open_app(&mut wm, &mut app, WindowOptions::new(300, 200).title("B"));
    assert_eq!(wm.focused, Some(b.xid()));
    // A click in A's content focuses A, and A still gets the click.
    let ra = wm.client(a.xid()).unwrap().inner();
    let rb = wm.client(b.xid()).unwrap().rect;
    let spot = (ra.x + 5, ra.y + ra.height as i32 - 5);
    assert!(!rb.contains(spot.0, spot.1), "a spot of A not under B");
    xdotool(&x, &format!("mousemove {} {} click 1", spot.0, spot.1));
    run_until(&mut wm, "A focused by a click", |wm| wm.focused == Some(a.xid()));
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match app.wait_event_timeout(Duration::from_millis(50)).unwrap() {
            Some(Event::Button { window, pressed: true, .. }) => {
                assert_eq!(window, a);
                break;
            }
            _ => assert!(Instant::now() < deadline, "the click was not passed on"),
        }
        wm.step(Some(Duration::from_millis(5))).unwrap();
    }
    // Super+Left: A to the left half.
    xdotool(&x, "key super+Left");
    run_until(&mut wm, "A tiled left", |wm| wm.client(a.xid()).unwrap().rect == Rect::new(0, 0, 512, 768));
    // B by its title bar to the right edge.
    // (A, tiled and on top, covers B's left part: take B by its right.)
    let rb = wm.client(b.xid()).unwrap().rect;
    let grab = (rb.x + rb.width as i32 - 70, rb.y + 10);
    assert!(grab.0 >= 512, "on B's visible part");
    xdotool(&x, &format!("mousemove {} {} mousedown 1", grab.0, grab.1));
    for k in 1..=4 {
        xdotool(&x, &format!("mousemove {} {}", grab.0 + (1023 - grab.0) * k / 4, 300));
    }
    xdotool(&x, "mouseup 1");
    run_until(&mut wm, "B tiled right", |wm| wm.client(b.xid()).unwrap().rect == Rect::new(512, 0, 512, 768));
    // Super+Down floats A again; its bottom right corner resizes it.
    xdotool(&x, &format!("mousemove {} {} click 1", 100, 100));
    run_until(&mut wm, "A focused", |wm| wm.focused == Some(a.xid()));
    xdotool(&x, "key super+Down");
    run_until(&mut wm, "A floating", |wm| wm.client(a.xid()).unwrap().place == Place::Floating);
    let r = wm.client(a.xid()).unwrap().rect;
    let corner = (r.x + r.width as i32 - 1, r.y + r.height as i32 - 1);
    xdotool(&x, &format!("mousemove {} {} mousedown 1 mousemove {} {} mouseup 1", corner.0, corner.1, corner.0 + 50, corner.1 + 30));
    run_until(&mut wm, "A resized", |wm| wm.client(a.xid()).unwrap().rect.width == r.width + 50);
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(on_screen(&mut app, a).height, 200 + 30);
    // Alt+Tab: the other window.
    xdotool(&x, "key alt+Tab");
    run_until(&mut wm, "B focused by Alt+Tab", |wm| wm.focused == Some(b.xid()));
}

#[test]
fn a_moved_window_is_told_where_it_is_on_the_screen() {
    // ICCCM 4.1.5: moved without being resized, a framed window hears of
    // it only from the window manager — a synthetic ConfigureNotify in
    // screen coordinates. Toolkits place their popups by it.
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut raw = protolith::x11::Client::connect(&protolith::x11::DisplayName::parse(&x.display).unwrap(), None).unwrap();
    let win = raw.generate_id().unwrap();
    let root = raw.screen().root;
    let attrs = req::WindowAttributes { event_mask: Some(1 << 17), ..Default::default() }; // StructureNotify
    let cw = req::CreateWindow {
        wid: win,
        parent: root,
        depth: 0,
        x: 0,
        y: 0,
        width: 120,
        height: 80,
        border_width: 0,
        class: req::WindowClass::InputOutput,
        visual: 0,
        attributes: attrs,
    };
    raw.send(&req::create_window(&cw)).unwrap();
    raw.send(&req::map_window(win)).unwrap();
    raw.flush().unwrap();
    run_until(&mut wm, "managed", |wm| wm.client(win).is_some());
    let w = WindowId::from_xid(win);
    let mut dummy = connect(&x);
    drag_bar(&mut wm, &mut dummy, w, (40, 8), (600, 400));
    let inner = wm.client(win).unwrap().inner();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        assert!(Instant::now() < deadline, "no synthetic ConfigureNotify at {inner:?}");
        let Some(protolith::x11::Message::Event(e)) = raw.wait_message(Some(Duration::from_millis(50))).unwrap() else { continue };
        if let RawEvent::ConfigureNotify { window, x, y, width, height } = e.event {
            if e.send_event && window == win && (i32::from(x), i32::from(y)) == (inner.x, inner.y) {
                assert_eq!((u32::from(width), u32::from(height)), (120, 80));
                break;
            }
        }
    }
}

/// W04 pin of W01-AC-47: the title's source (`_NET_WM_NAME` as UTF-8, else
/// `WM_NAME` as Latin-1), the redraw on a change of either, the inactive bar
/// colour and the `...` cut of a title too long for the bar.
#[test]
fn w01_ac_47_title_source_redraw_inactive_colour_and_cut() {
    use protolith::canvas::Canvas;
    use protolith::font::{Font, Terminus};
    use protolith::x11::proto::request::{PropData, PropMode};

    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let w = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("first"));
    let bar_w = 200u32; // the frame's width less its two borders
    let shown = bar_w - 36; // the bar left of the two buttons
    let text_active = 0xffffff;
    let text_inactive = 0x9aa0a6;
    let font = Terminus::REGULAR_12;
    let render = |text: &str, bg: u32, fg: u32| {
        let mut c = Canvas::new(bar_w, TITLE);
        c.fill(bg);
        font.draw(&mut c, text, 6, 3, fg);
        (0..TITLE).flat_map(|y| (0..shown).map(move |x| (x, y))).map(|(x, y)| c.get(x, y).unwrap() & 0xffffff).collect::<Vec<u32>>()
    };
    let bar_px = |wm: &mut Wm, w: WindowId| {
        let bar = bar_of(wm, w);
        let px = wm.conn.read_pixels(bar, Rect::new(0, 0, shown, TITLE)).unwrap();
        px.iter().map(|p| p & 0xffffff).collect::<Vec<u32>>()
    };
    let atom = |app: &mut Connection, n: &str| req::parse_intern_atom(&app.client().round_trip(&req::intern_atom(n, false)).unwrap()).unwrap();
    let net_name = atom(&mut app, "_NET_WM_NAME");
    let utf8 = atom(&mut app, "UTF8_STRING");
    let wm_name = 39; // WM_NAME
    let string = 31; // STRING

    // Focused window: active colours.
    assert_eq!(bar_px(&mut wm, w), render("first", 0x2f5574, text_active), "W01-AC-47: the active bar");

    // _NET_WM_NAME (UTF-8) wins over WM_NAME, and its change redraws the bar.
    let latin: &[u8] = b"caf\xe9 latin";
    let utf: &str = "caf\u{e9} \u{20ac} utf";
    let before = bar_px(&mut wm, w);
    app.client().send(&req::change_property(PropMode::Replace, w.xid(), wm_name, string, PropData::U8(latin))).unwrap();
    app.client().send(&req::change_property(PropMode::Replace, w.xid(), net_name, utf8, PropData::U8(utf.as_bytes()))).unwrap();
    app.client().flush().unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(wm.client(w.xid()).unwrap().title, utf, "W01-AC-47: _NET_WM_NAME is read as UTF-8 and preferred");
    let after_net = bar_px(&mut wm, w);
    assert_ne!(after_net, before, "W01-AC-47: a change of the title redraws the bar");
    assert_eq!(after_net, render(utf, 0x2f5574, text_active), "W01-AC-47: the redrawn bar");

    // Without _NET_WM_NAME, WM_NAME is read as Latin-1; deleting it redraws.
    app.client().send(&req::delete_property(w.xid(), net_name)).unwrap();
    app.client().flush().unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(wm.client(w.xid()).unwrap().title, "caf\u{e9} latin", "W01-AC-47: WM_NAME is read as Latin-1");
    let after_wm = bar_px(&mut wm, w);
    assert_ne!(after_wm, after_net, "W01-AC-47: the loss of _NET_WM_NAME redraws the bar");
    assert_eq!(after_wm, render("caf\u{e9} latin", 0x2f5574, text_active), "W01-AC-47: the Latin-1 title drawn");

    // A change of WM_NAME alone redraws the bar too.
    app.client().send(&req::change_property(PropMode::Replace, w.xid(), wm_name, string, PropData::U8(b"\xfc\xe4 two"))).unwrap();
    app.client().flush().unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(wm.client(w.xid()).unwrap().title, "\u{fc}\u{e4} two");
    let after_two = bar_px(&mut wm, w);
    assert_ne!(after_two, after_wm, "W01-AC-47: a change of WM_NAME redraws the bar");
    assert_eq!(after_two, render("\u{fc}\u{e4} two", 0x2f5574, text_active));

    // A title too long for the bar: cut, ending in "...".
    let long = "The quick brown fox jumps over the lazy dog 0123456789";
    app.set_title(w, long).unwrap();
    settle(&mut wm, &mut [&mut app]);
    assert_eq!(wm.client(w.xid()).unwrap().title, long, "the client keeps the whole title");
    let cut = bar_px(&mut wm, w);
    assert_ne!(cut, render(long, 0x2f5574, text_active), "W01-AC-47: the long title is not drawn whole");
    let chars: Vec<char> = long.chars().collect();
    let matched = (1..chars.len()).rev().find(|n| cut == render(&format!("{}...", chars[..*n].iter().collect::<String>()), 0x2f5574, text_active));
    let n = matched.expect("W01-AC-47: the cut title is a prefix of the title followed by `...`");
    assert!(n >= 10, "W01-AC-47: the cut keeps what fits ({n} characters)");

    // A window without the focus: 0x3a3d40.
    let w2 = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("second"));
    assert_eq!(wm.focused, Some(w2.xid()), "the new window has the focus");
    let bar = bar_of(&mut wm, w);
    let px = wm.conn.read_pixels(bar, Rect::new(0, 0, 2, 2)).unwrap();
    assert_eq!(px[0] & 0xffffff, 0x3a3d40, "W01-AC-47: the bar without the focus");
    let inactive = bar_px(&mut wm, w);
    let matched = (1..chars.len()).rev().find(|n| inactive == render(&format!("{}...", chars[..*n].iter().collect::<String>()), 0x3a3d40, text_inactive));
    assert!(matched.is_some(), "W01-AC-47: the unfocused bar, cut, in the inactive colours");
}

/// W04: the bar a window of width `w` shows, as `buttons(w)` and the title's
/// place give it: the background, the title at (6, 3), the marks of both
/// buttons (a box, a cross), all in the text colour. The title is short, so no
/// cut. Rows of `w` pixels, `TITLE` of them.
fn w04_expected_bar(w: u32, title: &str, active: bool) -> Vec<u32> {
    use protolith::canvas::Canvas;
    use protolith::font::{Font, Terminus};

    let (bg, fg) = if active { (0x2f5574, 0xffffff) } else { (0x3a3d40, 0x9aa0a6) };
    let mut c = Canvas::new(w, TITLE);
    c.fill(bg);
    Terminus::REGULAR_12.draw(&mut c, title, 6, 3, fg);
    // The buttons: 14 wide, the close at the bar's right edge less 3.
    let y = (T - 14) / 2;
    let close = Rect::new(w as i32 - 14 - 3, y, 14, 14);
    let max = Rect::new(close.x - 14 - 2, y, 14, 14);
    let m = Rect::new(max.x + 3, max.y + 3, 8, 8);
    for r in [Rect::new(m.x, m.y, m.width, 2), Rect::new(m.x, m.y + 7, m.width, 1), Rect::new(m.x, m.y, 1, m.height), Rect::new(m.x + 7, m.y, 1, m.height)] {
        c.fill_rect(r, fg);
    }
    for d in 3..11 {
        for (x, y) in [(close.x + d, close.y + d), (close.x + 13 - d, close.y + d)] {
            c.fill_rect(Rect::new(x, y, 2, 1), fg);
        }
    }
    (0..TITLE).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| c.get(x, y).unwrap() & 0xffffff).collect()
}

/// W04: a window's whole bar as the server has it, across the bar's width.
fn w04_bar_px(wm: &mut Wm, w: WindowId, width: u32) -> Vec<u32> {
    let bar = bar_of(wm, w);
    wm.conn.read_pixels(bar, Rect::new(0, 0, width, TITLE)).unwrap().iter().map(|p| p & 0xffffff).collect()
}

/// W04: where the first pixel of `got` and `want` differ, for a message.
fn w04_first_diff(got: &[u32], want: &[u32], width: u32) -> String {
    match got.iter().zip(want).position(|(g, w)| g != w) {
        None => format!("lengths {} and {}", got.len(), want.len()),
        Some(i) => format!("first at ({}, {}): {:#08x}, wanted {:#08x}", i as u32 % width, i as u32 / width, got[i], want[i]),
    }
}

#[test]
fn bars_of_different_widths_draw_right_as_focus_moves() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let a = open_app(&mut wm, &mut app, WindowOptions::new(200, 100).title("narrow"));
    let b = open_app(&mut wm, &mut app, WindowOptions::new(500, 100).title("wide"));
    assert_eq!(wm.focused, Some(b.xid()), "the newer window has the focus");
    let check = |wm: &mut Wm, app: &mut Connection, focused: WindowId, step: &str| {
        settle(wm, &mut [app]);
        assert_eq!(wm.focused, Some(focused.xid()), "{step}: the focus");
        for (win, width, title) in [(a, 200, "narrow"), (b, 500, "wide")] {
            let got = w04_bar_px(wm, win, width);
            let want = w04_expected_bar(width, title, win == focused);
            assert!(got == want, "W04-AC-1: the bar of the {width} wide window, {step}: {}", w04_first_diff(&got, &want, width));
        }
    };
    check(&mut wm, &mut app, b, "at the start");
    wm.focus(Some(a.xid()));
    check(&mut wm, &mut app, a, "the focus moved to the narrow one");
    wm.focus(Some(b.xid()));
    check(&mut wm, &mut app, b, "the focus moved back to the wide one");
    // And by a click on the bar of the narrow window.
    click_bar(&mut wm, a, (40, 8), 7000);
    wm.focus(Some(a.xid()));
    check(&mut wm, &mut app, a, "the focus moved by a click");
}

#[test]
fn a_bar_drawn_narrow_then_wide_has_no_stale_pixels() {
    let Some(x) = xvfb() else { return };
    let mut wm = Wm::new(connect(&x)).unwrap();
    let mut app = connect(&x);
    let a = open_app(&mut wm, &mut app, WindowOptions::new(300, 100).title("shape"));
    let _b = open_app(&mut wm, &mut app, WindowOptions::new(400, 100).title("other"));
    // A has no focus: the bar is the inactive one; B's width is the widest so far.
    let check = |wm: &mut Wm, app: &mut Connection, width: u32, step: &str| {
        settle(wm, &mut [app]);
        assert_eq!(on_screen(app, a).width, width, "{step}: the window's width");
        let active = wm.focused == Some(a.xid());
        let got = w04_bar_px(wm, a, width);
        let want = w04_expected_bar(width, "shape", active);
        assert!(got == want, "W04-AC-2: the bar at {width} wide, {step}: {}", w04_first_diff(&got, &want, width));
    };
    check(&mut wm, &mut app, 300, "at the start");
    app.set_size(a, 120, 100).unwrap();
    check(&mut wm, &mut app, 120, "shrunk: the buttons at the narrow bar's right edge");
    app.set_size(a, 700, 100).unwrap();
    check(&mut wm, &mut app, 700, "widened past every other window");
    app.set_size(a, 250, 100).unwrap();
    check(&mut wm, &mut app, 250, "narrowed again");
    app.set_size(a, 900, 100).unwrap();
    check(&mut wm, &mut app, 900, "widened again");
    // With the focus too.
    wm.focus(Some(a.xid()));
    check(&mut wm, &mut app, 900, "focused");
}

/// W04: the process killed and reaped when the test ends, panic or not.
struct W04Lintel(Child);

impl Drop for W04Lintel {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// W04: the `RssAnon` of a process, in bytes.
fn w04_rss_anon(pid: u32) -> u64 {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).expect("/proc status");
    let line = status.lines().find(|l| l.starts_with("RssAnon:")).expect("a RssAnon line");
    let kib: u64 = line.split_whitespace().nth(1).expect("a number").parse().expect("kB");
    kib * 1024
}

#[test]
fn ten_windows_cost_lintel_under_a_quarter_bar_each() {
    let Some(x) = xvfb() else { return };
    let _keep = connect(&x); // Xvfb resets when its last client leaves
    let lintel = W04Lintel(Command::new(env!("CARGO_BIN_EXE_lintel")).args(["--display", &x.display]).stdin(Stdio::null()).spawn().expect("start lintel"));
    let pid = lintel.0.id();
    // lintel has the window manager's place.
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut app = loop {
        let c = connect(&x);
        if c.has_window_manager() {
            break c;
        }
        assert!(Instant::now() < deadline, "lintel did not become the window manager");
        std::thread::sleep(Duration::from_millis(20));
    };
    let width = 1016u32;
    let open = |app: &mut Connection| {
        let w = app.create_window(WindowOptions::new(width, 60).title("heap")).unwrap();
        let extents = req::parse_intern_atom(&app.client().round_trip(&req::intern_atom("_NET_FRAME_EXTENTS", false)).unwrap()).unwrap();
        // Managed: in a frame, its bar drawn.
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            while app.poll_event().unwrap().is_some() {}
            assert!(Instant::now() < deadline, "lintel did not manage and draw the window");
            std::thread::sleep(Duration::from_millis(10));
            let frame = parent_of(app, w.xid());
            if frame == app.root() {
                continue;
            }
            // lintel has reparented the window, and says so with its frame extents
            // (sent just before it draws the bar and gives the window the focus).
            let reply = app.client().round_trip(&req::get_property(false, w.xid(), extents, 0, 0, 4)).unwrap();
            if req::parse_property(&reply).unwrap().as_u32s().is_some_and(|e| e.len() == 4) {
                break;
            }
        }
        // Let lintel finish what it does for the window (focus, properties).
        std::thread::sleep(Duration::from_millis(300));
        app.client().sync().unwrap();
    };
    open(&mut app);
    let rss1 = w04_rss_anon(pid);
    for _ in 0..9 {
        open(&mut app);
    }
    let rss10 = w04_rss_anon(pid);
    let grown = rss10 as i64 - rss1 as i64;
    let per_window = grown / 9;
    let bar = i64::from(width) * i64::from(TITLE) * 4;
    let bound = bar / 4;
    assert!(
        per_window < bound,
        "W04-AC-3: lintel's heap grew {per_window} bytes a window (RssAnon {rss1} at one window, {rss10} at ten), the bound is {bound} (a quarter of a {bar} byte bar)"
    );
}
