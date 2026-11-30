# L01 — drop-layout

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | none | S |

**Owns:** `src/layout.rs`

## Purpose

Imported from the code. `src/layout.rs` decides where a dropped window goes, as pure geometry on protolith's
`Rect`, with no server: the window manager (`src/wm.rs`) calls it for every drag and drop.

- Constants: `EDGE = 2` (how close to the screen's edge the pointer must be), `CORNER = 48` (along an edge, how
  far from a corner still means the corner), `SPLIT = 48` (how far inside a tiled window's edge a drop splits it).
- `Side` (`Left`, `Right`, `Top`, `Bottom`) and `Zone` (`Maximize`, `Half(Side)`, `Quarter(Side, Side)`, the
  second side `Top` or `Bottom`).
- `edge_zone(p, screen)`: the zone the pointer at `p` touches, in coordinates relative to `screen`. On the left or
  right edge (`x < EDGE` or `x >= width - EDGE`): that half, or that side's top or bottom quarter within `CORNER`
  of the top or bottom. On the top edge (`y < EDGE`): the whole screen, or the left or right top quarter within
  `CORNER` of a side. Anywhere else, the bottom edge included: none.
- `zone_rect(zone, area)`: the rectangle of a zone in a work area: the area itself, its half, or the half of its
  half. (`src/wm.rs` passes the whole screen as the area today.)
- `half(r, side)`: one half of `r`. The left or top half is `width / 2` or `height / 2` (rounded down); the
  right or bottom half is the rest and starts where the first ends, so the two halves cover `r` exactly.
- `opposite(side)`: the other side.
- `split_side(p, r)`: for a pointer inside a tiled window `r`, the edge it is just inside, within a band of
  `SPLIT` or a quarter of the window (its width for left and right, its height for top and bottom), whichever is
  smaller; of two such edges the nearer one. None in the middle or outside `r`.
- `rescale(r, from, to)`: `r` scaled from a screen `from` to a screen `to`, so a tile keeps its share of a screen
  that changed size. Its left and top edges and its right and bottom edges are scaled, not its size, so tiles that
  touched still touch; each side is at least 1 pixel; a `from` of zero width or height is treated as 1.
- `unsnap(size, p, frac, grab_y)`: where a window of `size` goes when it leaves a tile: under the pointer at the
  same fraction of its width (`frac` in thousandths, clamped to 1000, rounded toward zero) and `grab_y` pixels down
  from its top.

## Tests

The inline `#[cfg(test)]` module of `src/layout.rs`, five tests, run by the gate (`cargo test` runs the library's
unit tests first): `the_edges_and_corners_of_the_screen`, `zones_divide_the_work_area_without_gaps`,
`dropping_near_a_tiled_windows_edge_splits_it`, `a_new_screen_size_keeps_each_tiles_share` and
`leaving_a_tile_keeps_the_grab_under_the_pointer`. `tests/xvfb.rs` exercises this file through the window manager
on an Xvfb (drops to the edges, a split, leaving a tile, the outline); one of its checks is named below.

The commands below need protolith at `../protolith`, as `AGENTS.md` says.

## Changes

none: imported

## Gate

- **L01-AC-1** — A pointer on the screen's left or right edge pixel, away from the corners, gives that half (`Zone::Half(Left)`, `Zone::Half(Right)`). *Verify:* `cargo test --lib layout::tests::the_edges_and_corners_of_the_screen` (in `src/layout.rs`) exits 0.
- **L01-AC-2** — A pointer on the screen's top edge pixel, away from the corners, gives the whole screen (`Zone::Maximize`). *Verify:* `cargo test --lib layout::tests::the_edges_and_corners_of_the_screen` (in `src/layout.rs`) exits 0.
- **L01-AC-3** — Near a corner the drop is a quarter: on the left or right edge near the top or bottom, that side's top or bottom quarter; on the top edge near the left or right, that side's top quarter. *Verify:* `cargo test --lib layout::tests::the_edges_and_corners_of_the_screen` (in `src/layout.rs`) exits 0.
- **L01-AC-4** — The bottom edge, away from the corners, is no zone, and a pointer 5 pixels inside the left edge is no zone (near is not touching). *Verify:* `cargo test --lib layout::tests::the_edges_and_corners_of_the_screen` (in `src/layout.rs`) exits 0.
- **L01-AC-5** — `edge_zone` reads the pointer relative to the screen it is given, so the left edge of a screen not at the origin is that screen's left half. *Verify:* `cargo test --lib layout::tests::the_edges_and_corners_of_the_screen` (in `src/layout.rs`) exits 0.
- **L01-AC-6** — The thresholds are exactly `EDGE = 2`, `CORNER = 48` and `SPLIT = 48`. *Verify:* unpinned (the tests' points also pass with `EDGE = 1`, `CORNER = 30` or `SPLIT = 40`).
- **L01-AC-7** — `zone_rect` gives the whole area for `Maximize`, that half of the area for `Half`, and for `Quarter(h, v)` the `v` half of the `h` half. *Verify:* `cargo test --lib layout::tests::zones_divide_the_work_area_without_gaps` (in `src/layout.rs`) exits 0.
- **L01-AC-8** — `half` gives the left or top half `width / 2` or `height / 2` rounded down, and the right or bottom half the rest, starting where the first ends: the two halves of an odd-sized rectangle add up to it with no gap. *Verify:* `cargo test --lib layout::tests::zones_divide_the_work_area_without_gaps` (in `src/layout.rs`) exits 0.
- **L01-AC-9** — `split_side` gives the edge of a tiled window whose band the pointer is in (left, right, top or bottom), none in the middle of the window, and none outside it. *Verify:* `cargo test --lib layout::tests::dropping_near_a_tiled_windows_edge_splits_it` (in `src/layout.rs`) exits 0.
- **L01-AC-10** — On a small tiled window the band is a quarter of it instead of `SPLIT`: on an 80×80 window, 15 pixels from the left edge splits it and 25 pixels does not. *Verify:* `cargo test --lib layout::tests::dropping_near_a_tiled_windows_edge_splits_it` (in `src/layout.rs`) exits 0.
- **L01-AC-11** — The left and right bands are a quarter of the window's width, the top and bottom bands a quarter of its height. *Verify:* unpinned (the test's small window is square, so taking both from the width also passes).
- **L01-AC-12** — A pointer in two bands (near a corner of the tiled window) gives the nearer edge. *Verify:* unpinned (the test's one such point has the nearer edge also first in the code's list of edges, so taking the first edge in a band also passes).
- **L01-AC-13** — `rescale` keeps a tile's share of the screen: from a 1024×768 screen to an 800×600 one, both at the origin, the right half and the bottom-left quarter stay the right half and the bottom-left quarter. *Verify:* `cargo test --lib layout::tests::a_new_screen_size_keeps_each_tiles_share` (in `src/layout.rs`) exits 0.
- **L01-AC-14** — `rescale` works relative to the two screens' origins, scales a tile's edges rather than its size (so tiles that touched still touch) and keeps each side at least 1 pixel. *Verify:* unpinned (the test's screens are at the origin and its sizes divide exactly).
- **L01-AC-15** — `unsnap` keeps the window's size and puts it under the pointer: `frac` thousandths of its width left of the pointer (rounded toward zero) and `grab_y` pixels above it. *Verify:* `cargo test --lib layout::tests::leaving_a_tile_keeps_the_grab_under_the_pointer` (in `src/layout.rs`) exits 0.
- **L01-AC-16** — `unsnap` clamps `frac` to 1000. *Verify:* unpinned.
- **L01-AC-17** — `opposite(Top)` is `Bottom`. *Verify:* `cargo test --lib layout::tests::leaving_a_tile_keeps_the_grab_under_the_pointer` (in `src/layout.rs`) exits 0.
- **L01-AC-18** — `opposite(Bottom)` is `Top`: a window dropped near a tiled window's bottom edge leaves the tiled one its top half. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb dragging_to_the_edges_tiles_and_dragging_away_floats_again` (in `tests/xvfb.rs`) exits 0.
- **L01-AC-19** — `opposite(Left)` is `Right` and `opposite(Right)` is `Left`. *Verify:* unpinned (no test splits a tiled window at its left or right edge).
- **L01-AC-20** — `rescale` scales x by the new screen's width over the old one's, and y by the new height over the old one. *Verify:* unpinned (the test's two screens have the same 4:3 shape, so both ratios are 25/32, and using either one for both axes also passes).

## Risks

- Several clauses are unpinned (AC-6, AC-11, AC-12, AC-14, AC-16, AC-19, AC-20): a change can break them with every test
  still green. A node that touches them adds the test first, in `tests/` (the role guard counts the inline module
  of `src/layout.rs` as code; `layout` is a public module).
- The edges are measured on the screen, not the work area: `edge_zone` takes the screen, `zone_rect` a work area,
  and `src/wm.rs` passes the whole screen to both today.
- `edge_zone` expects the pointer to stop at the screen's last pixel: a pointer left of, right of or above the
  screen counts as touching that edge (a side edge before the top), since only `x < EDGE`, `x >= width - EDGE`
  and `y < EDGE` are tested; below the screen it is no zone unless it is also beside the screen.
- Widths are `u32` and turned into `i32` for the arithmetic; a window wider than `i32::MAX` is not handled.
