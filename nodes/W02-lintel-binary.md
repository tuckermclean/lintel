# W02 — lintel-binary

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | W01 | none | S |

**Owns:** `src/main.rs`

## Purpose

Imported from the code. `src/main.rs` is the `lintel` binary: it reads its arguments, opens the display, takes it
over with `Wm::new` (node W01) and then runs `Wm::step` with no timeout in a loop, for as long as the server and
lintel last.

- `-d DISPLAY` or `--display DISPLAY`: the display to open (`Connection::open_display`); without it,
  `Connection::open`, which follows `DISPLAY`.
- `-h` or `--help`: prints the usage (the drag rules and the keys) to standard output and exits 0.
- `-V` or `--version`: prints `lintel <version>` (the crate's version) and exits 0.
- Any other argument: prints `lintel: unknown argument "<arg>"` and the usage to standard error and exits 2.
- A display that cannot be opened: prints `lintel: cannot open the display: ` and the error to standard error and
  exits 1. A `Wm::new` that fails (another window manager runs, say) or a failed `Wm::step`: prints `lintel: ` and
  the error to standard error and exits 1.

## Tests

None: no test runs the binary. `tests/xvfb.rs` drives `Wm` in-process, past `main`.

## Changes

none: imported

## Gate

- **W02-AC-1** — `lintel -h` and `lintel --help` print the usage to standard output and exit 0. *Verify:* unpinned.
- **W02-AC-2** — `lintel -V` and `lintel --version` print `lintel` and the crate's version and exit 0. *Verify:* unpinned.
- **W02-AC-3** — An argument lintel does not know is reported with the usage on standard error, and lintel exits 2. *Verify:* unpinned.
- **W02-AC-4** — `-d DISPLAY` or `--display DISPLAY` opens that display; without it lintel opens the display `DISPLAY` names. *Verify:* unpinned.
- **W02-AC-5** — A display that cannot be opened, another window manager on it, or an error while running ends lintel with the error on standard error and exit status 1. *Verify:* unpinned.
- **W02-AC-6** — Once running, lintel handles events until an error ends it. *Verify:* unpinned.

## Risks

- Every criterion is unpinned: no test starts the binary. A node that changes `src/main.rs` adds a test first
  (in `tests/`, running the built binary, for example through `env!("CARGO_BIN_EXE_lintel")`).
- The usage text repeats the drag rules and the keys of `src/wm.rs` and the README; a change to those leaves it stale
  unless it is updated too.
- `--display` as the last argument, with no value, is accepted and opens the default display.
- lintel has no way to quit or restart itself; it ends when its connection fails (the server goes) or it is killed.
