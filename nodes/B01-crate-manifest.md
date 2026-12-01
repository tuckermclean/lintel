# B01 — crate-manifest

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | B02, B03 | S |

**Owns:** `Cargo.toml`, `rustfmt.toml`, `.gitignore`

## Purpose

Imported from the code. The crate's manifest, its formatting rules and its ignore list.

- `Cargo.toml`: the package `lintel`, version `0.1.0`, edition 2021, `rust-version = "1.75"` (the MSRV), with a
  description, the licence `(MIT OR Apache-2.0) AND OFL-1.1` (a comment says protolith is MIT OR Apache-2.0 and the
  Terminus font it carries is OFL-1.1) and `publish = false`. Cargo finds the targets itself: the library
  `src/lib.rs` and the binary `src/main.rs`, both named `lintel`.
- Its one dependency is protolith, a path dependency at `../protolith`, with its default features off and the
  features `x11`, `canvas` and `font-terminus-12`. (In protolith, `font-terminus-12` brings `font`, which brings
  `canvas`; its defaults are `x11` and `fbdev`.)
- The release profile is built for size: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`,
  `panic = "abort"`, `strip = true`. The i486 build (node B02) builds this profile.
- `rustfmt.toml`: `max_width = 160` and `use_small_heuristics = "Max"`; CI's `cargo fmt --check` (node B03)
  holds the code to them.
- `.gitignore`: `/target` (cargo's output) and `/target-i486` (the i486 build's output).

## Tests

None reads these files. Every test builds the crate with this manifest, so `tests/xvfb.rs` (run by the gate) stops
building when the package name, protolith's path or the protolith features the code uses are wrong, or the edition
is changed while `rust-version` stays 1.75; the criteria below name one of its tests. Nothing else in these files is checked by a test: the
release profile is not what `cargo test` builds, and the format check and the 1.75 build are CI steps, not tests.

The commands below need protolith at `../protolith`, as `AGENTS.md` says.

## Changes

none: imported

## Gate

- **B01-AC-1** — The package is named `lintel`, so `tests/` and `src/main.rs` reach its library as the crate `lintel`. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **B01-AC-2** — protolith is taken from `../protolith` with its `x11` feature and its Terminus 12 font (`font-terminus-12`). *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **B01-AC-3** — The crate is edition 2021. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb frames_a_window_titles_it_and_gives_it_the_keyboard` (in `tests/xvfb.rs`) exits 0.
- **B01-AC-4** — protolith is the only dependency, with its default features off, so its `fbdev` presenter is not built in. *Verify:* unpinned (another dependency, or protolith's defaults turned on, also passes).
- **B01-AC-5** — The MSRV is Rust 1.75 (`rust-version = "1.75"`). *Verify:* unpinned (CI's 1.75 build is not a test).
- **B01-AC-6** — The package is version `0.1.0`, licensed `(MIT OR Apache-2.0) AND OFL-1.1`, and not published (`publish = false`). *Verify:* unpinned.
- **B01-AC-7** — The release profile optimizes for size (`opt-level = "z"`), with fat LTO, one codegen unit, panics that abort and stripped symbols. *Verify:* unpinned (the tests build the test profile; the i486 size budget of node B02 is checked by CI, not by a test).
- **B01-AC-8** — `rustfmt.toml` sets `max_width = 160` and `use_small_heuristics = "Max"`. *Verify:* unpinned (CI's `cargo fmt --check` is not a test).
- **B01-AC-9** — git ignores `/target` and `/target-i486`. *Verify:* unpinned.

## Risks

- Only AC-1 to AC-3 are pinned, and only as build failures: the test does not build when they break (a compile
  error, or a cargo error for protolith's path and for edition 2024 with `rust-version = "1.75"`). The rest can
  change with every test still green; CI's other checks (node B03) catch some of it: the format, the 1.75 build, and
  the release profile through the i486 budget.
- `canvas` is listed though `font-terminus-12` already brings it: dropping it changes nothing, and a test does not
  notice.
- The version is printed by `lintel --version` (node W02, `env!("CARGO_PKG_VERSION")`); no test reads it.
- The path dependency means the crate builds only with protolith checked out beside it; `Cargo.lock` (out of
  scope, generated) records protolith by name and version (`0.1.0`) only, with no source, commit or checksum, so
  the build takes whatever `../protolith` holds.
- An edition after 2021 needs a newer `rust-version` too (edition 2024 needs Rust 1.85): the MSRV and the edition
  move together. Edition 2024 with `rust-version = "1.85"` passes the pinned test on stable; only CI's
  `cargo fmt --check` and its 1.75 build fail it.
