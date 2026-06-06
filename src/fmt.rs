//! Port of upstream `strftime.c`'s `_fmt`/`_conv`/`_add`/`_yconv` (C locale).
//! Byte-oriented, mirroring the exact `%` / `E`-`O` / unknown control flow.

use crate::Tm;

const WDAY: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAY: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MON: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTH: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const C_FMT: &str = "%a %b %e %T %Y";
const X_FMT: &str = "%H:%M:%S";
const XL_FMT: &str = "%m/%d/%y";
const DATE_FMT: &str = "%a %b %e %H:%M:%S %Z %Y";
const TM_YEAR_BASE: i64 = 1900;

/// Format `format` into `out`, never exceeding `limit` bytes. Returns whether the
/// limit was reached (C's `p == s + maxsize`).
pub fn fmt_into(format: &str, tm: &Tm, out: &mut Vec<u8>, limit: usize) -> bool {
    fmt_rec(format.as_bytes(), tm, out, limit);
    out.len() >= limit
}

/// `_add`: append bytes while there is room (`pt < ptlim`).
fn add(out: &mut Vec<u8>, s: &[u8], limit: usize) {
    for &b in s {
        if out.len() >= limit {
            break;
        }
        out.push(b);
    }
}

/// `_conv(n, "%0?d" | "%?d" | "%d")`: C `sprintf` of an int, then `_add`.
fn conv(out: &mut Vec<u8>, n: i64, width: usize, zero: bool, limit: usize) {
    let s = if zero {
        format!("{n:0width$}")
    } else {
        format!("{n:width$}")
    };
    add(out, s.as_bytes(), limit);
}

fn fmt_rec(fb: &[u8], tm: &Tm, out: &mut Vec<u8>, limit: usize) {
    let n = fb.len();
    let mut i = 0;
    while i < n {
        let mut output_at: Option<usize> = None;
        if fb[i] == b'%' {
            // switch (*++format), with `goto label` for the E/O modifiers.
            let mut k = i;
            let mut handled = false;
            loop {
                k += 1; // ++format
                match fb.get(k) {
                    None => {
                        k -= 1; // default (trailing %): --format
                        break;
                    }
                    Some(&b'E') | Some(&b'O') => continue, // goto label
                    Some(&cc) => {
                        if cc == b'%' {
                            break; // case '%': break → tail outputs fb[k] = '%'
                        }
                        if directive(cc, tm, out, limit) {
                            handled = true;
                            break;
                        }
                        k -= 1; // default: --format (unknown conversion)
                        break;
                    }
                }
            }
            i = k;
            if !handled {
                output_at = Some(i);
            }
        } else {
            output_at = Some(i);
        }
        if let Some(p) = output_at {
            if out.len() >= limit {
                break; // C: if (pt == ptlim) break;
            }
            out.push(fb[p]);
        }
        i += 1;
    }
}

/// Handle a single conversion specifier. Returns `false` for an unknown one
/// (so the caller emits it literally, as `strftime.c`'s `default` does).
fn directive(cc: u8, tm: &Tm, out: &mut Vec<u8>, limit: usize) -> bool {
    let i64 = |x: i32| x as i64;
    match cc {
        b'A' => add(out, name(&WEEKDAY, tm.tm_wday, 7).as_bytes(), limit),
        b'a' => add(out, name(&WDAY, tm.tm_wday, 7).as_bytes(), limit),
        b'B' => add(out, name(&MONTH, tm.tm_mon, 12).as_bytes(), limit),
        b'b' | b'h' => add(out, name(&MON, tm.tm_mon, 12).as_bytes(), limit),
        b'C' => yconv(i64(tm.tm_year), TM_YEAR_BASE, true, false, out, limit),
        b'c' => fmt_rec(C_FMT.as_bytes(), tm, out, limit),
        b'D' => fmt_rec(b"%m/%d/%y", tm, out, limit),
        b'd' => conv(out, i64(tm.tm_mday), 2, true, limit),
        b'e' => conv(out, i64(tm.tm_mday), 2, false, limit),
        b'F' => fmt_rec(b"%Y-%m-%d", tm, out, limit),
        b'H' => conv(out, i64(tm.tm_hour), 2, true, limit),
        b'I' => conv(out, hour12(tm.tm_hour), 2, true, limit),
        b'j' => conv(out, i64(tm.tm_yday) + 1, 3, true, limit),
        b'k' => conv(out, i64(tm.tm_hour), 2, false, limit),
        b'l' => conv(out, hour12(tm.tm_hour), 2, false, limit),
        b'M' => conv(out, i64(tm.tm_min), 2, true, limit),
        b'm' => conv(out, i64(tm.tm_mon) + 1, 2, true, limit),
        b'n' => add(out, b"\n", limit),
        b'p' => add(out, if tm.tm_hour >= 12 { b"PM" } else { b"AM" }, limit),
        b'R' => fmt_rec(b"%H:%M", tm, out, limit),
        b'r' => fmt_rec(b"%I:%M:%S %p", tm, out, limit),
        b'S' => conv(out, i64(tm.tm_sec), 2, true, limit),
        b's' => {
            let secs = epoch_seconds(tm);
            add(out, format!("{secs}").as_bytes(), limit);
        }
        b'T' => fmt_rec(b"%H:%M:%S", tm, out, limit),
        b't' => add(out, b"\t", limit),
        b'U' => conv(
            out,
            (i64(tm.tm_yday) + 7 - i64(tm.tm_wday)) / 7,
            2,
            true,
            limit,
        ),
        b'u' => conv(
            out,
            if tm.tm_wday == 0 { 7 } else { i64(tm.tm_wday) },
            0,
            false,
            limit,
        ),
        b'V' | b'G' | b'g' => iso_week(cc, tm, out, limit),
        b'v' => fmt_rec(b"%e-%b-%Y", tm, out, limit),
        b'W' => {
            let sub = if tm.tm_wday != 0 {
                i64(tm.tm_wday) - 1
            } else {
                6
            };
            conv(out, (i64(tm.tm_yday) + 7 - sub) / 7, 2, true, limit);
        }
        b'w' => conv(out, i64(tm.tm_wday), 0, false, limit),
        b'X' => fmt_rec(X_FMT.as_bytes(), tm, out, limit),
        b'x' => fmt_rec(XL_FMT.as_bytes(), tm, out, limit),
        b'y' => yconv(i64(tm.tm_year), TM_YEAR_BASE, false, true, out, limit),
        b'Y' => yconv(i64(tm.tm_year), TM_YEAR_BASE, true, true, out, limit),
        b'Z' => {
            if let Some(z) = &tm.tm_zone {
                add(out, z.as_bytes(), limit);
            }
        }
        b'z' => zconv(tm, out, limit),
        b'+' => fmt_rec(DATE_FMT.as_bytes(), tm, out, limit),
        _ => return false, // unknown (incl. '%K' without KITCHEN_SINK)
    }
    true
}

fn name<'a>(table: &[&'a str], idx: i32, len: i32) -> &'a str {
    if idx < 0 || idx >= len {
        "?"
    } else {
        table[idx as usize]
    }
}

fn hour12(h: i32) -> i64 {
    let m = h % 12;
    (if m != 0 { m } else { 12 }) as i64
}

/// days since 1970-01-01 for (year, month 1-12, day) — for `%s`.
fn days_from_civil(mut y: i64, m: i64, d: i64) -> i64 {
    y -= i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// `%s`: `timeoff(tm, gmtoff)` — the time_t this `tm` denotes, given its offset.
fn epoch_seconds(tm: &Tm) -> i64 {
    let year = tm.tm_year as i64 + TM_YEAR_BASE;
    let days = days_from_civil(year, tm.tm_mon as i64 + 1, tm.tm_mday as i64);
    let civil = days * 86400 + tm.tm_hour as i64 * 3600 + tm.tm_min as i64 * 60 + tm.tm_sec as i64;
    civil - tm.tm_gmtoff.unwrap_or(0) as i64
}

/// `%z` (the `TM_GMTOFF` path of `strftime.c`).
fn zconv(tm: &Tm, out: &mut Vec<u8>, limit: usize) {
    let diff = match tm.tm_gmtoff {
        Some(d) => d as i64,
        None => return, // not determinable → empty
    };
    let negative = if diff < 0 {
        true
    } else if diff == 0 {
        // sign taken from the zone abbreviation's leading byte.
        tm.tm_zone
            .as_deref()
            .map(|z| z.as_bytes().first() == Some(&b'-'))
            .unwrap_or(false)
    } else {
        false
    };
    let mut d = diff;
    if negative {
        add(out, b"-", limit);
        d = -d;
    } else {
        add(out, b"+", limit);
    }
    d /= 60;
    let hhmm = (d / 60) * 100 + (d % 60);
    conv(out, hhmm, 4, true, limit);
}

/// `%y`/`%Y`/`%C`/`%g`/`%G` digit logic (`_yconv`).
fn yconv(a: i64, b: i64, convert_top: bool, convert_yy: bool, out: &mut Vec<u8>, limit: usize) {
    const DIV: i64 = 100;
    let mut trail = a % DIV + b % DIV;
    let mut lead = a / DIV + b / DIV + trail / DIV;
    trail %= DIV;
    if trail < 0 && lead > 0 {
        trail += DIV;
        lead -= 1;
    } else if lead < 0 && trail > 0 {
        trail -= DIV;
        lead += 1;
    }
    if convert_top {
        if lead == 0 && trail < 0 {
            add(out, b"-0", limit);
        } else {
            conv(out, lead, 2, true, limit);
        }
    }
    if convert_yy {
        conv(out, if trail < 0 { -trail } else { trail }, 2, true, limit);
    }
}

/// `%V`/`%G`/`%g` — the ISO 8601 week algorithm (ported verbatim).
fn iso_week(cc: u8, tm: &Tm, out: &mut Vec<u8>, limit: usize) {
    let mut year = tm.tm_year as i64;
    let mut base = TM_YEAR_BASE;
    let mut yday = tm.tm_yday as i64;
    let wday = tm.tm_wday as i64;
    let w;
    loop {
        let len = if isleap(year + base) { 366 } else { 365 };
        let bot = ((yday + 11 - wday) % 7) - 3;
        let mut top = bot - (len % 7);
        if top < -3 {
            top += 7;
        }
        top += len;
        if yday >= top {
            base += 1;
            w = 1;
            break;
        }
        if yday >= bot {
            w = 1 + (yday - bot) / 7;
            break;
        }
        base -= 1;
        yday += if isleap(year + base) { 366 } else { 365 };
    }
    let _ = &mut year;
    match cc {
        b'V' => conv(out, w, 2, true, limit),
        b'g' => yconv(year, base, false, true, out, limit),
        _ => yconv(year, base, true, true, out, limit), // 'G'
    }
}

fn isleap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
