# STATUS — strftime-rs

**Campaign:** STRFTIME-RS.1 — port upstream tzcode `strftime.c` formatting
semantics to memory-safe Rust (the `strftime` crate), oracle-first. The
formatting layer over localtime-rs.

**State:** ✅ first seal complete. Output + return-length parity vs the compiled
upstream `strftime.c` oracle across the directive × tm-row matrix; end-to-end
integration with localtime-rs vs the combined C oracle; Kani index bound; fuzz clean.

## Evidence ledger

| Axis | Result |
|------|--------|
| Oracle sweep (explicit tm rows × directives) | **per-pair 1105/0 · full-stream byte-identical** |
| — 17 tm rows × 65 formats (every directive + composites + E/O + unknown + edges) | match |
| Integration localtime-rs → strftime-rs vs combined `localtime.c`+`strftime.c` | **448/0** |
| Kani | `name_index_in_bounds` verified (0 failed) |
| Fuzz | `fmt` (formats × tm × buffer) · 0 crashes |
| Tests | 7 (`cargo test`) |
| `fmt` / `clippy -D warnings` | clean |
| Runtime dependencies | 0 |
| `unsafe` | forbidden (`#![forbid(unsafe_code)]`) |

## What the port covers

Every directive `strftime.c` handles, the C-locale strings (`c_fmt="%a %b %e %T
%Y"`, `x_fmt="%m/%d/%y"`, `X_fmt="%H:%M:%S"`, `date_fmt`), `_yconv` digit logic,
the ISO-8601 week algorithm (ported verbatim), `%s` (`timeoff`), `%z`
(incl. zero-offset sign-from-zone), and the exact `_fmt` control flow:
`E`/`O` modifiers, unknown-conversion passthrough (`%q`→`%q`, `%K`→`%K`),
trailing `%`, `%%`. `strftime_limited` reproduces the C buffer/`ERANGE` return.

## Decisions / fidelity

- **Explicit tm rows** to both oracle and rs (decoupled from runtime), per the
  campaign — formatting is verified in isolation, then composed with localtime-rs.
- **C / C.UTF-8 locale only** (first seal). Non-claim: not locale-complete.
- The ISO-week loop is unbounded exactly as in `strftime.c` (a pathological
  `tm_yday` is slow in both; no panic) — faithful, not a divergence.

## Pinned admission (tzdb-2026b)

| Artifact | sha256 |
|----------|--------|
| `strftime.c` (712 lines) | `119fd12398d687c366df07dbbde6530caf74979ea5ec2f90718f111b4e7fb717` |
| oracle harness binary | `4b71d47bd3e0e189…` (cc/gcc 16.1.1, links strftime.c + localtime.c) |
| bundle `tzdb-2026b.tar.lz` | `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` (GOODSIG) |

## Non-claims

- Not libc `strftime`; not locale-complete; not civil-time truth.
- Parity scoped to C/C.UTF-8 + admitted tm rows/formats. Deferred siblings:
  ASCTIME-RS.1, DIFFTIME-RS.1, POSIX-TZ-RUNTIME.1.
