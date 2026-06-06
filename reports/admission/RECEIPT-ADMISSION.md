# RECEIPT — admission (tzdb-2026b)

| Artifact | sha256 |
|----------|--------|
| `tzdb-2026b.tar.lz` (bundle) | `ffad46a04c8d1624197056630af475a35f3556d0887f028ac1bd33b7d47dc653` |
| `strftime.c` (712 lines) | `119fd12398d687c366df07dbbde6530caf74979ea5ec2f90718f111b4e7fb717` |
| oracle harness binary | `4b71d47bd3e0e189…` |

- **Signature:** bundle OpenPGP **GOODSIG/VALIDSIG**, key `7E37 92A9 D8AC F7D6
  33BC 1588 ED97 E90E 62AA 7E34` ("Paul Eggert").
- **Oracle build:** `cc -I<src> -o strftime_harness strftime_harness.c strftime.c
  localtime.c` (strftime.c's `%s` calls `timeoff` in localtime.c; needs the
  Makefile-generated `tzdir.h`); `gcc 16.1.1`. The harness feeds **explicit
  `struct tm` rows** (with `tm_gmtoff`/`tm_zone`) and prints `retlen|output`.
- **Combined oracle:** `combined_harness.c` links `strftime.c` + `localtime.c`
  (`tzalloc` + `localtime_rz` + `strftime`) for the end-to-end integration pass.
- **Locale:** `LC_ALL=C.UTF-8`.
- Bundle / source / harnesses are **pinned by hash, never vendored**.
