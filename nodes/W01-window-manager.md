# W01 — window-manager

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | L01 | W02, W03, W04 | L |

**Owns:** `src/wm.rs`, `src/lib.rs`, `tests/xvfb.rs`

## Purpose

Imported from the code. `src/wm.rs` is the window manager, `Wm`, on one protolith `Connection`; `src/lib.rs` is the
crate root; `tests/xvfb.rs` runs `Wm` against a real X server.

- `src/lib.rs`: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, and the public modules `layout` (node L01) and
  `wm`, so tests in `tests/` reach both.
- `Wm::new(conn)` takes over the display (it fails with "another window manager is running" when one is), interns
  its 27 atoms, creates the `_NET_SUPPORTING_WM_CHECK` window and the four windows of the drop outline, advertises
  EWMH (`_NET_SUPPORTED`, the check window named `lintel`, `_NET_CLIENT_LIST`), grabs its keys on the root, and
  manages the windows already mapped (`adopt`).
- Managing a window (`manage`): override-redirect windows and windows of type `DOCK` or `DESKTOP` are mapped as they
  are. Any other window is reparented into a *frame*, a bare window whose server-painted background is the border
  (`BORDER = 3`), holding the title bar (`TITLE = 18` high), a protolith window with the title, a maximize button and
  a close button. A window that asks for no decorations (`_MOTIF_WM_HINTS`) gets a frame with no border and no bar.
  It is placed where it asks when it gives a position (or is being adopted), centred over its owner when it is a
  transient, else in a cascade around the middle of the screen; the frame is clamped so the bar stays reachable. The
  window goes into the save set, gets `WM_STATE`, a click grab while it has no focus, the focus, and goes on top.
- `Client` holds per window: its frame and bar, `place` (`Floating`, `Tiled`, `Maximized`, `Fullscreen`), `rect` (the
  frame on the screen), `float` (where it floats when not tiled), the title, the ICCCM hints read (delete, take
  focus, input, static gravity, fixed size), `above` and `iconic`.
- `apply` puts frame, window and bar where `rect` says, sends the window a synthetic `ConfigureNotify` (ICCCM 4.1.5),
  sets `_NET_FRAME_EXTENTS` and `_NET_WM_STATE`, and redraws the bar (focused `0x2f5574`, else `0x3a3d40`; the title
  cut with `...` before the buttons).
- Drags by the title bar move a window; past 4 pixels a tiled or maximized window floats again under the pointer
  (`layout::unsnap`). The drop target comes from `layout::edge_zone` on the screen, or else `layout::split_side` on
  the topmost other window under the pointer when that window is tiled or maximized (a floating window over a tile
  hides it); the outline shows it while dragging. A drop on a zone tiles
  (`Maximize`: maximizes) the window; a split gives the target and the dropped window a half each. Drags on a floating
  window's border or a corner grip resize it. A double click (two presses within 400 ms) or the maximize button
  toggles maximize; the close button closes.
- Events (`Wm::step`, `Wm::handle`): map and configure requests; unmap, destroy and property notifications; the
  client messages `_NET_WM_STATE` (fullscreen, above, maximized), `_NET_ACTIVE_WINDOW`, `_NET_CLOSE_WINDOW` and
  `WM_CHANGE_STATE` (iconic), clicks (focus on the first, then `AllowEvents(ReplayPointer)`), the shortcuts
  (Super+Left/Right/Up/Down, Alt+F4, Alt+Tab), and a root `ConfigureNotify` for a new screen size
  (`layout::rescale`).

## Tests

`tests/xvfb.rs`, ten tests, each with its own Xvfb (`-displayfd`, 1024×768), the window manager in-process and the
programs played by protolith connections; they check what the server reports (parents, positions, sizes,
properties) and `Wm`'s public state. Drags and clicks on the bar are fed to `Wm::handle` as protolith events, and
keys as synthetic `KeyPress` events; only `real_pointer_and_keyboard` sends real input (XTEST, through `xdotool`),
and it is in the graph's `gate.known_red`. The tests need Xvfb and xdotool, and `LINTEL_REQUIRE_XVFB=1` makes a
missing Xvfb a failure instead of a skip.

The commands below need protolith at `../protolith`, as `AGENTS.md` says.

## Changes

none: imported

## Gate

- **W01-AC-1** — `Wm::new` on a display where a window manager already runs fails with an error whose text contains "another window manager". *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-2** — A new window is managed as `Place::Floating`, with its name as its title. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-3** — A new window is reparented into a frame `2 × BORDER` wider and `2 × BORDER + TITLE` taller than it, and sits at (`BORDER`, `BORDER + TITLE`) inside the frame at its own size. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-4** — The title bar of the focused window is painted `0x2f5574`. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-5** — A new window gets the keyboard focus. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-6** — EWMH: the root's `_NET_SUPPORTING_WM_CHECK` names a window whose `_NET_WM_NAME` is `lintel`; the root's `_NET_CLIENT_LIST` lists the managed program windows and `_NET_ACTIVE_WINDOW` the focused one; a framed window's `_NET_FRAME_EXTENTS` is `BORDER, BORDER, BORDER + TITLE, BORDER` (left, right, top, bottom). *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-7** — `src/lib.rs` makes `wm` a public module, so tests in `tests/` reach `Wm`. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-8** — A floating window dragged by its title bar to the left edge of the screen becomes `Place::Tiled` in the left half of the screen, and the program's window is resized to the inside of that frame. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-9** — A window dropped just inside a tiled window's bottom edge shares that window's place: the tiled one keeps the top half, the dropped one takes the bottom half as `Place::Tiled`. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-10** — A window dropped in the top-right corner of the screen takes the top-right quarter. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-11** — A tiled window dragged away floats again (`Place::Floating`) at the size it had before it was tiled, under the pointer, and the program's window gets its floating width back. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-12** — A window dropped at the top edge of the screen is `Place::Maximized` on the whole screen. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-13** — Two presses on a maximized window's title bar 200 ms apart are a double click and float it again. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-14** — Presses on the same bar less than 400 ms apart are a double click; 400 ms or more apart are not. *Verify:* unpinned (the test's presses are 200 ms apart, so a limit of 201 ms also passes).
- **W01-AC-15** — The maximize button, left of the close button in the title bar, maximizes a floating window and floats a maximized one again. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-16** — A floating window dropped where no zone is moves by the pointer's offset, its width unchanged. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-17** — The outline is hidden when a drag ends. *Verify:* unpinned (the tests' drags that end away from a zone have already hidden the outline before the release).
- **W01-AC-18** — A drag moves the window only once the pointer is 4 pixels (`|dx| + |dy|`) from where it was pressed. *Verify:* unpinned.
- **W01-AC-19** — While a window is dragged, the drop outline (`Wm::preview_at`) is absent where a drop would do nothing, and at the screen's right edge outlines the right half. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb the_outline_shows_where_a_drop_will_land` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-20** — The outline's windows are mapped, and viewable, while it is shown. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb the_outline_shows_where_a_drop_will_land` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-21** — The outline is four windows, one along each side of the drop rectangle, raised above every other window when shown. *Verify:* unpinned (the test checks that the four topmost windows are viewable, and the dragged window's frame can be one of them: an outline that is not raised, or of only three windows, also passes).
- **W01-AC-22** — A floating window's own requests to resize and to move are carried out; for a window with static gravity (as protolith's windows ask) the position it asks is its own window's, and the frame goes around it. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb programs_move_and_resize_themselves_only_while_floating` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-23** — A tiled window's own request to resize is refused: it stays where and as big as it was. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb programs_move_and_resize_themselves_only_while_floating` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-24** — A window that asks for no decorations (`_MOTIF_WM_HINTS` with the decorations flag and no decorations) gets a frame that holds only the window: no title bar. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb undecorated_windows_get_no_bar_and_go_exactly_where_they_ask` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-25** — An undecorated window that gives its position (`WM_NORMAL_HINTS` USPosition or PPosition) appears exactly there, and its later moves are carried out. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb undecorated_windows_get_no_bar_and_go_exactly_where_they_ask` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-26** — A decorated window that gives its position with static gravity is framed so the window itself is at that position, unless the clamp of AC-27 moves the frame. *Verify:* unpinned (the test that places a window at creation is undecorated, where the frame adds no offset).
- **W01-AC-27** — A window without a position is placed in a cascade around the middle of the screen (eight steps, 24 pixels apart), a transient (`WM_TRANSIENT_FOR`) centred over its owner, and every new frame clamped so at least 64 pixels of its width are on the screen and its top edge is between the top of the screen and `TITLE` pixels above the bottom. *Verify:* unpinned.
- **W01-AC-28** — The close button, the rightmost in the title bar, asks a window that takes `WM_DELETE_WINDOW` to close with that message. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb closing_asks_politely_and_a_withdrawn_window_is_let_go` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-29** — A window that does not take `WM_DELETE_WINDOW` is closed with `KillClient`. *Verify:* unpinned.
- **W01-AC-30** — A window its program unmaps is let go: reparented to the root and its frame destroyed; mapped again, it is managed again; destroyed (which unmaps it first), it is let go and its frame is destroyed. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb closing_asks_politely_and_a_withdrawn_window_is_let_go` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-31** — A window let go goes back to the root where it was on the screen, with its own border width, out of the save set, with `WM_STATE` Withdrawn; a `DestroyNotify` for a managed window lets it go too. *Verify:* unpinned (the test checks only the window's parent, and its destroyed window is let go by the `UnmapNotify` that comes first).
- **W01-AC-32** — A `_NET_WM_STATE` client message that adds `_NET_WM_STATE_FULLSCREEN` puts the window on the whole screen with no frame around it; one that removes it from a window that was floating before floats it again at its size. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb a_full_screen_request_and_the_keyboard_shortcuts` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-33** — Super+Right puts the focused window in the right half of the screen. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb a_full_screen_request_and_the_keyboard_shortcuts` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-34** — Super+Down floats a tiled window again, and it does so with Num Lock on too. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb a_full_screen_request_and_the_keyboard_shortcuts` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-35** — Each shortcut is grabbed on the root as it is and with Caps Lock, Num Lock and both added; a key is matched on Shift, Control, Alt and Super only, so Shift+Super+Down is not Super+Down and Caps Lock does not stop a shortcut. *Verify:* unpinned (the test hands its key events to `Wm::handle`, past the server's grabs, and adds only Num Lock: a match on Alt and Super alone also passes).
- **W01-AC-36** — Super+Left puts the focused window in the left half, Super+Up maximizes it, Super+Down minimizes a floating window, Alt+F4 closes the focused window, and Alt+Tab activates the bottom window of the stack, so repeated presses cycle. *Verify:* unpinned (only `real_pointer_and_keyboard` presses Super+Left, Super+Down and Alt+Tab, and it is in `known_red`).
- **W01-AC-37** — Every managed window is in lintel's save set: when lintel's connection closes, the window goes back to the root and stays. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb when_lintel_goes_its_windows_stay` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-38** — Started on a display with mapped windows, lintel frames them at once and counts the `UnmapNotify` the reparenting causes, so it keeps them. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb when_lintel_goes_its_windows_stay` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-39** — An adopted window keeps its place on the screen: its frame is put around it where it is. *Verify:* unpinned (the test checks only that the adopted window is in a frame).
- **W01-AC-40** — A floating window moved by a drag keeps its size, and is sent a synthetic `ConfigureNotify` with its new position on the screen and that size (ICCCM 4.1.5). *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb a_moved_window_is_told_where_it_is_on_the_screen` (in `tests/xvfb.rs`) exits 0.
- **W01-AC-41** — A click on a window without the focus raises and focuses it, and the click is passed on to the program: a passive button grab, answered with `AllowEvents(ReplayPointer)`. *Verify:* unpinned (its only test, `real_pointer_and_keyboard`, is in `known_red`; the other tests pass without the grab and without the replay).
- **W01-AC-42** — A floating window is resized by dragging its border or a corner grip (16 pixels along the border), to no less than `64 + 2 × BORDER` wide and `TITLE + 32` high; a tiled, maximized, fullscreen or fixed-size window is not resized this way. *Verify:* unpinned (its only test, `real_pointer_and_keyboard`, is in `known_red`).
- **W01-AC-43** — Client messages: `_NET_ACTIVE_WINDOW` restores a minimized window, raises it and focuses it; `_NET_CLOSE_WINDOW` closes it; `WM_CHANGE_STATE` with IconicState minimizes it; `_NET_WM_STATE` with `_NET_WM_STATE_ABOVE` sets, clears or toggles whether it is kept above the others; with `_NET_WM_STATE_MAXIMIZED_VERT` or `_HORZ` it maximizes the window, floats it again or toggles, as the action says, the pair counted as one change; removing `_NET_WM_STATE_FULLSCREEN` gives a window back the place and frame it had before, so a tiled or maximized window goes back to its tile or to maximized. *Verify:* unpinned (the only test of a client message takes a floating window full screen and back: putting every window back as floating also passes).
- **W01-AC-44** — Override-redirect windows and windows of type `_NET_WM_WINDOW_TYPE_DOCK` or `_NET_WM_WINDOW_TYPE_DESKTOP` are mapped as they are, without a frame. *Verify:* unpinned.
- **W01-AC-45** — A fixed-size window (`WM_NORMAL_HINTS` minimum size equal to its maximum) is never tiled or maximized, and its drags show no outline. *Verify:* unpinned.
- **W01-AC-46** — When the root changes size, tiled windows keep their share of the screen (`layout::rescale`), maximized and fullscreen windows fill the new screen, and floating windows stay where they are. *Verify:* unpinned.
- **W01-AC-47** — The title is `_NET_WM_NAME` (UTF-8) when the window has one, else `WM_NAME` read as Latin-1; a change of either redraws the bar. The bar of a window without the focus is `0x3a3d40`, and a title too long for the bar is cut and ends in `...`. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb w01_ac_47_title_source_redraw_inactive_colour_and_cut` (in `tests/xvfb.rs`) exits 0 (pinned by node W04).
- **W01-AC-48** — Focus: a window that takes `WM_TAKE_FOCUS` is sent that message, and is not given the focus directly when its input hint is false; when the focused window goes or is minimized, the topmost window that is not minimized gets the focus. *Verify:* unpinned.
- **W01-AC-49** — `WM_STATE` is Normal when a window is managed and Iconic when it is minimized; `_NET_WM_STATE` lists `FULLSCREEN`, both `MAXIMIZED` atoms, `ABOVE` and `HIDDEN` as they hold; `_NET_SUPPORTED` lists the `_NET_` atoms lintel speaks. *Verify:* unpinned.
- **W01-AC-50** — A `ConfigureRequest` from a window lintel does not manage is carried out as asked for position, size, border width and stacking, except that a sibling is dropped and a stack mode other than `Below` is done as `Above`. *Verify:* unpinned.
- **W01-AC-51** — `BORDER` is 3 and `TITLE` is 18 pixels. *Verify:* unpinned (the tests compute with the constants).
- **W01-AC-52** — `src/lib.rs` forbids `unsafe` code, warns on missing docs, and makes `layout` a public module. *Verify:* unpinned (no test reaches `layout` from outside the crate; CI's clippy and doc runs with `-D warnings` are not tests).

## Risks

- Most of the window manager's behaviour beyond the tested paths is unpinned (AC-14, AC-17, AC-18, AC-21, AC-26,
  AC-27, AC-29, AC-31, AC-35, AC-36, AC-39, AC-41 to AC-52): a change can break it with every test green. A node that
  touches one of these adds the test first.
- Real input is untested while `real_pointer_and_keyboard` is red (its probe `have_xdotool()` runs `xdotool
  version` without the test's `DISPLAY`): the click grab and its `AllowEvents(ReplayPointer)`, the key grabs and
  the border resize run only with real input. Without the replay the pointer stays frozen after a click (the
  lesson in `AGENTS.md`).
- The tests feed bar clicks, drags and keys to `Wm::handle` directly, so they check lintel's policy, not that the
  server delivers those events to it.
- A destroyed window is let go through the `UnmapNotify` that comes before its `DestroyNotify`; the `DestroyNotify`
  path (a window destroyed while unmapped, for one) is not exercised.
- Tiling uses the whole screen: there is no work area, so a dock or panel is covered by tiled and maximized windows.
- Every window has a canvas of its own the size of its bar (issue #1 plans one shared canvas).
- A test's Xvfb resets when its last client leaves (`AGENTS.md`): a test that closes lintel's connection keeps
  another one open.
