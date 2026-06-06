#!/usr/bin/env python3
"""STRFTIME-RS.1 integration pass (gate item 6): end-to-end
`timestamp → local broken-down time → formatted string`, comparing
(localtime-rs → strftime-rs) against the combined upstream
(localtime.c + strftime.c) oracle.

localtime-rs (its published `rows` example) supplies the broken-down fields;
wday/yday are derived from the date (strftime needs them and they are a pure
function of y/m/d); the row is then formatted by strftime-rs's `rows` example.
"""
import os, subprocess, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LT_ROWS = os.path.join(ROOT, "../localtime-rs/target/release/examples/rows")
SF_ROWS = os.path.join(ROOT, "target/release/examples/rows")
COMBINED = os.path.join(ROOT, "lab/oracle/combined_harness")
ZD = os.path.join(ROOT, "../localtime-rs/lab/oracle/tzdir")

ZONES = ["America/New_York", "Europe/London", "Asia/Kathmandu", "Australia/Lord_Howe",
         "Pacific/Kiritimati", "UTC", "Europe/Dublin"]
TIMES = [0, 1000000000, 1610000000, 1620000000, 1615705200, 4102444800, -2208988800, 1735689600]
FORMATS = ["%Y-%m-%d %H:%M:%S %Z %z", "%a %b %e %T %Y", "%+", "%c", "%j %V %G %u %w",
           "%I:%M %p", "%F %T %s", "%U/%W"]

def days_from_civil(y, m, d):
    y -= 1 if m <= 2 else 0
    era = (y if y >= 0 else y - 399) // 400
    yoe = y - era * 400
    mp = m - 3 if m > 2 else m + 9
    doy = (153 * mp + 2) // 5 + d - 1
    doe = yoe * 365 + yoe // 4 - yoe // 100 + doy
    return era * 146097 + doe - 719468

def is_leap(y):
    return (y % 4 == 0 and y % 100 != 0) or y % 400 == 0

CUM = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]

def lt_rows(zone, times):
    env = dict(os.environ, LC_ALL="C.UTF-8", TZDIR=ZD)
    inp = "\n".join(str(t) for t in times) + "\n"
    p = subprocess.run([LT_ROWS, zone], input=inp.encode(), stdout=subprocess.PIPE, env=env)
    return p.stdout.decode().splitlines()

PASS = FAIL = 0
fails = []
for zone in ZONES:
    rows = lt_rows(zone, TIMES)  # ts|year|mon|day|hour|min|sec|isdst|gmtoff|abbr
    for line, t in zip(rows, TIMES):
        f = line.split("|")
        year, mon, day, hour, mn, sec, isdst, gmtoff = (int(f[i]) for i in range(1, 9))
        abbr = f[9] if f[9] else "EMPTY"
        days = days_from_civil(year, mon, day)
        wday = (days + 4) % 7  # 1970-01-01 = Thu(4); Sun=0
        yday = CUM[mon - 1] + (day - 1) + (1 if mon > 2 and is_leap(year) else 0)
        sf_row = f"{sec} {mn} {hour} {day} {mon-1} {year-1900} {wday} {yday} {isdst} {gmtoff} {abbr}"
        for fmt in FORMATS:
            # strftime-rs:
            p = subprocess.run([SF_ROWS], input=f"{sf_row}\t{fmt}\n".encode(),
                               stdout=subprocess.PIPE, env=dict(os.environ, LC_ALL="C.UTF-8"))
            rs_out = p.stdout.decode().split("|", 1)[1].rstrip("\n") if b"|" in p.stdout else ""
            # combined oracle:
            p = subprocess.run([COMBINED], input=f"{zone} {t}\t{fmt}\n".encode(),
                               stdout=subprocess.PIPE, env=dict(os.environ, LC_ALL="C.UTF-8", TZDIR=ZD))
            or_out = p.stdout.decode().rstrip("\n")
            if rs_out == or_out:
                PASS += 1
            else:
                FAIL += 1
                if len(fails) < 15:
                    fails.append(f"  {zone} t={t} fmt={fmt!r}\n    oracle={or_out!r}\n    rs    ={rs_out!r}")

print("\n".join(fails))
print("==========================")
print(f"zones={len(ZONES)} times={len(TIMES)} formats={len(FORMATS)}")
print(f"PASS={PASS} FAIL={FAIL}")
sys.exit(1 if FAIL else 0)
