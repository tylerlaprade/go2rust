use std::fmt;
use std::sync::LazyLock;

use super::ptr::Ptr;

#[derive(Clone)]
pub struct Location {
    name: &'static str,
    offset: i64,
}

pub fn fixed_zone(name: &'static str, offset: i64) -> Ptr<Location> {
    Ptr::new(Location { name, offset })
}

pub static Local: LazyLock<Ptr<Location>> = LazyLock::new(|| fixed_zone("Local", 0));

pub const RFC3339Nano: &str = "2006-01-02T15:04:05.999999999Z07:00";

#[derive(Clone, Default)]
pub struct Time {
    date: [i64; 3],
    clock: [i64; 3],
    nanoseconds: i64,
    offset: i64,
    pub zone: &'static str,
}

pub fn parse_in_location(layout: &[u8], value: &[u8], zone: &Ptr<Location>) -> Option<Time> {
    let zone = zone.get();
    let mut t = Time {
        date: [0, 1, 1],
        offset: zone.offset,
        zone: zone.name,
        ..Time::default()
    };
    let (mut layout, mut value) = (layout, value);
    while !layout.is_empty() {
        let part = ["2006", "01", "02", "15", "04", "05", ".999999999", "Z07:00"]
            .into_iter()
            .find(|p| layout.starts_with(p.as_bytes()));
        let Some(part) = part else {
            value = value.strip_prefix(&layout[..1])?;
            layout = &layout[1..];
            continue;
        };
        layout = &layout[part.len()..];
        match part {
            "2006" => t.date[0] = number(&mut value, 4, 0, 9999)?,
            "01" => t.date[1] = number(&mut value, 2, 1, 12)?,
            "02" => t.date[2] = number(&mut value, 2, 1, 31)?,
            "15" => {
                let digits = if value.get(1).is_some_and(u8::is_ascii_digit) { 2 } else { 1 };
                t.clock[0] = number(&mut value, digits, 0, 23)?
            }
            "04" => t.clock[1] = number(&mut value, 2, 0, 59)?,
            "05" => {
                t.clock[2] = number(&mut value, 2, 0, 59)?;
                t.nanoseconds = fraction(&mut value);
            }
            ".999999999" => {}
            _ => t.offset = offset(&mut value)?,
        }
    }
    let [year, month, day] = t.date;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [31, 28 + leap as i64, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month as usize - 1];
    (value.is_empty() && day <= days).then_some(t)
}

fn number(value: &mut &[u8], digits: usize, least: i64, most: i64) -> Option<i64> {
    let (n, rest) = value.split_at_checked(digits)?;
    *value = rest;
    let all_digits = n.iter().all(u8::is_ascii_digit);
    let n = n.iter().fold(0, |sum, b| sum * 10 + (*b as i64 - 48));
    (all_digits && least <= n && n <= most).then_some(n)
}

fn fraction(value: &mut &[u8]) -> i64 {
    let [b'.' | b',', rest @ ..] = *value else { return 0 };
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return 0;
    }
    *value = &rest[digits..];
    (0..9).fold(0, |sum, i| sum * 10 + if i < digits { rest[i] as i64 - 48 } else { 0 })
}

fn offset(value: &mut &[u8]) -> Option<i64> {
    let (sign, rest) = value.split_first()?;
    *value = rest;
    if *sign == b'Z' {
        return Some(0);
    }
    let hours = number(value, 2, 0, 24)?;
    *value = value.strip_prefix(b":")?;
    let seconds = (hours * 60 + number(value, 2, 0, 60)?) * 60;
    match sign {
        b'+' => Some(seconds),
        b'-' => Some(-seconds),
        _ => None,
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ([y, mo, d], [h, m, s]) = (self.date, self.clock);
        write!(f, "{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}")?;
        if self.nanoseconds > 0 {
            write!(f, ".{}", format!("{:09}", self.nanoseconds).trim_end_matches('0'))?;
        }
        if self.offset == 0 {
            return write!(f, "Z");
        }
        let minutes = self.offset.abs() / 60;
        write!(
            f,
            "{}{:02}:{:02}",
            if self.offset < 0 { '-' } else { '+' },
            minutes / 60,
            minutes % 60
        )
    }
}
