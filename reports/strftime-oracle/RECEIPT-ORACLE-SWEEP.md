# RECEIPT — oracle sweep + integration

**Sweep harness:** `lab/oracle/sweep.py`. Explicit `struct tm` rows × format
strings; each pair → `retlen|output` from both engines; compared per-pair and as
full byte streams.

## Coverage

- **17 tm rows:** UTC baseline; epoch; week-year boundaries (Dec 29/31, Jan 1/4);
  Feb 29 leap day; 2037-12-31 23:59:59; **leap second `tm_sec=60`**; year 1901,
  year 1 (pre-1900), year 10000 (far future); isdst-unknown + half-hour offset;
  negative non-hour `gmtoff` + empty zone; +14 + long zone; `-`-leading zone
  (for `%z` sign); a `-08:00` row.
- **65 formats:** every directive singly (`A a B b h C c D d e F H I j k l M m n
  p R r S s T t U u V G g v W w X x y Y Z z + %`), the `E`/`O` modifiers, unknown
  conversions (`%q`, `%K`, `%-d`, `%_d`, `%0d`, `%^a`, `%#Z`), trailing `%`,
  `%%%%`, and multi-directive composites.

## Result

```
rows=17  formats=65  pairs=1105
full-stream byte-identical: True
per-pair PASS=1105  FAIL=0
```

## Integration pass (gate item 6)

`lab/oracle/integration.py` — end-to-end `timestamp → local time → formatted`:
(localtime-rs `rows` → strftime-rs `rows`) vs the combined `localtime.c` +
`strftime.c` oracle (`combined_harness`), 7 zones × 8 timestamps × 8 formats.

```
PASS=448  FAIL=0
```

## Reproduce

```
cc -I lab/admit/tzdb-2026b -o lab/oracle/strftime_harness lab/oracle/strftime_harness.c lab/admit/tzdb-2026b/strftime.c lab/admit/tzdb-2026b/localtime.c
cargo build --release --example rows
python3 lab/oracle/sweep.py
python3 lab/oracle/integration.py   # needs ../localtime-rs built + the combined harness
```
