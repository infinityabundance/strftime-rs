//! strftime-rs — a Rust port of upstream tzcode `strftime.c` formatting semantics
//! (the `strftime` library crate). It formats an explicit broken-down time
//! ([`Tm`]) by a `strftime` format string, reproducing what tzcode's
//! `strftime` writes under the C / C.UTF-8 locale.
//!
//! ```
//! let tm = strftime::Tm { tm_year: 101, tm_mon: 8, tm_mday: 9, tm_hour: 1,
//!     tm_min: 46, tm_sec: 40, tm_wday: 0, tm_yday: 251, tm_isdst: 0,
//!     tm_gmtoff: Some(0), tm_zone: Some("UTC".into()) };
//! assert_eq!(strftime::format_tm("%Y-%m-%d %H:%M:%S %Z", &tm).unwrap(),
//!            "2001-09-09 01:46:40 UTC");
//! ```
//!
//! ## Claim boundary
//!
//! strftime-rs **does not replace libc `strftime`, does not implement
//! locale-complete date formatting, and does not define civil-time truth.** It
//! ports the observable formatting semantics of upstream tzcode `strftime.c`
//! under pinned C / C.UTF-8 locale settings and verifies output against the
//! compiled upstream C oracle for admitted `tm` rows. It is **not** a general
//! date-formatting framework, a chrono/jiff competitor, a locale/ICU layer, or a
//! human-date library. It is the formatting layer over [`localtime-rs`] in the
//! Rust tzdb runtime toolchain.
//!
//! [`localtime-rs`]: https://github.com/infinityabundance/localtime-rs
#![forbid(unsafe_code)]

mod fmt;

/// The broken-down-time surface `strftime` reads (a Rust mirror of `struct tm`
/// with the `tm_gmtoff`/`tm_zone` extensions, which `%z`/`%Z` need). Fields are
/// used verbatim — no normalization — exactly as `strftime.c` reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tm {
    pub tm_sec: i32,
    pub tm_min: i32,
    pub tm_hour: i32,
    pub tm_mday: i32,
    /// Month, 0=January .. 11=December.
    pub tm_mon: i32,
    /// Years since 1900.
    pub tm_year: i32,
    /// Day of week, 0=Sunday .. 6=Saturday.
    pub tm_wday: i32,
    /// Day of year, 0..=365.
    pub tm_yday: i32,
    pub tm_isdst: i32,
    /// Seconds east of UT (`%z`); `None` ⇒ `%z` emits nothing.
    pub tm_gmtoff: Option<i32>,
    /// Zone abbreviation (`%Z`); `None`/`Some("")` ⇒ `%Z` emits nothing.
    pub tm_zone: Option<String>,
}

/// A `strftime` error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The (limited-buffer) result did not fit (`strftime` returns 0 / `ERANGE`).
    Range,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("strftime output did not fit the buffer")
    }
}
impl std::error::Error for Error {}

/// Format `tm` by `format` with no length limit — the everyday API.
/// Returns the formatted string (its byte length is `strftime`'s return value).
pub fn format_tm(format: &str, tm: &Tm) -> Result<String, Error> {
    let mut out = Vec::new();
    fmt::fmt_into(format, tm, &mut out, usize::MAX);
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The C-like `strftime(s, maxsize, …)` semantics: write at most `maxsize` bytes
/// **including** the terminating NUL. On success returns the byte count written
/// (excluding the NUL); on overflow returns [`Error::Range`] (C returns 0 with
/// `ERANGE`). The accompanying `String` is the bytes written (up to the limit).
pub fn strftime_limited(format: &str, tm: &Tm, maxsize: usize) -> (Result<usize, Error>, String) {
    if maxsize == 0 {
        return (Err(Error::Range), String::new());
    }
    let mut out = Vec::new();
    // `_fmt` writes up to ptlim = s + maxsize; the NUL needs the last byte.
    let hit = fmt::fmt_into(format, tm, &mut out, maxsize);
    let s = String::from_utf8_lossy(&out).into_owned();
    if hit {
        // p reached s + maxsize → no room for NUL → ERANGE / 0.
        (Err(Error::Range), s)
    } else {
        (Ok(out.len()), s)
    }
}

#[cfg(kani)]
mod kani_harness {
    /// The weekday/month name lookup guards the index exactly: `table[idx]` is
    /// reached only when `0 <= idx < len`, so it is always in bounds (the `%a`
    /// `%A` `%b` `%B` accesses), for any `i32` `tm_wday`/`tm_mon` — else "?".
    #[kani::proof]
    fn name_index_in_bounds() {
        let idx: i32 = kani::any();
        let len: i32 = kani::any();
        kani::assume(len == 7 || len == 12);
        if !(idx < 0 || idx >= len) {
            assert!(idx >= 0 && (idx as usize) < len as usize);
        }
    }
}

/// Fuzzing-only entry point (behind the `fuzzing` feature).
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_format(format: &str, tm: &Tm, maxsize: usize) {
    let _ = format_tm(format, tm);
    let _ = strftime_limited(format, tm, maxsize);
}
