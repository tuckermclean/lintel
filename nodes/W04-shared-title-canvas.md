# W04 — shared-title-canvas

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | W01, W03, D01 | none | M |

**Owns:** none (every file it changes is W01's or D01's, see Changes).

**Resolves:** #1

## Purpose

Every managed window keeps a title-bar canvas of its own (`Client::canvas` in `src/wm.rs`), the bar's width × `TITLE`
rows × 4 bytes: about 46 KB for a window 640 wide and 73 KB for one 1016 wide. Issue #1 measured lintel's heap with
10 windows open at about 600 KB, three quarters of it these canvases.

None of them needs to be kept. `draw_bar` repaints the whole bar each time it runs (background, title, both buttons),
so nothing carries over from one draw to the next; and the bar is a protolith window, so the X server keeps its
backing pixmap and repaints exposes from that. This node keeps one canvas in `Wm` and draws every bar into it, so a
window no longer costs lintel a bar's worth of heap.

Not this node: protolith's own kept buffers (its pixel-conversion buffer and its request output buffer), which issue
#1 lists as related and which belong to protolith.

Ordering: after W03, as the owner's priorities say (`SPEC.md`, State); both change `tests/xvfb.rs`.

## Tests

New tests in `tests/xvfb.rs`, through the gate's runner, each named below:

- `bars_of_different_widths_draw_right_as_focus_moves`: two windows of different widths, the focus moved from one to
  the other and back; each bar read back (`Connection::read_pixels`) after each move.
- `a_bar_drawn_narrow_then_wide_has_no_stale_pixels`: one window shrunk, then widened past every other window; its bar
  read back at each width.
- `ten_windows_cost_lintel_less_than_a_bar_each`: the heap check of AC-3.

The commands need Xvfb, xdotool and protolith at `../protolith`, as `AGENTS.md` says. The memory test is the red
target: it fails on `main`, where each window adds a whole bar.

## Changes

- `src/wm.rs` (W01's): one `Canvas` in `Wm`, grown to the widest bar drawn so far and never shrunk, so moving the
  focus or resizing does not reallocate it. `draw_bar` fills and draws at the bar's width `w` inside it (`buttons(w)`
  and the title's cut already work from `w`) and presents only the bar's `w` × `TITLE` area of it
  (`Connection::present_rect`), so the upload stays one bar's size. `Client::canvas` is dropped.
- `tests/xvfb.rs` (W01's): the tests above.
- `CHANGELOG.md` (D01's): the change under the unreleased version, in the same commit as the code (`SPEC.md`,
  Principles). `README.md` (D01's) only where it says what a window costs.

## Gate

- **W04-AC-1** — With two windows of different widths and the focus moved between them, each bar shows, across its own width: the focused colour `0x2f5574` (or `0x3a3d40` without the focus) as its background, pixels of its text colour in the title's place at its left, and the marks of both buttons at its right edge, at the positions `buttons(w)` gives for that bar's width. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb bars_of_different_widths_draw_right_as_focus_moves` exits 0, and fails when `draw_bar` draws the buttons at the shared canvas's width instead of the bar's (mutation recorded in the PR).
- **W04-AC-2** — A window shrunk and then widened past every other window has its bar drawn right at each width: at the narrow width the buttons sit at the narrow bar's right edge, and at the wide width no pixel left from an earlier draw shows (the whole bar is background, title or button marks). *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb a_bar_drawn_narrow_then_wide_has_no_stale_pixels` exits 0, and fails when the shared canvas is filled only over the width of an earlier bar (mutation recorded in the PR).
- **W04-AC-3** — With 10 windows of the same width open, lintel's heap grows from the first window to the tenth by less than one bar's size (the bar's width × `TITLE` × 4 bytes) per window, measured without `unsafe` code (`SPEC.md`, Principles: a counting `GlobalAlloc`, as issue #1 suggests, needs `unsafe impl`; the measure issue #1 used, the `lintel` binary's `RssAnon` in `/proc/<pid>/status`, needs none). *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb ten_windows_cost_lintel_less_than_a_bar_each` exits non-zero on `main` (recorded) and 0 on the node's head.
- **W04-AC-4** — `CHANGELOG.md` says, under the unreleased version, that every window's title bar is drawn into one shared canvas, and it changes in the same commit as `src/wm.rs`. *Verify:* `git show --stat` of that commit lists both files, recorded in the PR.

## Risks

- The memory test reads a whole process's memory: in-process, the other tests' threads and Xvfb connections share
  the heap and would blur it, so the measured process is lintel on its own (the binary, through
  `CARGO_BIN_EXE_lintel`, on the test's Xvfb). `RssAnon` moves in pages and with the allocator's caching; the bound
  is a whole bar per window because the margin between before (about 46 KB a window at 640 wide) and after (a few
  hundred bytes) is wide. A flaky bound is widened in the node's PR, never made tighter than the issue's.
- Presenting the whole shared canvas into a narrower bar would be clipped by the server but would still upload the
  canvas's full width on each redraw; the `present_rect` of Changes avoids that.
- W01's criterion on the title (W01-AC-47: the inactive colour and the `...` cut) is `unpinned`; this node touches
  that drawing, so it pins it first, as the node skill's pin step says.
- The canvas, once grown to a full-screen bar (73 KB at 1024 wide), stays that size while lintel runs.
