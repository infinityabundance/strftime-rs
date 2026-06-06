# RECEIPT — Kani

**Tool:** `cargo-kani 0.67.0`. **Harness:** `name_index_in_bounds`.

Proves the weekday/month name lookup (`%a %A %b %B`) indexes its table
(`len` 7 or 12) only when `0 <= idx < len` — so `table[idx]` is always in bounds
for any `i32` `tm_wday`/`tm_mon`, else the guard yields `"?"`. Reduced-surface
pure arithmetic, per the Kani doctrine.

```
VERIFICATION:- SUCCESSFUL   (0 failures)
```

Reproduce: `cargo kani --harness name_index_in_bounds`.
