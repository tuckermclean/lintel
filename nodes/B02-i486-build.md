# B02 — i486-build

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | B01 | B03 | S |

**Owns:** `targets/**`, `tools/**`

## Purpose

Imported from the code. The i486 release build, done the way Stele builds its own, and the size budget it is held
to.

- `tools/build-i486.sh`, a POSIX `sh` script (`set -eu`), run from the repository root. Outside the builder
  (`INSIDE_BUILDER` not `1`) it runs itself again with podman in the monolith-builder image, pinned by its digest
  (`ghcr.io/tuckermclean/monolith-builder@sha256:c8978fe3…`), with `INSIDE_BUILDER=1`, `STRIP` passed on (default
  `true`), the checkout mounted at `/w/lintel` and `../protolith` mounted read-only at `/w/protolith`, the path
  dependency's place.
- Inside the builder it writes an empty `/tmp/unwindshim/libunwind.a`: std names libunwind at link time, panics
  abort, so nothing unwinds and the empty archive satisfies the name without linking an unwinder (the comment says
  Stele links libgcc_eh instead, about 13 KB more; if anything ever needs an unwinder the link fails).
- It builds with `cargo +nightly-2026-07-15 build --release` for `targets/i486-monolith-linux-musl.json`,
  rebuilding std (`-Zbuild-std=std,panic_abort`), with the JSON target allowed by `-Zjson-target-spec`, with
  `RUSTFLAGS` adding the shim's folder, `-Cpanic=immediate-abort` (no panic messages or their formatting) and
  `-Cforce-unwind-tables=no`, linked by `i486-linux-musl-gcc`, into `CARGO_TARGET_DIR=target-i486`, stripped unless
  `STRIP=false` (`CARGO_PROFILE_RELEASE_STRIP`).
- It lists the binary, `target-i486/i486-monolith-linux-musl/release/lintel`, and when `STRIP` is `true` and the
  binary is over the budget of 200000 bytes, prints `lintel is <size> bytes, over the 200000-byte budget` to
  standard error and exits 1. The comment says the budget was set at the first build (177 KB) with a little room,
  and is raised only with a reason in the commit.
- `targets/i486-monolith-linux-musl.json` (copied from Stele, the script's comment says; its description calls it
  the Stele i486 floor): a tier-3 target, 32-bit x86 Linux with static musl, `cpu` i486 with MMX, SSE and SSE2 off
  (no CMPXCHG8B), hardware x87 float, LLVM target `i586-unknown-linux-musl`, atomics up to 32 bits, static
  relocation and no PIE, panics that abort, frame pointers always, inline stack probes, linked by a GNU cc with
  `-m32 -Wl,-melf_i386`. Its description notes the 486SX (no FPU) as a documented gap.

## Tests

None: no test runs the script or reads the target. CI's `i486` job (node B03) runs the script inside the same
pinned image and fails when the budget is exceeded; that is a CI check, not a test, and it needs the image, which
is not run here.

## Changes

none: imported

## Gate

- **B02-AC-1** — Run outside the builder, `tools/build-i486.sh` runs itself with podman in the monolith-builder image pinned by its digest, with the checkout at `/w/lintel` and `../protolith` read-only at `/w/protolith`, passing `STRIP` on (default `true`). *Verify:* unpinned.
- **B02-AC-2** — Inside the builder it builds lintel's release binary with `nightly-2026-07-15` for `targets/i486-monolith-linux-musl.json`, with std rebuilt, panics aborting at once and no unwind tables, into `target-i486/i486-monolith-linux-musl/release/lintel`, stripped unless `STRIP=false`. *Verify:* unpinned.
- **B02-AC-3** — An empty `libunwind.a` stands in for libunwind, so no unwinder is linked. *Verify:* unpinned.
- **B02-AC-4** — With `STRIP` `true`, a binary over 200000 bytes makes the script print that it is over the budget to standard error and exit 1; with `STRIP=false` the budget is not checked. *Verify:* unpinned.
- **B02-AC-5** — The target is 32-bit x86 Linux with static musl for an i486: no MMX, SSE or SSE2, x87 float, atomics up to 32 bits, panics that abort. *Verify:* unpinned.

## Risks

- Every criterion is unpinned: no test runs the build, and the budget is held only by CI's `i486` job (node B03).
  A node that changes these files records that job's result.
- The image digest is written twice, here and in `.github/workflows/ci.yml`'s `i486` job (node B03): a new image
  is changed in both.
- Inside the builder with `STRIP` unset, `set -u` stops the script at the first use of `STRIP`; CI sets it.
- The script checks `[ "$STRIP" = true ]`, so any value but `true` skips the budget, and it passes `STRIP` straight to
  `CARGO_PROFILE_RELEASE_STRIP`, so cargo's other strip values (`none`, `debuginfo`, `symbols`) work too; only `true`
  and `false` are documented.
- Local runs need podman, network access to pull the image, and protolith at `../protolith`; the build uses a
  pinned nightly and unstable flags (`-Z`), which a newer nightly may change.
- The budget applies only to the stripped binary; it is checked against bytes, and 200000 is the 200 KB of
  `SPEC.md`'s principle.
