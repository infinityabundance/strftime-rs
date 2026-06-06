#![no_main]
//! Fuzz format strings × arbitrary tm fields × buffer sizes. Must never panic
//! (no index OOB, no arithmetic overflow in %s/ISO-week/yconv/%z).
use libfuzzer_sys::fuzz_target;
fn i32_at(d: &[u8], i: usize) -> i32 {
    let mut b = [0u8; 4];
    for k in 0..4 { b[k] = *d.get(i * 4 + k).unwrap_or(&0); }
    i32::from_le_bytes(b)
}
fuzz_target!(|data: &[u8]| {
    let head = 4 * 9 + 1; // 9 i32 fields + 1 maxsize byte
    let (h, tail) = data.split_at(data.len().min(head));
    let z = if h.len() >= head { h[head - 1] } else { 0 };
    let tm = strftime::Tm {
        tm_sec: i32_at(h, 0), tm_min: i32_at(h, 1), tm_hour: i32_at(h, 2),
        tm_mday: i32_at(h, 3), tm_mon: i32_at(h, 4), tm_year: i32_at(h, 5),
        tm_wday: i32_at(h, 6), tm_yday: i32_at(h, 7), tm_isdst: i32_at(h, 8),
        tm_gmtoff: Some(i32_at(h, 6).wrapping_mul(7)),
        tm_zone: Some(if z % 3 == 0 { String::new() } else { "-X9".to_string() }),
    };
    let fmt = String::from_utf8_lossy(tail);
    strftime::__fuzz_format(&fmt, &tm, (z as usize) % 64);
});
