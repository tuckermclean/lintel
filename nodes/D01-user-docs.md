# D01 — user-docs

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `README.md`, `CHANGELOG.md`

## Purpose

Imported from the code. The user's documentation: what lintel is and how to use it (`README.md`), and what each
version brought (`CHANGELOG.md`). Neither file is read by the code, the build or CI.

- `README.md`: what lintel is (a small X11 window manager that floats windows and tiles them where they are
  dropped, built for The Monolith); the drop rules (the left or right edge: that half; a corner: that quarter; the
  top: the whole screen; near the edge of a tiled window: a split of its place; away from a tile: floating again at
  its old size); the outline, the double click and the bar's maximize and close buttons, border resizing of
  floating windows and click to focus; a table of the keys (Super+Left/Right, Super+Up, Super+Down, Alt+Tab,
  Alt+F4). "How it works": built on protolith with no Xlib, XCB, C, `unsafe` or other dependency; the
  server-painted frame and the 18-pixel protolith title bar inside it; the outline as four server-painted windows;
  undecorated (Motif hints) windows framed bare and placed as they ask; the ICCCM and EWMH hints lintel supports;
  the size (177 KB on the i486 build, held under 200 KB by CI). "Building and running": `cargo build --release`
  with protolith at `../protolith`, `lintel` from `.xinitrc`, `lintel --display :1`, Rust 1.75 or later, and the
  error when another window manager runs. "Not (yet) there": no launcher, taskbar or workspaces; no resizing of
  tiles by their shared edge; one screen; no cursor shapes; no keyboard move or resize; titles in Terminus 12
  only. The licence: MIT or Apache-2.0, and the Terminus font protolith carries under the SIL Open Font License
  1.1.
- `CHANGELOG.md`: one version, `0.1.0 — unreleased`, "First version", listing frames, dropping, focus, keys,
  hints, size (177 KB, budget 200 KB) and tests.

## Tests

None: no test, build step or CI step reads `README.md` or `CHANGELOG.md`.

## Changes

none: imported

## Gate

- **D01-AC-1** — `README.md` describes the drop rules, the outline, the bar's double click and buttons, border resizing of floating windows and click to focus, the behaviour of `src/wm.rs` and `src/layout.rs` (nodes W01 and L01). *Verify:* unpinned.
- **D01-AC-2** — `README.md`'s key table lists Super+Left/Right (that half), Super+Up (maximize), Super+Down (float again; a floating window: minimize), Alt+Tab (the next window, minimized ones come back) and Alt+F4 (close), the keys `src/wm.rs` grabs and the usage of `src/main.rs` lists. *Verify:* unpinned.
- **D01-AC-3** — `README.md` lists the ICCCM and EWMH hints lintel supports and says how floating, tiled, maximized, full-screen, fixed-size, dialog, panel and desktop windows are treated. *Verify:* unpinned.
- **D01-AC-4** — `README.md` says how to build and run lintel (`cargo build --release` with protolith at `../protolith`, `lintel`, `lintel --display :1`, Rust 1.75 or later) and that it fails with "another window manager is running" when one runs. *Verify:* unpinned.
- **D01-AC-5** — `README.md` lists what lintel does not do (yet): a launcher, taskbar or workspaces, resizing tiles by their shared edge, more than one screen, cursor shapes, keyboard move or resize, fonts other than Terminus 12. *Verify:* unpinned.
- **D01-AC-6** — `README.md` gives the licence: MIT or Apache-2.0 at the user's option, with protolith's Terminus font under the SIL Open Font License 1.1. *Verify:* unpinned.
- **D01-AC-7** — `CHANGELOG.md` has one version, `0.1.0 — unreleased`, whose entries list what lintel does today: frames, dropping, focus, keys, hints, the size and its budget, and the tests. *Verify:* unpinned.
- **D01-AC-8** — `README.md` says what lintel is (a small X11 window manager that floats windows and tiles them where they are dropped, built for The Monolith) and how it works: built on protolith, which speaks X11 itself (no Xlib, XCB, C, `unsafe` or dependencies), in about 1,300 lines; each window reparented into a frame whose border the server paints, holding the title bar, a protolith window 18 pixels tall; the drop outline as four thin server-painted windows; windows that ask for no decorations (Motif hints) framed with no border or bar and placed exactly where they ask; and the i486 build's size, 177 KB, held under 200 KB by CI. *Verify:* unpinned.

## Risks

- Every criterion is unpinned: nothing checks the docs against the code. They stay true only because `AGENTS.md`
  asks that docs and `CHANGELOG.md` change in the same commit as the code; a node whose change the README or the
  changelog must record depends on this node so that it may edit them. Issue #1's shared title-bar canvas changes
  nothing the README or the changelog describes today, but it would add a changelog entry.
- Much of what the README and the changelog describe has no passing test, so those lines can turn false with every
  test green: the click that focuses and is passed on, border resizing, and Super+Left, Super+Up, Super+Down on a
  floating window, Alt+Tab and Alt+F4 (W01-AC-36, AC-41 and AC-42; their only test, `real_pointer_and_keyboard`, is
  in `known_red`); `KillClient` for a window without `WM_DELETE_WINDOW` (W01-AC-29); `WM_TAKE_FOCUS`, `WM_STATE`,
  `_NET_SUPPORTED`, `_NET_CLOSE_WINDOW` and `_NET_WM_STATE` above, maximized and hidden (W01-AC-43, AC-48 and
  AC-49); maximized and full-screen windows told no when they move or resize themselves (only the tiled case is
  tested, W01-AC-23); fixed-size windows never tiled, dialogs over their owner, panels and desktops left alone
  (W01-AC-27, AC-44 and AC-45); the outline as four windows (W01-AC-21); `lintel --display :1` and the binary's
  error when another window manager runs (W02-AC-4 and AC-5). The changelog's **Tests** entry lists real XTEST input
  among the tests, but that test, `real_pointer_and_keyboard`, fails in CI and is in `known_red`.
- The figures are written by hand: "about 1,300 lines" (the sources, without the layout unit tests, hold 1,452
  lines, 1,225 without blank and comment lines), "177 KB" (the first i486 build, as the comment in
  `tools/build-i486.sh` says; node B02) and "18 pixels" (`TITLE` in `src/wm.rs`). The 200 KB budget is set in
  `tools/build-i486.sh` (node B02) and checked by CI's `i486` job, which runs that script (node B03); the other
  figures are not checked.
- The README's key table and drop rules repeat the usage text of `src/main.rs` (node W02) and the behaviour of
  `src/wm.rs`: a change to one leaves the others stale unless all are updated.
- The changelog's 0.1.0 is unreleased and matches the crate's version in `Cargo.toml` (node B01); nothing ties the
  two together.
- The README links protolith's repository and names phonolite and Stele, programs outside this repository; their
  behaviour (phonolite's own snapping under lintel) is not tested here.
