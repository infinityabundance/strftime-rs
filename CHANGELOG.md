# Changelog

## 0.1.0

Initial release. First seal of the Rust port of upstream tzcode `strftime.c`.

- `Tm` + `format_tm` (unlimited) and `strftime_limited` (C buffer/`ERANGE`
  semantics). Every `strftime.c` directive under the C locale, the ISO-week
  algorithm, `%s`/`%z`, and the exact unknown/`%`/E-O control flow.
- Verified against the compiled upstream `strftime.c` oracle (sweep 1105/0 +
  full-stream byte-identical) and end-to-end with localtime-rs vs the combined
  `localtime.c`+`strftime.c` oracle (448/0). Kani index bound; cargo-fuzz clean.
- Zero runtime dependencies; `#![forbid(unsafe_code)]`; `overflow-checks` in release.
