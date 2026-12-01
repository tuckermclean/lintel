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

## Risks

- Every criterion is unpinned: nothing checks the docs against the code. They stay true only because `AGENTS.md`
  asks that docs and `CHANGELOG.md` change in the same commit as the code; a node that changes behaviour the README
  or the changelog describes (issue #1's shared title-bar canvas, for one) depends on this node so that it may edit
  them.
- The figures are written by hand: "about 1,300 lines" (the sources hold about 1,450 lines without the layout unit
  tests), "177 KB" (the first i486 build, as the comment in `tools/build-i486.sh` says; node B02) and "18 pixels"
  (`TITLE` in `src/wm.rs`). The 200 KB budget is checked by CI (node B03); the other figures are not checked.
- The README's key table and drop rules repeat the usage text of `src/main.rs` (node W02) and the behaviour of
  `src/wm.rs`: a change to one leaves the others stale unless all are updated.
- The changelog's 0.1.0 is unreleased and matches the crate's version in `Cargo.toml` (node B01); nothing ties the
  two together.
- The README links protolith's repository and names phonolite and Stele, programs outside this repository; their
  behaviour (phonolite's own snapping under lintel) is not tested here.
