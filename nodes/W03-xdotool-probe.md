# W03 — xdotool-probe

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| now | W01 | W04 | S |

**Owns:** none (every file it changes is W01's, see Changes).

## Purpose

`real_pointer_and_keyboard` (`tests/xvfb.rs`) is the only test that sends real input, through XTEST with `xdotool`,
and it never gets that far: its probe `have_xdotool()` runs `xdotool version` without the test's `DISPLAY`. That
xdotool opens a display even for `version`, fails, and with `LINTEL_REQUIRE_XVFB` set the test asserts "xdotool is
required". It is red here and in CI and listed in the graph's `gate.known_red`, so the click grab and its
`AllowEvents(ReplayPointer)`, the key grabs, the border resize and Alt+Tab are not tested at all (W01's Risks).

This node gives the probe the Xvfb display the test runs on, makes the test pass with real input, and takes it off
`gate.known_red`. The owner put it first, before every other node (`SPEC.md`, State).

## Tests

- `real_pointer_and_keyboard` itself is the red target: `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb
  real_pointer_and_keyboard` exits non-zero on `main` and 0 after this node.
- The rest of `tests/xvfb.rs` and the unit tests of `src/layout.rs` stay green.
- The commands need Xvfb, xdotool and protolith at `../protolith`, as `AGENTS.md` says.
- Frozen test lines: `tests/xvfb.rs` is an existing test file (W01's), so its lines are frozen. This node expects to
  change exactly three of them and remove none: line 418 `fn have_xdotool() -> bool {` becomes
  `fn have_xdotool(x: &Xvfb) -> bool {`; line 419 gets `.env("DISPLAY", &x.display)` before `.arg("version")`; line
  427 `if !have_xdotool() {` becomes `if !have_xdotool(&x) {`. Each needs the owner's own approval on the node's PR
  (`Frozen lines approved at <head>`); any other changed or removed line of an existing test needs it too, and is
  listed in the PR. With only these three lines changed, `real_pointer_and_keyboard` passed in review (three runs
  out of three), so no change to `src/wm.rs` is expected; the failing run on `main` is the red evidence (`SPEC.md`,
  open decision "The harness fix and the roles").

## Changes

- `tests/xvfb.rs`: `have_xdotool()` takes the test's `Xvfb` and runs its probe with that display's `DISPLAY`, as
  `xdotool()` already does; a missing xdotool still fails the test under `LINTEL_REQUIRE_XVFB` and skips it
  without. This is a test path, which the role guard leaves to the tester: the tester writes the harness change
  (`SPEC.md`'s open decision "The harness fix and the roles").
- If the test, once it runs, shows lintel itself failing on real input, the fix goes into `src/wm.rs` (W01's file),
  written by the implementer against the test as it stands.
- `docs/graph.yaml`: `real_pointer_and_keyboard` removed from `gate.known_red` (a small amendment of the node's PR,
  as the node skill allows).

## Gate

- **W03-AC-1** — The xdotool probe runs on the test's own Xvfb display: with xdotool installed and `LINTEL_REQUIRE_XVFB=1`, `real_pointer_and_keyboard` gets past the probe, sends its real input and passes. *Verify:* `LINTEL_REQUIRE_XVFB=1 cargo test --test xvfb real_pointer_and_keyboard` exits non-zero on `main` (recorded) and 0 on the node's head.
- **W03-AC-2** — Without xdotool the test still does not pass silently: with `LINTEL_REQUIRE_XVFB=1` and no xdotool on `PATH`, it fails with "xdotool is required"; without `LINTEL_REQUIRE_XVFB` it returns early (a skip). *Verify:* both runs of `cargo test --test xvfb real_pointer_and_keyboard` with a `PATH` that holds Xvfb and cargo but no xdotool, their output recorded in the PR.
- **W03-AC-3** — `real_pointer_and_keyboard` is no longer in the graph's `gate.known_red`, and the gate prints no `FAILED` line. *Verify:* the `cargo test` output of both `gate` jobs (stable and 1.75) in CI on the PR's head, recorded, with no line matching `fail_pattern`.
- **W03-AC-4** — The test passes under load, as the other Xvfb tests do. *Verify:* CI's ten parallel runs (`--test-threads=16`) in both `gate` jobs on the PR's head pass, recorded.

## Risks

- The test has never run its real input in CI: once the probe works it may show real failures (a pointer frozen by
  a missing replay, a key grab that misses a modifier, a resize that does not start). Those are lintel bugs, fixed
  in `src/wm.rs` under AC-1, and may make the node bigger than S.
- XTEST input through xdotool on a per-test Xvfb may be timing-dependent; AC-4's ten parallel runs are there to show
  it is not flaky. A wait added to the test waits for a condition, with a deadline, never a bare sleep.
- W01's criteria about real input (W01-AC-36, AC-41, AC-42) stay `unpinned` in W01's spec; this node changes no
  criterion of W01. Pinning them is a pin of a later node that touches that code.
