use crate::input::Input;
use std::num::IntErrorKind;

pub const SYNTAX: &str = "invalid syntax";
pub const RANGE: &str = "value out of range";

pub fn scan<T: TryFrom<i128>>(input: &mut Input, signed: bool) -> Result<T, String> {
    input.skip_space()?;
    let mut text = String::new();
    if signed {
        input.accept("+-", &mut text)?;
    }
    let mut start = text.len();
    let mut radix = 10;
    let mut digits = "0123456789_";
    let starts_with_zero = input.accept("0", &mut text)?;
    if starts_with_zero {
        (radix, digits) = if input.accept("bB", &mut text)? {
            (2, "01_")
        } else if input.accept("oO", &mut text)? {
            (8, "01234567_")
        } else if input.accept("xX", &mut text)? {
            (16, "0123456789aAbBcCdDeEfF_")
        } else {
            (8, "01234567_")
        };
        if text.len() == start + 2 {
            start = text.len();
        }
    } else {
        input.expect_more()?;
        if !input.accept(digits, &mut text)? {
            return Err("expected integer".to_string());
        }
    }
    input.accept_all(digits, &mut text)?;

    let value = parse(&text, start, radix, signed).map_err(|reason| {
        let function = if signed { "ParseInt" } else { "ParseUint" };
        format!("strconv.{function}: parsing {text:?}: {reason}")
    })?;
    T::try_from(value).map_err(|_| {
        let kind = if signed { "" } else { "unsigned " };
        format!("{kind}integer overflow on token {text}")
    })
}

fn parse(text: &str, start: usize, radix: u32, signed: bool) -> Result<i128, &'static str> {
    let magnitude =
        u64::from_str_radix(&text[start..].replace('_', ""), radix).map_err(|e| {
            match e.kind() {
                IntErrorKind::PosOverflow => RANGE,
                _ => SYNTAX,
            }
        })?;
    if !underscores_separate_digits(text) {
        return Err(SYNTAX);
    }
    let value = if text.starts_with('-') {
        -i128::from(magnitude)
    } else {
        i128::from(magnitude)
    };
    if signed && i64::try_from(value).is_err() {
        return Err(RANGE);
    }
    Ok(value)
}

pub fn underscores_separate_digits(text: &str) -> bool {
    let bytes = text.trim_start_matches(['+', '-']).as_bytes();
    let prefix = match bytes {
        [b'0', letter, ..] if b"bBoOxX".contains(letter) => 2,
        _ => 0,
    };
    let hex = prefix == 2 && bytes[1].eq_ignore_ascii_case(&b'x');
    let is_digit = |byte: &u8| byte.is_ascii_digit() || hex && byte.is_ascii_hexdigit();
    (0..bytes.len()).filter(|&i| bytes[i] == b'_').all(|i| {
        let follows_digit = i > 0 && (i == prefix || is_digit(&bytes[i - 1]));
        follows_digit && bytes.get(i + 1).is_some_and(is_digit)
    })
}
