# RECEIPT — fuzz

**Tool:** `cargo-fuzz 0.13.1` (libFuzzer + ASan), Rust nightly.
**Target:** `fuzz/fuzz_targets/fmt.rs` → `strftime::__fuzz_format` — arbitrary
format strings × arbitrary `tm` fields (9 `i32`s) × buffer sizes, exercising both
`format_tm` and `strftime_limited`. Detached crate (empty `[workspace]`); the
parent gate never builds it (verified).

## What it stresses

No index OOB (name tables), no overflow in `%s` (`timeoff`), the ISO-week
arithmetic, `_yconv`, or `%z`; the C-buffer limit accounting.

## Result

```
Done 46172 runs in 61 seconds — 0 crashes
```

Throughput is bounded by the ISO-week loop, which is **unbounded exactly as in
upstream `strftime.c`** (a pathological `tm_yday` iterates in both; no panic) —
faithful, not a defect. 0 crashes / 0 panics.

Reproduce: `cargo +nightly fuzz run fmt -- -max_total_time=60`.
