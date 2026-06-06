#!/usr/bin/env python3
"""STRFTIME-RS.1 oracle sweep: compare strftime-rs vs compiled upstream strftime.c.

Explicit `struct tm` rows × every directive + composites + edges, under the C
locale. Each (row, format) pair is one harness line `fields\tFORMAT`; both
engines print `retlen|output`. Compared line-for-line (output + return length).
"""
import os, subprocess, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
H = os.path.join(ROOT, "lab/oracle/strftime_harness")
R = os.path.join(ROOT, "target/release/examples/rows")

# tm rows: "sec min hour mday mon year wday yday isdst gmtoff zone"
ROWS = [
    "40 46 1 9 8 101 0 251 0 0 UTC",               # 2001-09-09 01:46:40 UTC, Sun
    "0 0 0 1 0 70 4 0 0 0 UTC",                     # epoch
    "0 0 12 29 11 124 0 363 1 -14400 EDT",         # 2024-12-29 Sun (week-year edge)
    "0 0 12 31 11 124 2 365 0 -18000 EST",         # 2024-12-31 Tue
    "0 0 12 1 0 125 3 0 0 3600 CET",               # 2025-01-01 Wed
    "0 0 12 4 0 125 6 3 0 0 UTC",                   # 2025-01-04 Sat
    "0 0 12 29 1 124 4 59 0 0 UTC",                 # 2024-02-29 leap day, Thu
    "59 59 23 31 11 137 5 364 0 0 UTC",            # 2037-12-31 23:59:59
    "60 59 23 30 5 116 5 181 0 0 UTC",             # leap second tm_sec=60
    "0 0 12 1 0 1 1 0 0 0 UTC",                      # year 1901
    "0 0 12 1 0 -1899 1 0 0 0 UTC",                 # year 1 (pre-1900)
    "0 0 12 1 0 8100 0 0 0 0 UTC",                  # year 10000 (far future)
    "30 15 14 15 5 123 4 165 -1 19800 +0530",      # isdst unknown, half-hour +5:45-ish
    "0 0 0 1 6 123 6 181 1 -34200 EMPTY",          # negative non-hour gmtoff, empty zone
    "0 0 12 1 0 125 3 0 0 50400 VeryLongZoneName",  # +14, long zone
    "0 0 12 1 0 125 3 0 0 0 -05",                   # zone starting with '-' (z sign)
    "0 30 13 7 2 121 0 66 0 -28800 PST",           # 2021-03-07 -08:00
]

# Every directive (singly) + composites + modifiers + edges.
SPECS = list("AaBbhCcDdeFHIjklMmnpRrSsTtUuVGgvWwXxyYZz+%")
FORMATS = ["%" + c for c in SPECS] + [
    "K", "q", "Ec", "OS", "Oy", "EY", "OV", "Ou",
    "-d", "_d", "0d", "^a", "#Z",
] + [
    "%Y-%m-%dT%H:%M:%S%z (%Z) wk=%V yr=%G/%g day=%u/%w/%j",
    "[%a %A] [%b %B %h] %p %I:%M:%S %r",
    "%c | %x %X | %D %F %R %T | %v | %s",
    "lit%%end %n%t done", "trailing pct end%", "%%%%%%", "no directives here",
    "%C%y vs %Y", "%U/%W/%V", "%e|%k|%l|%H|%I",
]
FORMATS = ["%" + f if f and f[0] not in "%" and len(f) <= 3 and f[0] in "KqEO-_0^#" else f for f in FORMATS]
# normalize the bare modifier/unknown entries to have a leading %
fixed = []
for f in FORMATS:
    if f in ("K", "q", "Ec", "OS", "Oy", "EY", "OV", "Ou", "-d", "_d", "0d", "^a", "#Z"):
        fixed.append("%" + f)
    else:
        fixed.append(f)
FORMATS = fixed

def run_raw(binary, lines):
    p = subprocess.run([binary], input="".join(lines).encode(), stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, env=dict(os.environ, LC_ALL="C.UTF-8"))
    return p.stdout

pairs = [(row, fmt) for row in ROWS for fmt in FORMATS]
lines = [f"{row}\t{fmt}\n" for row, fmt in pairs]
oracle = run_raw(H, lines)
rs = run_raw(R, lines)

# Per-pair verdict: feed each pair individually so embedded newlines (%n) cannot
# blur the boundary, escaping \n/\t for an unambiguous one-line comparison.
def run_one(binary, row, fmt):
    p = subprocess.run([binary], input=f"{row}\t{fmt}\n".encode(), stdout=subprocess.PIPE,
                       stderr=subprocess.PIPE, env=dict(os.environ, LC_ALL="C.UTF-8"))
    return p.stdout

PASS = FAIL = 0
fails = []
for row, fmt in pairs:
    o = run_one(H, row, fmt)
    r = run_one(R, row, fmt)
    if o == r:
        PASS += 1
    else:
        FAIL += 1
        if len(fails) < 20:
            fails.append(f"  fmt={fmt!r} row={row!r}\n    oracle={o!r}\n    rs    ={r!r}")

stream_ok = oracle == rs
print("\n".join(fails))
print("==========================")
print(f"rows={len(ROWS)} formats={len(FORMATS)} pairs={len(pairs)}")
print(f"full-stream byte-identical: {stream_ok}")
print(f"per-pair PASS={PASS} FAIL={FAIL}")
sys.exit(0 if (FAIL == 0 and stream_ok) else 1)
