//! Self-contained tests: explicit `Tm` rows + expected output captured from the
//! compiled upstream `strftime.c` oracle (the full sweep is `lab/oracle/sweep.py`,
//! see `reports/strftime-oracle/`).

use strftime::{format_tm, strftime_limited, Error, Tm};

/// 2001-09-09 01:46:40, Sunday (wday 0), yday 251, UTC.
fn utc_2001() -> Tm {
    Tm {
        tm_sec: 40,
        tm_min: 46,
        tm_hour: 1,
        tm_mday: 9,
        tm_mon: 8,
        tm_year: 101,
        tm_wday: 0,
        tm_yday: 251,
        tm_isdst: 0,
        tm_gmtoff: Some(0),
        tm_zone: Some("UTC".into()),
    }
}

fn f(fmt: &str, tm: &Tm) -> String {
    format_tm(fmt, tm).unwrap()
}

#[test]
fn core_directives() {
    let tm = utc_2001();
    assert_eq!(f("%Y-%m-%d %H:%M:%S", &tm), "2001-09-09 01:46:40");
    assert_eq!(f("%A %a %B %b %h", &tm), "Sunday Sun September Sep Sep");
    assert_eq!(f("%j %V %G %g %u %w", &tm), "252 36 2001 01 7 0");
    assert_eq!(f("%U %W", &tm), "36 36");
    assert_eq!(f("%I:%M:%S %p (%r)", &tm), "01:46:40 AM (01:46:40 AM)");
    assert_eq!(f("%e|%k|%l|%C|%y", &tm), " 9| 1| 1|20|01");
    assert_eq!(f("%s %z %Z", &tm), "1000000000 +0000 UTC");
    assert_eq!(f("%c", &tm), "Sun Sep  9 01:46:40 2001");
    assert_eq!(
        f("%D %F %R %T %v %x %X", &tm),
        "09/09/01 2001-09-09 01:46 01:46:40  9-Sep-2001 09/09/01 01:46:40"
    );
    assert_eq!(f("%+", &tm), "Sun Sep  9 01:46:40 UTC 2001");
}

#[test]
fn gmtoff_and_zone() {
    let mut tm = utc_2001();
    tm.tm_gmtoff = Some(-14400);
    tm.tm_zone = Some("EDT".into());
    assert_eq!(f("%z %Z", &tm), "-0400 EDT");
    tm.tm_gmtoff = Some(19800); // +05:30
    assert_eq!(f("%z", &tm), "+0530");
    tm.tm_gmtoff = Some(-34200); // -09:30
    assert_eq!(f("%z", &tm), "-0930");
    // %z with zero offset takes its sign from the zone abbreviation.
    tm.tm_gmtoff = Some(0);
    tm.tm_zone = Some("-05".into());
    assert_eq!(f("%z", &tm), "-0000");
    tm.tm_zone = Some(String::new());
    assert_eq!(f("%Z|", &tm), "|"); // empty zone → empty
}

#[test]
fn edges_and_unknown() {
    let tm = utc_2001();
    assert_eq!(f("a%qb", &tm), "a%qb"); // unknown conv passes through
    assert_eq!(f("%K", &tm), "%K"); // KITCHEN_SINK not defined
    assert_eq!(f("%%", &tm), "%");
    assert_eq!(f("end%", &tm), "end%"); // trailing %
    assert_eq!(f("%Eq", &tm), "Eq"); // E-modifier then unknown (exact tzcode mechanics)
    assert_eq!(f("%OS %Oy", &tm), "40 01"); // E/O modifiers ignored under C
    assert_eq!(f("lit%n%t", &tm), "lit\n\t");
}

#[test]
fn negative_and_extreme_years() {
    let mut tm = utc_2001();
    tm.tm_year = -1899; // year 1
    assert_eq!(f("%Y %C%y", &tm), "0001 0001");
    tm.tm_year = 8100; // year 10000
    assert_eq!(f("%Y", &tm), "10000");
    tm.tm_year = -2000; // year -100
    assert_eq!(f("%Y", &tm), "-100");
}

#[test]
fn leap_second_and_out_of_range_fields() {
    let mut tm = utc_2001();
    tm.tm_sec = 60;
    assert_eq!(f("%H:%M:%S", &tm), "01:46:60");
    tm.tm_wday = 9; // out of range → "?"
    assert_eq!(f("%a %A", &tm), "? ?");
    tm.tm_mon = -1;
    assert_eq!(f("%b %B", &tm), "? ?");
}

#[test]
fn limited_buffer_semantics() {
    let tm = utc_2001();
    // "%Y" → "2001" (4 bytes). maxsize includes the NUL.
    assert_eq!(strftime_limited("%Y", &tm, 5), (Ok(4), "2001".to_string()));
    assert_eq!(strftime_limited("%Y", &tm, 4).0, Err(Error::Range)); // needs 5 for NUL
    assert_eq!(strftime_limited("%Y", &tm, 3).0, Err(Error::Range));
    assert_eq!(strftime_limited("", &tm, 1), (Ok(0), String::new()));
    assert_eq!(strftime_limited("x", &tm, 1).0, Err(Error::Range));
}
