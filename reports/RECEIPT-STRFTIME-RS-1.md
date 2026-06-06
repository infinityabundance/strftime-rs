# RECEIPT — STRFTIME-RS.1

**Goal.** Port upstream tzcode `strftime.c` formatting semantics to memory-safe
Rust (the `strftime` crate), oracle-first: output + return-length parity vs a
compiled upstream C oracle for explicit `tm` rows and format strings under the C
locale, with the C buffer semantics, Kani, and fuzz. The formatting layer over
localtime-rs.

**Result.** ✅ First seal complete. strftime-rs reproduces the upstream
`strftime.c` oracle **byte-for-byte** (output + retlen) across 17 `tm` rows × 65
formats (per-pair 1105/0, full-stream byte-identical), matches the combined
`localtime.c`+`strftime.c` oracle end-to-end via localtime-rs (448/0), proves its
name-table index bound in Kani, and is fuzz-clean. Zero runtime deps;
`#![forbid(unsafe_code)]`.

## Method (oracle-first)

1. **Admit** tzdb-2026b (`ffad46a0…`, GOODSIG); read `strftime.c` (712 lines,
   `119fd123…`); build a C harness linking it that takes **explicit `struct tm`
   rows** (decoupled from runtime conversion, per the campaign) and prints
   `retlen|output`. See `reports/admission/`.
2. **Pin** `LC_ALL=C.UTF-8`.
3. **Port** to native Rust (no deps): `_fmt`/`_conv`/`_add`/`_yconv`, the full
   directive switch, the ISO-week algorithm, `%s`/`%z`, and the exact `%`/E-O/
   unknown control flow — each cited to `strftime.c`.
4. **Verify** the directive × tm-row sweep (`reports/strftime-oracle/`), then the
   **localtime-rs integration** vs the combined C oracle.
5. **Kani** (`reports/kani/`) + **fuzz** (`reports/fuzz/`).

## Diagnosed from the source / oracle (not guessed)

- Unknown-conversion / trailing-`%` passthrough via the `_fmt` loop tail
  (`%q`→`%q`, `%K`→`%K`, `%Eq`→`Eq` — the exact `--format` mechanics).
- C-locale strings (`c_fmt="%a %b %e %T %Y"`, etc.); `%l` of hour 1 = `" 1"`.
- `%z` zero-offset sign taken from the zone abbreviation's leading byte.
- `%s` = `timeoff(tm, gmtoff)` (civil-seconds − gmtoff).
- The C buffer return: 0/`ERANGE` iff output would reach `maxsize` (NUL needs the
  last byte) — reproduced by `strftime_limited`.

## Gate

`cargo test` 7 passed · `cargo fmt --check` clean · `cargo clippy --all-targets
-- -D warnings` clean · `cargo kani` verified · release `overflow-checks = true`.

## Non-claims

Not libc `strftime`; not locale-complete; not civil-time truth. Parity scoped to
C/C.UTF-8 + admitted tm rows/formats. ASCTIME-RS.1, DIFFTIME-RS.1,
POSIX-TZ-RUNTIME.1 are deferred siblings.
