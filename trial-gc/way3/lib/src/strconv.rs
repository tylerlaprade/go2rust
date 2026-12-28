use std::fmt;

use super::error::Error;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    ErrRange,
    ErrSyntax,
}

#[derive(Clone, Debug)]
pub struct NumError {
    pub Err: Why,
}

impl fmt::Display for NumError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.Err == Why::ErrRange {
            "value out of range"
        } else {
            "invalid syntax"
        })
    }
}

impl std::error::Error for NumError {}

pub fn parse_int(s: &[u8]) -> Result<i64, Error> {
    let text: String = s.iter().filter(|b| **b != b'_').map(|b| *b as char).collect();
    let (minus, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(&text)),
    };
    let (base, digits) = match digits.get(..2).map(str::to_lowercase).as_deref() {
        Some("0x") => (16, &digits[2..]),
        Some("0o") => (8, &digits[2..]),
        Some("0b") => (2, &digits[2..]),
        _ if digits.len() > 1 && digits.starts_with('0') => (8, &digits[1..]),
        _ => (10, digits),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(base)) {
        return Err(Error::of(NumError { Err: Why::ErrSyntax }));
    }
    let too_big = Error::of(NumError { Err: Why::ErrRange });
    let n = i128::from_str_radix(digits, base).map_err(|_| too_big.clone())?;
    i64::try_from(if minus { -n } else { n }).map_err(|_| too_big)
}

pub fn parse_uint(s: &[u8], base: u32) -> Result<u64, Error> {
    if s.is_empty() || !s.iter().all(|b| (*b as char).is_digit(base)) {
        return Err(Error::of(NumError { Err: Why::ErrSyntax }));
    }
    let n = s
        .iter()
        .try_fold(0u32, |n, b| n.checked_mul(base)?.checked_add((*b as char).to_digit(base)?));
    n.map(u64::from).ok_or_else(|| Error::of(NumError { Err: Why::ErrRange }))
}

pub fn parse_float(s: &[u8]) -> Result<f64, Error> {
    let text = String::from_utf8_lossy(s);
    let n: f64 = text.parse().map_err(|_| Error::of(NumError { Err: Why::ErrSyntax }))?;
    if n.is_nan() {
        return Ok(f64::from_bits(0x7ff8000000000001));
    }
    if n.is_infinite() && text.contains(|c: char| c.is_ascii_digit()) {
        return Err(Error::of(NumError { Err: Why::ErrRange }));
    }
    Ok(n)
}

pub fn ParseInt(s: &[u8]) -> (i64, Error) {
    both(parse_int(s))
}

pub fn ParseFloat(s: &[u8]) -> (f64, Error) {
    both(parse_float(s))
}

fn both<T: Default>(parsed: Result<T, Error>) -> (T, Error) {
    parsed.map_or_else(|err| (T::default(), err), |value| (value, Error::default()))
}

pub fn quote(s: &[u8]) -> String {
    let mut made = String::from("\"");
    for chunk in s.utf8_chunks() {
        chunk.valid().chars().for_each(|c| escape(&mut made, c, '"'));
        chunk.invalid().iter().for_each(|b| made += &format!("\\x{b:02x}"));
    }
    made + "\""
}

pub fn quote_rune(c: char) -> String {
    let mut made = String::from("'");
    escape(&mut made, c, '\'');
    made + "'"
}

fn escape(made: &mut String, c: char, quote: char) {
    match c {
        '\x07' => made.push_str("\\a"),
        '\x08' => made.push_str("\\b"),
        '\x0c' => made.push_str("\\f"),
        '\n' => made.push_str("\\n"),
        '\r' => made.push_str("\\r"),
        '\t' => made.push_str("\\t"),
        '\x0b' => made.push_str("\\v"),
        _ if c == quote || c == '\\' => made.extend(['\\', c]),
        _ if c == '\'' || c == '"' || c.escape_debug().len() == 1 => made.push(c),
        _ if c < ' ' || c == '\x7f' => *made += &format!("\\x{:02x}", c as u32),
        _ if c as u32 <= 0xffff => *made += &format!("\\u{:04x}", c as u32),
        _ => *made += &format!("\\U{:08x}", c as u32),
    }
}
