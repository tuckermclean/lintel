# B03 — ci-workflow

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01, B02 | none | S |

**Owns:** `.github/**`

## Purpose

Imported from the code. `.github/workflows/ci.yml`, the workflow `CI`, runs on every push and every pull request.
It has two jobs.

- `gate`, on `ubuntu-latest`, once per toolchain of the matrix `rust: [stable, "1.75"]`, with
  `LINTEL_REQUIRE_XVFB=1` set for the job. It checks lintel out into `lintel/` and protolith's default branch
  (`tuckermclean/protolith`, no ref) into `protolith/` beside it, the path dependency's place; installs `xvfb` and
  `xdotool` with apt; installs the toolchain with `dtolnay/rust-toolchain@master` and the `rustfmt` and `clippy`
  components; then, in `lintel/`, one step runs in turn `cargo fmt --check`,
  `RUSTFLAGS="-D warnings" cargo clippy --all-targets`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`,
  `cargo test`, and ten runs of `cargo test -q -- --test-threads=16`, which exit 1 at the first that fails. The step
  runs under the runner's default `bash -e`, so the first command that fails ends it.
  Its `cargo test`, with the job's `LINTEL_REQUIRE_XVFB=1`, is the graph's gate command.
- `i486`, on `ubuntu-latest` in the monolith-builder container pinned by the same digest as
  `tools/build-i486.sh` (node B02). It checks out lintel and protolith the same way, runs
  `INSIDE_BUILDER=1 STRIP=true sh tools/build-i486.sh` in `lintel/`, and uploads the binary as the artifact
  `lintel-i486`.

## Tests

None: no test reads the workflow. It is the thing that runs the gate and the other checks on a pull request.

## Changes

none: imported

## Gate

- **B03-AC-1** — CI runs on every push and every pull request. *Verify:* unpinned.
- **B03-AC-2** — The `gate` job runs on stable and on Rust 1.75, with protolith's default branch checked out beside lintel and Xvfb and xdotool installed. *Verify:* unpinned.
- **B03-AC-3** — The `gate` job fails when `cargo fmt --check`, clippy with warnings denied on all targets, `cargo doc --no-deps` with warnings denied, `cargo test` with `LINTEL_REQUIRE_XVFB=1`, or any of ten runs of the tests with 16 threads fails. *Verify:* unpinned.
- **B03-AC-4** — The `i486` job runs `tools/build-i486.sh` with `STRIP=true` inside the pinned builder image, so a stripped binary over the budget fails it, and uploads the binary as `lintel-i486`. *Verify:* unpinned.

## Risks

- Every criterion is unpinned: no test reads the workflow; a CI run on the PR is its only evidence.
- While `real_pointer_and_keyboard` is in `gate.known_red`, the `gate` job fails at `cargo test` on every run (as
  on main, run 45759678793): the ten parallel runs never start, and the matrix's default fail-fast marks the other
  toolchain's job cancelled. A cancelled job may have reached the same `cargo test` failure before it was cancelled
  or may not have run its tests at all; the job that failed holds the `cargo test` output either way. A node's CI
  evidence reads that output against `known_red` until a node fixes that test.
- protolith is not pinned: each run takes its default branch at that moment, so a protolith change can turn lintel's
  CI red with no lintel change. `stable` and `dtolnay/rust-toolchain@master` float too.
- The builder image's digest is written twice, here and in `tools/build-i486.sh` (node B02): they change together.
- `AGENTS.md`'s local list ends its ten-run loop with `|| break`, which does not fail; CI's `|| exit 1` does.
