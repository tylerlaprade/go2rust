use crate::input::Input;
use crate::integer::{RANGE, SYNTAX, underscores_separate_digits};
use std::num::IntErrorKind;
use std::str::FromStr;

const DIGITS: &str = "0123456789_";
const HEX_DIGITS: &str = "0123456789aAbBcCdDeEfF_";

pub trait Float: FromStr + Into<f64> {
    const FRACTION_BITS: u32;
    const LOWEST_EXPONENT: i64;
    const HIGHEST_EXPONENT: i64;

    fn narrow(value: f64) -> Self;
}

impl Float for f32 {
    const FRACTION_BITS: u32 = Self::MANTISSA_DIGITS - 1;
    const LOWEST_EXPONENT: i64 = Self::MIN_EXP as i64 - 1;
    const HIGHEST_EXPONENT: i64 = Self::MAX_EXP as i64 - 1;

    fn narrow(value: f64) -> Self {
        value as Self
    }
}

impl Float for f64 {
    const FRACTION_BITS: u32 = Self::MANTISSA_DIGITS - 1;
    const LOWEST_EXPONENT: i64 = Self::MIN_EXP as i64 - 1;
    const HIGHEST_EXPONENT: i64 = Self::MAX_EXP as i64 - 1;

    fn narrow(value: f64) -> Self {
        value
    }
}

pub fn scan<T: Float>(input: &mut Input) -> Result<T, String> {
    input.skip_space()?;
    let text = token(input)?;
    let error = |function, reason| format!("strconv.{function}: parsing {text:?}: {reason}");
    let value = match text.split_once('p') {
        Some((number, exponent)) if !text.contains(['x', 'X']) => {
            let number = parse::<T>(number).map_err(|reason| error("ParseFloat", reason))?;
            let exponent = exponent.parse::<i64>().map_err(|e| match e.kind() {
                IntErrorKind::PosOverflow | IntErrorKind::NegOverflow => error("Atoi", RANGE),
                _ => error("Atoi", SYNTAX),
            })?;
            times_power_of_two(number, exponent)
        }
        _ => parse::<T>(&text).map_err(|reason| error("ParseFloat", reason))?,
    };
    Ok(T::narrow(value))
}

fn token(input: &mut Input) -> Result<String, String> {
    let mut text = String::new();
    if input.accept("nN", &mut text)?
        && input.accept("aA", &mut text)?
        && input.accept("nN", &mut text)?
    {
        return Ok(text);
    }
    input.accept("+-", &mut text)?;
    if input.accept("iI", &mut text)?
        && input.accept("nN", &mut text)?
        && input.accept("fF", &mut text)?
    {
        return Ok(text);
    }
    let (digits, exponent) = if input.accept("0", &mut text)? && input.accept("xX", &mut text)? {
        (HEX_DIGITS, "pP")
    } else {
        (DIGITS, "eEpP")
    };
    input.accept_all(digits, &mut text)?;
    if input.accept(".", &mut text)? {
        input.accept_all(digits, &mut text)?;
    }
    if input.accept(exponent, &mut text)? {
        input.accept("+-", &mut text)?;
        input.accept_all(DIGITS, &mut text)?;
    }
    Ok(text)
}

fn parse<T: Float>(text: &str) -> Result<f64, &'static str> {
    if !underscores_separate_digits(text) {
        return Err(SYNTAX);
    }
    let text = text.replace('_', "");
    let unsigned = text.trim_start_matches(['+', '-']);
    let value = if let Some(hex) = unsigned.strip_prefix("0x").or(unsigned.strip_prefix("0X")) {
        let magnitude = parse_hex::<T>(hex).ok_or(SYNTAX)?;
        if text.starts_with('-') {
            -magnitude
        } else {
            magnitude
        }
    } else {
        text.parse::<T>().map_err(|_| SYNTAX)?.into()
    };
    if value.is_infinite() && !unsigned.eq_ignore_ascii_case("inf") {
        return Err(RANGE);
    }
    Ok(value)
}

fn parse_hex<T: Float>(text: &str) -> Option<f64> {
    let (number, exponent) = text.split_once(['p', 'P'])?;
    let mut exponent = match exponent.parse::<i64>() {
        Ok(exponent) => exponent,
        Err(e) => match e.kind() {
            IntErrorKind::PosOverflow => i64::from(i32::MAX),
            IntErrorKind::NegOverflow => i64::from(i32::MIN),
            _ => return None,
        },
    };
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut mantissa = 0;
    let mut inexact = false;
    for (digits, shift_kept, shift_dropped) in [(whole, 0, 4), (fraction, -4, 0)] {
        for digit in digits.chars() {
            let digit = u64::from(digit.to_digit(16)?);
            if mantissa >> 60 == 0 {
                mantissa = (mantissa << 4) | digit;
                exponent = exponent.saturating_add(shift_kept);
            } else {
                inexact |= digit != 0;
                exponent = exponent.saturating_add(shift_dropped);
            }
        }
    }
    Some(round::<T>(mantissa, exponent, inexact))
}

fn times_power_of_two(value: f64, exponent: i64) -> f64 {
    if value == 0.0 || !value.is_finite() {
        return value;
    }
    let fraction_bits = f64::FRACTION_BITS;
    let bits = value.abs().to_bits();
    let fraction = bits & ((1 << fraction_bits) - 1);
    let (mantissa, biased) = match bits >> fraction_bits {
        0 => (fraction, 1),
        biased => (fraction | (1 << fraction_bits), biased.cast_signed()),
    };
    let own_exponent = biased - f64::HIGHEST_EXPONENT - i64::from(fraction_bits);
    round::<f64>(mantissa, exponent.saturating_add(own_exponent), false).copysign(value)
}

fn round<T: Float>(mut mantissa: u64, mut exponent: i64, inexact: bool) -> f64 {
    if mantissa == 0 {
        return 0.0;
    }
    let kept_bits = T::FRACTION_BITS + 3;
    let halve = |mantissa: u64| (mantissa >> 1) | (mantissa & 1);
    while mantissa >> (kept_bits - 1) == 0 {
        mantissa <<= 1;
        exponent = exponent.saturating_sub(1);
    }
    mantissa |= u64::from(inexact);
    while mantissa >> kept_bits != 0 {
        mantissa = halve(mantissa);
        exponent = exponent.saturating_add(1);
    }
    let lowest = T::LOWEST_EXPONENT - i64::from(T::FRACTION_BITS) - 2;
    while mantissa > 1 && exponent < lowest {
        mantissa = halve(mantissa);
        exponent += 1;
    }
    let round_up = mantissa & 2 != 0 && mantissa & 5 != 0;
    mantissa = (mantissa >> 2) + u64::from(round_up);
    exponent = exponent.saturating_add(2);
    if mantissa == 0 {
        return 0.0;
    }
    if exponent + i64::from(mantissa.ilog2()) > T::HIGHEST_EXPONENT {
        return f64::INFINITY;
    }
    assemble(mantissa, exponent)
}

fn assemble(mantissa: u64, exponent: i64) -> f64 {
    let half = exponent / 2;
    let high = f64::from((mantissa >> 32) as u32) * power_of_two(32);
    let low = f64::from(mantissa as u32);
    (high + low) * power_of_two(half) * power_of_two(exponent - half)
}

fn power_of_two(exponent: i64) -> f64 {
    let biased = exponent + f64::HIGHEST_EXPONENT;
    f64::from_bits(biased.cast_unsigned() << f64::FRACTION_BITS)
}
