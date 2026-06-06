//! Print strftime-rs "retlen|output" rows matching the C harness, reading
//! stdin lines: sec min hour mday mon year wday yday isdst gmtoff zone \t FORMAT
//! (zone token "EMPTY" → tm_zone="").
use std::io::Read;
use strftime::{format_tm, Tm};
fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let Some(tab) = line.find('\t') else { continue };
        let (fields, fmt) = (&line[..tab], &line[tab + 1..]);
        let f: Vec<&str> = fields.split_whitespace().collect();
        if f.len() < 11 {
            continue;
        }
        let g = |i: usize| f[i].parse::<i32>().unwrap_or(0);
        let zone = f[10];
        let tm = Tm {
            tm_sec: g(0),
            tm_min: g(1),
            tm_hour: g(2),
            tm_mday: g(3),
            tm_mon: g(4),
            tm_year: g(5),
            tm_wday: g(6),
            tm_yday: g(7),
            tm_isdst: g(8),
            tm_gmtoff: Some(g(9)),
            tm_zone: Some(if zone == "EMPTY" {
                String::new()
            } else {
                zone.to_string()
            }),
        };
        let s = format_tm(fmt, &tm).unwrap();
        println!("{}|{}", s.len(), s);
    }
}
