#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
use std::any::Any;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}

// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
}
fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}
fn format_nested_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
fn format_nested_slice_values<T, Inner>(slice: &[Inner]) -> String
where
    Inner: AsRef<[T]>,
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|inner| format_slice_values(inner.as_ref())).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, false)
}

fn format_any_at(value: &(dyn Any + Send + Sync), nested: bool) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
    } else if let Some(v) = value.downcast_ref::<num::Complex<f64>>() {
        go_display_value(v)
    } else if let Some(v) = value.downcast_ref::<num::Complex<f32>>() {
        go_display_value(v)
    } else if let Some(v) = value.downcast_ref::<String>() {
        v.clone()
    } else if let Some(v) = value.downcast_ref::<&str>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<bool>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<isize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<usize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Task>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// Runs an append, __store, for elements whose Go copy is not their Clone,
/// such as a struct of cells. When the append moves the slice to a new
/// backing array, the elements it carried over are replaced with __copy of
/// them, so the old array and the new one share nothing.
trait GoSliceAppendCopying<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T);
}

impl<T: Clone> GoSliceAppendCopying<T> for GoSlice<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T) {
        let __before = self.clone();
        let __len = self.len();
        __store(self);
        if !self.shares_backing_with(&__before) {
            for __i in 0..__len.min(self.len()) {
                let __value = __copy(&self.as_slice()[__i]);
                self.as_mut_slice()[__i] = __value;
            }
        }
    }
}

fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f64>>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f32>>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Task>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

fn go_install_panic_exit() {
    // Go lets a program call main again; the hook goes in once, so a
    // later call keeps the hook that go_silence_panic_hook wrapped around it.
    static __GO_PANIC_EXIT: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_EXIT.call_once(|| {
        std::panic::set_hook(Box::new(|__info| {
            let __text = go_panic_payload_text(__info.payload());
            {
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
            eprintln!("panic: {}", __text);
            std::process::exit(2);
        }));
    });
}

fn go_panic_payload_text(__payload: &dyn Any) -> String {
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return go_runtime_error_text(__text.to_string());
    }
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return go_runtime_error_text_of_string(__text.clone());
    }
    go_panic_value_text(__payload)
}

fn go_panic_value_text(__payload: &dyn Any) -> String {
    // A boxed payload holds the Go value itself, so its string is printed
    // as it is.
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return __text.clone();
    }
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return __text.to_string();
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send + Sync>>() {
        let __text = go_panic_value_text(&**__inner);
        if __text == GO_UNPRINTABLE_PANIC_VALUE {
            return format_any(&**__inner);
        }
        return __text;
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<GoCell<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
        return __err.lock().unwrap().as_ref().map(|__err| __err.to_string()).unwrap_or_else(|| String::from("nil"));
    }
    macro_rules! go_panic_display_text {
        ($($t:ty),*) => {
            $(if let Some(__value) = __payload.downcast_ref::<$t>() {
                return __value.to_string();
            })*
        };
    }
    go_panic_display_text!(i64, i32, i16, i8, u64, u32, u16, u8, usize, isize, bool, char);
    // Go prints a float in a panic as +1.500000e+000; a float32 is widened
    // to float64 first, as Go's print does.
    let __float = __payload
        .downcast_ref::<f64>()
        .copied()
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| *__value as f64));
    if let Some(__value) = __float {
        if __value.is_nan() {
            return String::from("NaN");
        }
        if __value.is_infinite() {
            return String::from(if __value > 0.0 { "+Inf" } else { "-Inf" });
        }
        let __text = format!("{:+.6e}", __value);
        if let Some((__mantissa, __exponent)) = __text.split_once('e') {
            let __exponent: i32 = __exponent.parse().unwrap_or(0);
            return format!("{}e{}{:03}", __mantissa, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
        }
        return __text;
    }
    String::from(GO_UNPRINTABLE_PANIC_VALUE)
}

const GO_UNPRINTABLE_PANIC_VALUE: &str = "(unprintable panic value)";

fn go_runtime_error_text(__text: String) -> String {
    if __text == "attempt to divide by zero" || __text == "attempt to calculate the remainder with a divisor of zero" {
        return "runtime error: integer divide by zero".to_string();
    }
    if let Some(__rest) = __text.strip_prefix("index out of bounds: the len is ") {
        if let Some((__len, __index)) = __rest.split_once(" but the index is ") {
            return format!("runtime error: index out of range [{}] with length {}", __index, __len);
        }
    }
    // A nil pointer's cell is empty, so reading through it unwraps None.
    if __text == "called `Option::unwrap()` on a `None` value" || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return "runtime error: invalid memory address or nil pointer dereference".to_string();
    }
    __text
}

fn go_runtime_error_text_of_string(__text: String) -> String {
    // panic(s) in Go raises a String, and so does a runtime error whose text
    // Rust formats: an index out of range, or a nil pointer read through
    // expect(). The constant runtime errors arrive as a &'static str, so a
    // Go string that reads like one keeps its text.
    if __text.starts_with("index out of bounds: ") || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return go_runtime_error_text(__text);
    }
    __text
}

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    if val.is::<Arc<GoCell<Option<Task>>>>() { return "*main.Task" }
    std::any::type_name_of_val(val)
}

fn go_float_string(__value: f64, __single: bool) -> String {
    // The names are prefixed: this helper is at the crate root, where a Go
    // package variable of the same name would be a static it cannot shadow.
    if __value.is_nan() {
        return "NaN".to_string();
    }
    if __value.is_infinite() {
        return if __value < 0.0 { "-Inf".to_string() } else { "+Inf".to_string() };
    }
    let __sign = if __value.is_sign_negative() { "-" } else { "" };
    let __shortest = if __single { format!("{:e}", __value.abs() as f32) } else { format!("{:e}", __value.abs()) };
    let (__mantissa, __exponent_text) = __shortest.split_once('e').unwrap();
    let __digits: String = __mantissa.chars().filter(|__c| __c.is_ascii_digit()).collect();
    let __exponent: i32 = __exponent_text.parse().unwrap();
    if __exponent < -4 || __exponent >= 6 {
        let mut __text = String::from(__sign);
        __text.push_str(&__digits[..1]);
        if __digits.len() > 1 {
            __text.push('.');
            __text.push_str(&__digits[1..]);
        }
        __text.push('e');
        __text.push(if __exponent < 0 { '-' } else { '+' });
        __text.push_str(&format!("{:02}", __exponent.abs()));
        return __text;
    }
    if __exponent < 0 {
        return format!("{}0.{}{}", __sign, "0".repeat((-__exponent - 1) as usize), __digits);
    }
    let __whole = (__exponent + 1) as usize;
    if __digits.len() <= __whole {
        return format!("{}{}{}", __sign, __digits, "0".repeat(__whole - __digits.len()));
    }
    format!("{}{}.{}", __sign, &__digits[..__whole], &__digits[__whole..])
}

// A value inside a slice or a map prints as fmt prints it: a float through
// go_float_string, anything else through its Display. The element type may
// borrow, so it is recognized by name rather than by TypeId.
fn go_display_value<T: Display>(__value: &T) -> String {
    let __name = std::any::type_name::<T>();
    if __name == "f64" {
        // T is f64.
        return go_float_string(unsafe { *(__value as *const T as *const f64) }, false);
    }
    if __name == "f32" {
        // T is f32.
        return go_float_string(unsafe { *(__value as *const T as *const f32) } as f64, true);
    }
    if __name == "num_complex::Complex<f64>" || __name == "num_complex::Complex<f32>" {
        let __single = __name.ends_with("f32>");
        let (__re, __im) = if __single {
            let __parts = unsafe { &*(__value as *const T as *const [f32; 2]) };
            (__parts[0] as f64, __parts[1] as f64)
        } else {
            let __parts = unsafe { &*(__value as *const T as *const [f64; 2]) };
            (__parts[0], __parts[1])
        };
        let __im_text = go_float_string(__im, __single);
        let __plus = if __im_text.starts_with('-') || __im_text.starts_with('+') { "" } else { "+" };
        return format!("({}{}{}i)", go_float_string(__re, __single), __plus, __im_text);
    }
    __value.to_string()
}

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<Task>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    None
}

// The elements of value, boxed, when it is an array of basic values.
fn go_format_elements(__value: &(dyn Any + Send + Sync)) -> Option<Vec<Box<dyn Any + Send + Sync>>> {
    None
}

// A nil interface value passed to a format known only at run time. The
// arguments are boxes, which cannot be nil themselves.
#[allow(dead_code)]
struct GoFormatNil;

#[allow(unused_imports)]
mod __go_runtime_format {
    use super::{format_any, __go_type_name, go_format_is_text, go_format_named_basic_value, go_format_fields_value, go_format_elements, GoFormatNil};
    use std::any::Any;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    #[allow(unused_imports)]
    use super::{GoSlice, Vec, GoCell};

// A verb with its flags, as fmt reads it from a format.
#[derive(Default, Clone, Copy)]
struct GoFormatSpec {
    plus: bool,
    minus: bool,
    sharp: bool,
    space: bool,
    zero: bool,
    width: Option<usize>,
    precision: Option<usize>,
}

// Pads text to the width of spec. A number passes the length of its sign so
// that zero padding goes between the sign and the digits.
fn go_format_pad(spec: &GoFormatSpec, text: String, sign_len: usize, zero_allowed: bool) -> String {
    let width = match spec.width {
        Some(width) => width,
        None => return text,
    };
    let len = text.chars().count();
    if len >= width {
        return text;
    }
    let fill = width - len;
    if spec.minus {
        return text + &" ".repeat(fill);
    }
    if spec.zero && zero_allowed {
        let (sign, digits) = text.split_at(sign_len);
        return format!("{}{}{}", sign, "0".repeat(fill), digits);
    }
    " ".repeat(fill) + &text
}

fn go_format_sign(spec: &GoFormatSpec, negative: bool) -> &'static str {
    if negative {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    }
}

// Whether strconv.IsPrint prints c as it is: a letter, mark, number,
// punctuation, symbol or the ASCII space. Rust's standard library has no
// table of Unicode categories, so this knows the control characters, the
// other spaces, the format characters in common use (the soft hyphen, the
// zero-width and direction marks, the byte order mark) and the private-use
// areas. It does not know which code points are unassigned.
fn go_format_is_print(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    if c.is_control() || c.is_whitespace() {
        return false;
    }
    !matches!(c as u32, 0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x8e2 | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0xe000..=0xf8ff | 0xe0001 | 0xe0020..=0xe007f | 0xf0000..=0xffffd | 0x100000..=0x10fffd)
}

// Writes text the way strconv.Quote writes the inside of a quoted string,
// with quote as the delimiter. ascii is the + flag: every character outside
// ASCII is written as an escape.
fn go_format_escape(out: &mut String, text: &str, quote: char, ascii: bool) {
    for c in text.chars() {
        match c {
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            '\\' => out.push_str("\\\\"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c == '\u{7f}' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if !go_format_is_print(c) || (ascii && !c.is_ascii()) => {
                if (c as u32) < 0x10000 {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                } else {
                    out.push_str(&format!("\\U{:08x}", c as u32));
                }
            }
            c => out.push(c),
        }
    }
}

fn go_format_quote(text: &str, quote: char, ascii: bool) -> String {
    let mut out = String::new();
    out.push(quote);
    go_format_escape(&mut out, text, quote, ascii);
    out.push(quote);
    out
}

fn go_format_integer(spec: &GoFormatSpec, verb: char, value: i128) -> Option<String> {
    let negative = value < 0;
    let magnitude = value.unsigned_abs();
    let mut digits = match verb {
        'd' | 'v' => magnitude.to_string(),
        'b' => format!("{:b}", magnitude),
        'o' | 'O' => format!("{:o}", magnitude),
        'x' => format!("{:x}", magnitude),
        'X' => format!("{:X}", magnitude),
        'c' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, c.to_string(), 0, true));
        }
        'q' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, go_format_quote(&c.to_string(), '\'', spec.plus), 0, true));
        }
        'U' => {
            // A precision above four asks for more digits.
            let digits = spec.precision.filter(|precision| *precision > 4).unwrap_or(4);
            let mut text = format!("U+{:0digits$X}", value as u64, digits = digits);
            if spec.sharp {
                if let Some(c) = u32::try_from(value).ok().and_then(char::from_u32).filter(|c| go_format_is_print(*c)) {
                    text.push_str(&format!(" '{}'", c));
                }
            }
            return Some(go_format_pad(spec, text, 0, false));
        }
        _ => return None,
    };
    let sign = go_format_sign(spec, negative);
    // A precision and zero padding both ask for a least number of digits.
    // The sign is counted in the width of zero padding; 0x, 0b and 0o are
    // not, they come on top.
    let least_digits = match spec.precision {
        // Zero with a precision of zero prints nothing but the padding.
        Some(0) if magnitude == 0 => return Some(go_format_pad(&GoFormatSpec { zero: false, ..*spec }, String::new(), 0, false)),
        Some(precision) => precision,
        None if spec.zero && !spec.minus => spec.width.unwrap_or(0).saturating_sub(sign.len()),
        None => 0,
    };
    if digits.len() < least_digits {
        digits = "0".repeat(least_digits - digits.len()) + &digits;
    }
    // The 0 that # puts before an octal number is only added to one that
    // does not start with a 0 already. %#O has it as well, after its 0o.
    let octal_zero = if spec.sharp && matches!(verb, 'o' | 'O') && !digits.starts_with('0') { "0" } else { "" };
    let prefix = match verb {
        'b' if spec.sharp => "0b",
        'O' => "0o",
        'x' if spec.sharp => "0x",
        'X' if spec.sharp => "0X",
        _ => "",
    };
    Some(go_format_pad(spec, format!("{}{}{}{}", sign, prefix, octal_zero, digits), 0, false))
}

// The digits of a float and the power of ten of the first one, from Rust's
// {:e} form, which rounds as strconv does.
fn go_format_float_digits(exponent_form: &str) -> (String, i32) {
    let (mantissa, exponent) = exponent_form.split_once('e').unwrap();
    let digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    (digits, exponent.parse().unwrap())
}

fn go_format_float_exponent(digits: &str, exponent: i32, upper: bool) -> String {
    let mut out = String::new();
    out.push_str(&digits[..1]);
    if digits.len() > 1 {
        out.push('.');
        out.push_str(&digits[1..]);
    }
    out.push(if upper { 'E' } else { 'e' });
    out.push(if exponent < 0 { '-' } else { '+' });
    out.push_str(&format!("{:02}", exponent.abs()));
    out
}

// Formats the magnitude of a float as strconv.FormatFloat does for 'e', 'f'
// and 'g'. shortest is the float printed with as few digits as identify it.
fn go_format_float_magnitude(verb: char, precision: Option<usize>, shortest: &str, with_precision: impl Fn(usize) -> String, fixed: impl Fn(usize) -> String) -> String {
    let upper = verb.is_ascii_uppercase();
    match verb.to_ascii_lowercase() {
        'e' => {
            let (digits, exponent) = go_format_float_digits(&with_precision(precision.unwrap_or(6)));
            go_format_float_exponent(&digits, exponent, upper)
        }
        'f' => fixed(precision.unwrap_or(6)),
        _ => {
            let (digits, exponent, exponent_limit) = match precision {
                None => {
                    let (digits, exponent) = go_format_float_digits(shortest);
                    (digits, exponent, 6)
                }
                Some(precision) => {
                    let precision = precision.max(1);
                    let (digits, exponent) = go_format_float_digits(&with_precision(precision - 1));
                    let digits = digits.trim_end_matches('0');
                    let digits = if digits.is_empty() { "0".to_string() } else { digits.to_string() };
                    let mut limit = precision as i32;
                    if limit > digits.len() as i32 && digits.len() as i32 >= exponent + 1 {
                        limit = digits.len() as i32;
                    }
                    (digits, exponent, limit)
                }
            };
            if exponent < -4 || exponent >= exponent_limit {
                return go_format_float_exponent(&digits, exponent, upper);
            }
            if exponent < 0 {
                return format!("0.{}{}", "0".repeat((-exponent - 1) as usize), digits);
            }
            let whole = (exponent + 1) as usize;
            if digits.len() <= whole {
                return format!("{}{}", digits, "0".repeat(whole - digits.len()));
            }
            format!("{}.{}", &digits[..whole], &digits[whole..])
        }
    }
}

fn go_format_float(spec: &GoFormatSpec, verb: char, value: f64, single: bool) -> Option<String> {
    // fmt also writes a float in binary (%b) and in hex (%x). Neither is
    // done here.
    if matches!(verb, 'b' | 'x' | 'X') {
        panic!("go2rust: %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if !matches!(verb, 'v' | 'e' | 'E' | 'f' | 'F' | 'g' | 'G') {
        return None;
    }
    if spec.sharp {
        panic!("go2rust: the # flag on %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if value.is_nan() {
        let sign = if spec.plus { "+" } else if spec.space { " " } else { "" };
        return Some(go_format_pad(spec, format!("{}NaN", sign), 0, false));
    }
    let negative = value.is_sign_negative();
    if value.is_infinite() {
        // +Inf keeps its sign, unless the space flag asks for a space there.
        let sign = if negative { "-" } else if spec.space && !spec.plus { " " } else { "+" };
        return Some(go_format_pad(spec, format!("{}Inf", sign), 0, false));
    }
    let magnitude = value.abs();
    // A float32 keeps the digits of the float32, not of the float64 it was
    // widened to.
    let narrow = magnitude as f32;
    let shortest = if single { format!("{:e}", narrow) } else { format!("{:e}", magnitude) };
    let with_precision = |precision: usize| if single { format!("{:.*e}", precision, narrow) } else { format!("{:.*e}", precision, magnitude) };
    let fixed = |precision: usize| if single { format!("{:.*}", precision, narrow) } else { format!("{:.*}", precision, magnitude) };
    let verb = if verb == 'v' { 'g' } else { verb };
    let digits = go_format_float_magnitude(verb, spec.precision, &shortest, with_precision, fixed);
    let sign = go_format_sign(spec, negative);
    Some(go_format_pad(spec, format!("{}{}", sign, digits), sign.len(), true))
}

// %x and %X of a string or a []byte: two digits for each byte. A precision
// counts bytes here, not characters.
fn go_format_hex(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> String {
    let bytes = match spec.precision {
        Some(precision) if precision < bytes.len() => &bytes[..precision],
        _ => bytes,
    };
    let prefix = if !spec.sharp { "" } else if verb == 'x' { "0x" } else { "0X" };
    let digits: Vec<String> = bytes.iter().map(|b| if verb == 'x' { format!("{:02x}", b) } else { format!("{:02X}", b) }).collect();
    let text = if spec.space {
        digits.iter().map(|d| format!("{}{}", prefix, d)).collect::<Vec<_>>().join(" ")
    } else if digits.is_empty() {
        String::new()
    } else {
        format!("{}{}", prefix, digits.concat())
    };
    go_format_pad(spec, text, 0, true)
}

fn go_format_string(spec: &GoFormatSpec, verb: char, text: &str) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, text.as_bytes()));
    }
    let truncated: String = match spec.precision {
        Some(precision) => text.chars().take(precision).collect(),
        None => text.to_string(),
    };
    let formatted = match verb {
        's' | 'v' => truncated,
        'q' => {
            // strconv.CanBackquote: no backquote, no ASCII control character
            // but tab, and no byte order mark.
            let raw = truncated.chars().all(|c| if c.is_ascii() { (c >= ' ' || c == '\t') && c != '\u{60}' && c != '\u{7f}' } else { c != '\u{feff}' });
            if spec.sharp && raw {
                format!("\u{60}{}\u{60}", truncated)
            } else {
                go_format_quote(&truncated, '"', spec.plus)
            }
        }
        _ => return None,
    };
    Some(go_format_pad(spec, formatted, 0, true))
}

// A []byte prints as text for the verbs that print a string.
fn go_format_bytes(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, bytes));
    }
    if !matches!(verb, 's' | 'q') {
        return None;
    }
    // A precision counts characters, and a byte that is not UTF-8 counts as
    // one. It is applied first: what is cut off has no say in how the rest
    // is written.
    let mut kept = bytes.len();
    if let Some(precision) = spec.precision {
        let (mut count, mut end) = (0, 0);
        'chunks: for chunk in bytes.utf8_chunks() {
            for c in chunk.valid().chars() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += c.len_utf8();
            }
            for _ in chunk.invalid() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += 1;
            }
        }
        kept = end;
    }
    let bytes = &bytes[..kept];
    let spec = &GoFormatSpec { precision: None, ..*spec };
    match std::str::from_utf8(bytes) {
        Ok(text) => go_format_string(spec, verb, text),
        // %q writes a byte that is not UTF-8 as an escape.
        Err(_) if verb == 'q' => {
            let mut quoted = String::from("\"");
            for chunk in bytes.utf8_chunks() {
                go_format_escape(&mut quoted, chunk.valid(), '"', spec.plus);
                for byte in chunk.invalid() {
                    quoted.push_str(&format!("\\x{:02x}", byte));
                }
            }
            quoted.push('"');
            Some(go_format_pad(spec, quoted, 0, true))
        }
        // %s would have to write the byte as it is, and the result is a Rust
        // String, which cannot hold it.
        Err(_) => panic!("go2rust: %s of a []byte that is not UTF-8 is not supported in a format that is only known at run time"),
    }
}

// Formats one argument for one verb. None means the verb does not apply to
// the argument's type, which fmt reports in the output.
fn go_format_argument(spec: &GoFormatSpec, verb: char, value: &(dyn Any + Send + Sync)) -> Option<String> {
    if verb == 'T' {
        return Some(go_format_pad(spec, __go_type_name(value).to_string(), 0, true));
    }
    if verb == 'p' {
        panic!("go2rust: %p is not supported in a format that is only known at run time");
    }
    // %+v and %#v ask for field names and Go syntax. A number or a bool has
    // neither, so it prints as %v prints it, with two exceptions for %#v: an
    // unsigned integer is written in hex and a string in quotes.
    let (plus_v, sharp_v) = (verb == 'v' && spec.plus, verb == 'v' && spec.sharp);
    let basic = GoFormatSpec { plus: spec.plus && !plus_v, sharp: spec.sharp && !sharp_v, ..*spec };
    macro_rules! signed {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    signed!(i8, i16, i32, i64, isize);
    // A rune taken from a range over a string can be a Rust char; it is a
    // Go rune, an int32.
    if let Some(v) = value.downcast_ref::<char>() {
        return go_format_integer(&basic, verb, *v as i128);
    }
    macro_rules! unsigned {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                if sharp_v {
                    return go_format_integer(&GoFormatSpec { sharp: true, ..basic }, 'x', *v as i128);
                }
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    unsigned!(u8, u16, u32, u64, usize);
    if let Some(v) = value.downcast_ref::<f64>() {
        return go_format_float(&basic, verb, *v, false);
    }
    if let Some(v) = value.downcast_ref::<f32>() {
        return go_format_float(&basic, verb, *v as f64, true);
    }
    if let Some(v) = value.downcast_ref::<bool>() {
        return if matches!(verb, 't' | 'v') { Some(go_format_pad(&basic, v.to_string(), 0, true)) } else { None };
    }
    let string_verb = if sharp_v { 'q' } else { verb };
    if let Some(v) = value.downcast_ref::<String>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<&str>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
        let guard = v.lock().unwrap();
        let bytes: &[u8] = guard.as_deref().unwrap_or(&[]);
        if let Some(text) = go_format_bytes(spec, verb, bytes) {
            return Some(text);
        }
        // Any other verb is applied to each byte, between brackets. A verb
        // that does not fit a number is reported for each byte. %#v writes
        // the slice as Go source, which is not done here.
        if !sharp_v {
            let items: Vec<String> = bytes.iter().map(|byte| go_format_integer(&basic, verb, *byte as i128).unwrap_or_else(|| format!("%!{}(uint8={})", verb, go_format_integer(&basic, 'd', *byte as i128).unwrap_or_default()))).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A slice of strings, numbers or bools: the verb, with its width and
    // flags, is applied to each element, between brackets, as fmt does
    // (%q of []string is ["a" "b"]). An element the verb does not fit is
    // reported in its place. A plain %v is left to Println's form below.
    let plain_v = verb == 'v' && spec.width.is_none() && spec.precision.is_none() && !spec.plus && !spec.sharp && !spec.space;
    macro_rules! basic_slice {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<$t>>>>>() {
                if !plain_v && !sharp_v {
                    let guard = v.lock().unwrap();
                    let items: Vec<String> = guard.as_ref().map(|values| values.iter().map(|item| {
                        let item: &(dyn Any + Send + Sync) = item;
                        go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
                    }).collect()).unwrap_or_default();
                    return Some(format!("[{}]", items.join(" ")));
                }
            })*
        };
    }
    basic_slice!(String, i64, i32, i16, i8, u64, u32, u16, f64, f32, bool);
    // An array of them the same way. An array of bytes is the text or the
    // hex of those bytes for %s, %q, %x and %X, as a []byte is.
    if !plain_v && !sharp_v {
        if let Some(items) = go_format_elements(value) {
            let bytes: Option<Vec<u8>> = items.iter().map(|item| item.downcast_ref::<u8>().copied()).collect();
            if let Some(bytes) = bytes.filter(|bytes| !bytes.is_empty()) {
                if let Some(text) = go_format_bytes(spec, verb, &bytes) {
                    return Some(text);
                }
            }
            let items: Vec<String> = items.iter().map(|item| {
                let item: &(dyn Any + Send + Sync) = item.as_ref();
                go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
            }).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A value with a String or an Error method is the text that method
    // returns, for the verbs that print a string.
    if go_format_is_text(value) && !sharp_v && matches!(verb, 'v' | 's' | 'q' | 'x' | 'X') {
        return go_format_string(&basic, verb, &format_any(value));
    }
    if let Some(inner) = go_format_named_basic_value(value) {
        return go_format_argument(spec, verb, inner.as_ref());
    }
    // Any other value prints as Println prints it, for a plain %v. fmt
    // applies a width, a precision, a flag or another verb to each field or
    // element, which is not done here. nil is one text.
    if plus_v && spec.width.is_none() && spec.precision.is_none() && !spec.space {
        if let Some(text) = go_format_fields_value(value) {
            return Some(text);
        }
    }
    if verb == 'v' && !plus_v && !sharp_v {
        let text = format_any(value);
        if text == "<nil>" {
            return Some(go_format_pad(spec, text, 0, true));
        }
        if spec.width.is_none() && spec.precision.is_none() && !spec.space {
            return Some(text);
        }
    }
    panic!("go2rust: %{}{}{} of a {} is not supported in a format that is only known at run time", if spec.plus { "+" } else { "" }, if spec.sharp { "#" } else { "" }, verb, __go_type_name(value));
}

// The number after % or after the dot: digits, or * for the next argument.
// Ok(None) is no number. Err is a * whose argument is not a usable integer.
fn go_format_number(chars: &mut std::iter::Peekable<std::str::Chars>, args: &[Box<dyn Any + Send + Sync>], next: &mut usize) -> Result<Option<i64>, ()> {
    if chars.peek() == Some(&'*') {
        chars.next();
        let arg: &(dyn Any + Send + Sync) = match args.get(*next) {
            Some(arg) => arg.as_ref(),
            None => return Err(()),
        };
        *next += 1;
        // fmt takes any integer type here, a defined one too, as the
        // integer inside its newtype.
        let __named_basic = go_format_named_basic_value(arg);
        let arg: &(dyn Any + Send + Sync) = match __named_basic.as_ref() {
            Some(__inner) => __inner.as_ref(),
            None => arg,
        };
        let mut value: Option<i128> = None;
        macro_rules! integer {
            ($($t:ty),*) => {
                $(if let Some(v) = arg.downcast_ref::<$t>() {
                    value = Some(*v as i128);
                })*
            };
        }
        integer!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
        return match value {
            Some(value) if value.abs() <= 1_000_000 => Ok(Some(value as i64)),
            _ => Err(()),
        };
    }
    let mut value: Option<i64> = None;
    while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
        value = Some(value.unwrap_or(0).saturating_mul(10).saturating_add(digit as i64));
        chars.next();
    }
    Ok(value.filter(|value| *value <= 1_000_000))
}

// Whether value is of a type that go_format_argument formats itself.
fn go_format_is_basic(value: &(dyn Any + Send + Sync)) -> bool {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, bool, String, &str, Arc<GoCell<Option<Vec<u8>>>>)
}

// A nil interface value: the nil literal, or a nil interface value boxed as
// the program boxes one.
fn go_format_is_nil(value: &(dyn Any + Send + Sync)) -> bool {
    value.is::<GoFormatNil>()
}

// An argument as fmt names it when it does not fit the format: type=value.
// The value is written as %v writes it, with the width, the precision and
// the flags of the verb that did not fit.
fn go_format_typed_value(spec: &GoFormatSpec, value: &(dyn Any + Send + Sync)) -> String {
    if go_format_is_nil(value) {
        return "<nil>".to_string();
    }
    let text = go_format_argument(spec, go_format_plain_verb(value), value).unwrap_or_default();
    format!("{}={}", __go_type_name(value), text)
}

// The verb that writes value as %v does and leaves the flags as they are.
// %v itself would read + and # as %+v and %#v.
fn go_format_plain_verb(value: &(dyn Any + Send + Sync)) -> char {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    if is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize) {
        'd'
    } else if is_one_of!(f32, f64) {
        'g'
    } else if value.is::<bool>() {
        't'
    } else if is_one_of!(String, &str) {
        's'
    } else {
        'v'
    }
}

// fmt.Sprintf for a format that is only known when the program runs. A
// format written as a literal is expanded when the program is translated and
// does not come here. wraps is true for fmt.Errorf, where %w prints as %v.
pub(super) fn go_sprintf(format: &str, args: &[Box<dyn Any + Send + Sync>], wraps: bool) -> String {
    let mut out = String::new();
    let mut next = 0;
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = GoFormatSpec::default();
        loop {
            match chars.peek() {
                Some('+') => spec.plus = true,
                Some('-') => spec.minus = true,
                Some('#') => spec.sharp = true,
                Some(' ') => spec.space = true,
                Some('0') => spec.zero = true,
                _ => break,
            }
            chars.next();
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        match go_format_number(&mut chars, args, &mut next) {
            // A negative width from an argument means left alignment.
            Ok(Some(width)) if width < 0 => {
                spec.minus = true;
                spec.width = Some((-width) as usize);
            }
            Ok(width) => spec.width = width.map(|width| width as usize),
            Err(()) => out.push_str("%!(BADWIDTH)"),
        }
        if chars.peek() == Some(&'.') {
            chars.next();
            match go_format_number(&mut chars, args, &mut next) {
                Ok(Some(precision)) if precision < 0 => out.push_str("%!(BADPREC)"),
                Ok(precision) => spec.precision = Some(precision.unwrap_or(0) as usize),
                Err(()) => out.push_str("%!(BADPREC)"),
            }
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        let verb = match chars.next() {
            Some(verb) => verb,
            None => {
                out.push_str("%!(NOVERB)");
                break;
            }
        };
        if verb == '%' {
            out.push('%');
            continue;
        }
        let arg = match args.get(next) {
            Some(arg) => arg,
            None => {
                out.push_str(&format!("%!{}(MISSING)", verb));
                continue;
            }
        };
        next += 1;
        // In fmt.Errorf %w prints an error as %v does. A number, a string, a
        // bool or a []byte is not an error, and fmt reports the verb: once
        // for a scalar, and for each byte of a []byte.
        // A nil interface value prints <nil> for %v and %T, and fmt reports
        // any other verb.
        if go_format_is_nil(arg.as_ref()) {
            if matches!(verb, 'v' | 'T') {
                out.push_str(&go_format_pad(&spec, "<nil>".to_string(), 0, true));
            } else {
                out.push_str(&format!("%!{}(<nil>)", verb));
            }
            continue;
        }
        let verb = if verb == 'w' && wraps && !go_format_is_basic(arg.as_ref()) { 'v' } else { verb };
        match go_format_argument(&spec, verb, arg.as_ref()) {
            Some(text) => out.push_str(&text),
            None => out.push_str(&format!("%!{}({})", verb, go_format_typed_value(&spec, arg.as_ref()))),
        }
    }
    if next < args.len() {
        let extra: Vec<String> = args[next..].iter().map(|arg| go_format_typed_value(&GoFormatSpec::default(), arg.as_ref())).collect();
        out.push_str(&format!("%!(EXTRA {})", extra.join(", ")));
    }
    out
}
}
use __go_runtime_format::go_sprintf;

#[derive(Debug, Clone)]
pub struct Task {
    pub name: Arc<GoCell<Option<String>>>,
    pub priority: Arc<GoCell<Option<i64>>>,
    pub index: Arc<GoCell<Option<i64>>>,
}

impl Task {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.priority.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.index.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            priority: __go_clone_1_0,
            index: __go_clone_2_0,
        }
    }
}


impl Default for Task {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            name: __go_default_0_0,
            priority: __go_default_1_0,
            index: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.name.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.name.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.priority.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.priority.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.index.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.index.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Name:{} Priority:{} index:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2);
        }
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone, Default)]
pub struct PQ(pub Arc<GoCell<Option<Vec<Arc<GoCell<Option<Task>>>>>>>);

impl Display for PQ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice_wrapped(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct Matrix(pub Arc<GoCell<Option<[[f64; 3]; 3]>>>);

impl Default for Matrix {
    fn default() -> Self {
        Matrix(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 3, _>(|_| 0.0))))))
    }
}

impl Matrix {
    pub fn __go_value_clone(&self) -> Self {
        Matrix(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Matrix {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Matrix {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_nested_slice(&self.0))
    }
}


impl PQ {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        if {
            let __tmp_x = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            __tmp_x != __tmp_y
        } {
        return {
            let __tmp_x = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            __tmp_x > __tmp_y
        };
    }
        return {
            let __tmp_x = { let __selector_holder = (*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = (*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let new_val = i.lock().unwrap().as_ref().unwrap().clone(); *(*{ let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
        { let new_val = j.lock().unwrap().as_ref().unwrap().clone(); *(*{ let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
    }

    pub fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        let mut t = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<Task>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.Task")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.Task")
        }
    }).clone();
        { let new_val = { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64; *(*t.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
        { let new_val = { let __base = self.0.clone(); let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push(t.clone()); Arc::new(GoCell::new(Some(PQ(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; *self = new_val.lock().unwrap().take().unwrap_or_default(); };
    }

    pub fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let mut old = Arc::new(GoCell::new(Some((*self).clone())));
        let mut n = Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64)));
        let mut t = { let __seq_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.clone();
        { let __idx = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __rhs = Default::default(); (*{ let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let new_val = PQ(Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = 0; let __high = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __max = __source_cap; __seq.reslice3(__low, __high, __max) })))); *self = new_val; };
        { let new_val = -1; *(*t.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
        return Arc::new(GoCell::new(Some(Box::new(t.clone()) as Box<dyn Any + Send + Sync>)));
    }
}

impl sort::r#mod::Interface for PQ {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        if {
            let __tmp_x = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            __tmp_x != __tmp_y
        } {
        return {
            let __tmp_x = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*(*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap().as_ref().unwrap());
            __tmp_x > __tmp_y
        };
    }
        return {
            let __tmp_x = { let __selector_holder = (*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = (*{ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let new_val = i.lock().unwrap().as_ref().unwrap().clone(); *(*{ let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
        { let new_val = j.lock().unwrap().as_ref().unwrap().clone(); *(*{ let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.lock().unwrap().as_ref().unwrap()).index.lock().unwrap() = Some(new_val); };
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<PQ>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct PQPtr(pub Arc<GoCell<Option<PQ>>>);

impl std::fmt::Display for PQPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl container_heap::r#mod::Interface for PQPtr {
    fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let __recv_ptr: *mut PQ = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut PQ };
        let __recv = unsafe { &mut *__recv_ptr };
        PQ::pop(__recv)
    }
    fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        let __recv_ptr: *mut PQ = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut PQ };
        let __recv = unsafe { &mut *__recv_ptr };
        PQ::push(__recv, x)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn container_heap::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn container_heap::r#mod::Interface + Send + Sync>
    }
    fn __go_eq_interface(&self, other: &(dyn container_heap::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<PQPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for PQPtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const PQ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const PQ };
        let __recv = unsafe { &*__recv_ptr };
        PQ::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const PQ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const PQ };
        let __recv = unsafe { &*__recv_ptr };
        PQ::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const PQ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const PQ };
        let __recv = unsafe { &*__recv_ptr };
        PQ::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<PQPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Matrix {
    pub fn mul(&self, b: Arc<GoCell<Option<Matrix>>>) -> Arc<GoCell<Option<Matrix>>> {
    let mut c: Arc<GoCell<Option<Matrix>>> = Arc::new(GoCell::new(Some(Default::default())));

        for i in 0..((3) as i64) {
        for j in 0..((3) as i64) {
        for k in 0..((3) as i64) {
        { let __outer_idx = (i) as usize; let __idx = (j) as usize; let __rhs = {
            let __tmp_x = ({ let __seq_holder = self.0.clone(); let __seq_index = (i) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })[(k) as usize].clone();
            let __tmp_y = ({ let __seq_holder = { let __named_array = (*b.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (k) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })[(j) as usize].clone();
            __tmp_x * __tmp_y
        }; let __seq_holder = { let __named_array = (*c.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = &mut __seq_guard.as_mut().unwrap()[__outer_idx]; __seq[__idx] = __seq[__idx] + __rhs; };
    }
    }
    }
        c.clone()
    }
}

pub fn fib(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<math_big::int::Int>>> {
    let (mut a, mut b) = (math_big::new_int(Arc::new(GoCell::new(Some(0 as i64)))), math_big::new_int(Arc::new(GoCell::new(Some(1 as i64)))));
    for _ in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __method_args = (a.clone(), b.clone(),); { let __recv = a.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(__method_args.0, __method_args.1); __result } };
        {
            let __tmp_0 = b.clone();
            let __tmp_1 = a.clone();
            a = __tmp_0.clone();
            b = __tmp_1.clone();
        };
    }
    return a.clone();
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::container_heap::__go_init_all();
    ::container_list::__go_init_all();
    ::encoding_binary::__go_init_all();
    ::encoding_hex::__go_init_all();
    ::hash::__go_init_all();
    ::hash_crc32::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_big::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_cmplx::__go_init_all();
    ::math_rand::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut pq = Arc::new(GoCell::new(Some(PQ(Arc::new(GoCell::new(Some(Vec::<Arc<GoCell<Option<Task>>>>::new())))))));
    container_heap::init(Arc::new(GoCell::new(Some(Box::new(PQPtr(pq.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))));
    for (__range_index, n) in vec!["write".to_string(), "test".to_string(), "deploy".to_string(), "review".to_string(), "plan".to_string()].iter().enumerate() {
        let i = __range_index as i64;
        container_heap::push(Arc::new(GoCell::new(Some(Box::new(PQPtr(pq.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Task { name: Arc::new(GoCell::new(Some((*n).clone()))), priority: Arc::new(GoCell::new(Some({ let __tmp_x = ({ let __tmp_x = i; let __tmp_y = 7; __tmp_x * __tmp_y }); let __tmp_y = 4; __tmp_x % __tmp_y }))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))));
    }
    let mut t = { let __seq_holder = { let __named_slice = (*pq.lock().unwrap().as_ref().unwrap()).0.clone(); __named_slice }; let __seq_index = (2) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.clone();
    { let new_val = 10; *(*t.lock().unwrap().as_ref().unwrap()).priority.lock().unwrap() = Some(new_val); };
    container_heap::fix(Arc::new(GoCell::new(Some(Box::new(PQPtr(pq.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))), Arc::new(GoCell::new(Some({ let __selector_holder = (*t.lock().unwrap().as_ref().unwrap()).index.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))));
    while { let __tmp_x = { let __recv = pq.clone(); let __recv_ptr: *const PQ = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const PQ }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        let mut t = ({
        let val = container_heap::pop(Arc::new(GoCell::new(Some(Box::new(PQPtr(pq.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>)))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<Task>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.Task")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.Task")
        }
    }).clone();
        print!("{}:{} ", format!("{}", (*{ let __field = (*t.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*t.lock().unwrap().as_ref().unwrap()).priority.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }
    println!();
    let mut l = container_list::new();
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x <= __tmp_y } {
        { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_back(Arc::new(GoCell::new(Some(Box::new({ let __bin_i = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_i * __bin_i }) as Box<dyn Any + Send + Sync>)))); __result };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    { let __method_args = ({ let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.back(); __result },); { let __recv = l.clone(); let __recv_ptr: *mut container_list::r#mod::List = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut container_list::r#mod::List }; let __result = unsafe { &mut *__recv_ptr }.move_to_front(__method_args.0); __result } };
    { let __method_args = ({
    let __recv = { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.front(); __result };
    let __recv_ptr: *const container_list::r#mod::Element = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::Element };
    let __result = unsafe { &*__recv_ptr }.next();
    __result
},); { let __recv = l.clone(); let __recv_ptr: *mut container_list::r#mod::List = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut container_list::r#mod::List }; let __result = unsafe { &mut *__recv_ptr }.remove(__method_args.0); __result } };
    let mut e = { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.front(); __result };
    while { let __nil_result = (*e.lock().unwrap()).is_some(); __nil_result } {
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", go_format_plus(false, || format!("{}", { let __text = match (*e.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))); let __print_is_string_0 = { let __print_holder = (*e.lock().unwrap().as_ref().unwrap()).value.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_1 = true; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });
        { let new_val = { let __recv = e.clone(); let __recv_ptr: *const container_list::r#mod::Element = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::Element }; let __result = unsafe { &*__recv_ptr }.next(); __result }.clone(); e = new_val; };
    }
    println!("{}", format!("{}", { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    println!("{} {}", go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*fib(Arc::new(GoCell::new(Some(100)))).lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text })), format!("{}", (*math_big::__go_nil_recv_int_string(fib(Arc::new(GoCell::new(Some(10))))).lock().unwrap().as_ref().unwrap())));
    let mut f = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
    { let __recv = f.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.mul_range(Arc::new(GoCell::new(Some(1 as i64))), Arc::new(GoCell::new(Some(30 as i64)))); __result };
    { let __go_print_arg_1 = { let __recv = f.clone(); let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int }; let __result = unsafe { &*__recv_ptr }.bit_len(); __result }; let __go_print_arg_2 = {
    let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
    let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
    let __result = unsafe { &mut *__recv_ptr }.r#mod(
        f.clone(),
        math_big::new_int(Arc::new(GoCell::new(Some(1000007 as i64)))),
    );
    __result
}; let __go_print_value = println!("{} {} {}", go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*f.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text })), format!("{}", __go_print_arg_1), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*__go_print_arg_2.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }))); __go_print_value };
    let mut r = math_big::new_rat(Arc::new(GoCell::new(Some(3 as i64))), Arc::new(GoCell::new(Some(4 as i64))));
    { let __method_args = (
    r.clone(),
    math_big::new_rat(Arc::new(GoCell::new(Some(5 as i64))), Arc::new(GoCell::new(Some(6 as i64)))),); { let __recv = r.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(__method_args.0, __method_args.1); __result } };
    { let __go_print_arg_3 = { let __recv = r.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.float_string(Arc::new(GoCell::new(Some(5)))); __result }; let __go_print_value = println!("{} {}", go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*r.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text })), format!("{}", { let __v = (*__go_print_arg_3.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let (mut x, _) = { let __recv = {
    let __recv = Arc::new(GoCell::new(Some(math_big::float::Float::default())));
    let __recv_ptr: *mut math_big::float::Float = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::float::Float };
    let __result = unsafe { &mut *__recv_ptr }.set_prec(
        Arc::new(GoCell::new(Some(100 as u64))),
    );
    __result
}; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.set_string(Arc::new(GoCell::new(Some("1.1".to_string())))); __result };
    println!("{} {}", format!("{}", (*{ let __recv = x.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.text(Arc::new(GoCell::new(Some(('g' as u8) as u8))), Arc::new(GoCell::new(Some(25)))); __result }.lock().unwrap().as_ref().unwrap())), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.exp(
            math_big::new_int(Arc::new(GoCell::new(Some(2 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(127 as i64)))),
            Arc::new(GoCell::new(None)),
        );
        __result
    }.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text })));
    let mut p = math_big::new_int(Arc::new(GoCell::new(Some(2147483647 as i64))));
    println!("{} {}", format!("{}", { let __recv = p.clone(); let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int }; let __result = unsafe { &*__recv_ptr }.probably_prime(Arc::new(GoCell::new(Some(20)))); __result }), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.g_c_d(
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(None)),
            math_big::new_int(Arc::new(GoCell::new(Some(462 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(1071 as i64)))),
        );
        __result
    }.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text })));
    println!("{} {} {} {} {}", format!("{}", 9223372036854775807i64), format!("{}", i64::MIN), format!("{}", (*Arc::new(GoCell::new(Some(math::MAX_UINT64 as u64))).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string((math::SMALLEST_NONZERO_FLOAT64) as f64, false); __text }, { let __text = go_float_string((math::MAX_FLOAT32) as f64, false); __text });
    println!("{} {} {} {} {}", { let __text = go_float_string((math::inf(Arc::new(GoCell::new(Some(1))))) as f64, false); __text }, { let __text = go_float_string((-(math::inf(Arc::new(GoCell::new(Some(1)))))) as f64, false); __text }, { let __text = go_float_string((math::na_n()) as f64, false); __text }, { let __text = go_float_string((math::copysign(Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(-1.0))))) as f64, false); __text }, { let __text = go_float_string(({ let __tmp_x = 1.0; let __tmp_y = math::inf(Arc::new(GoCell::new(Some(-1)))); __tmp_x / __tmp_y }) as f64, false); __text });
    println!("{} {} {} {} {}", { let __text = go_float_string((math::floor(Arc::new(GoCell::new(Some(-2.5))))) as f64, false); __text }, { let __text = go_float_string((math::ceil(Arc::new(GoCell::new(Some(-2.5))))) as f64, false); __text }, { let __text = go_float_string((math::round(Arc::new(GoCell::new(Some(-2.5))))) as f64, false); __text }, { let __text = go_float_string((math::round_to_even(Arc::new(GoCell::new(Some(2.5))))) as f64, false); __text }, { let __text = go_float_string((math::trunc(Arc::new(GoCell::new(Some(-2.7))))) as f64, false); __text });
    println!("{} {} {} {} {}", { let __text = go_float_string((math::sqrt(Arc::new(GoCell::new(Some(2.0))))) as f64, false); __text }, { let __text = go_float_string((math::cbrt(Arc::new(GoCell::new(Some(27.0))))) as f64, false); __text }, { let __text = go_float_string((math::log2(Arc::new(GoCell::new(Some(1024.0))))) as f64, false); __text }, { let __text = go_float_string((math::log10(Arc::new(GoCell::new(Some(0.001))))) as f64, false); __text }, { let __text = go_float_string((math::exp(Arc::new(GoCell::new(Some(1.0))))) as f64, false); __text });
    println!("{} {} {} {} {} {} {} {}", format!("{}", { let __tmp_x = 7; let __tmp_y = 2; __tmp_x / __tmp_y }), format!("{}", { let __tmp_x = -(7); let __tmp_y = 2; __tmp_x / __tmp_y }), format!("{}", { let __tmp_x = 7; let __tmp_y = 3; __tmp_x % __tmp_y }), format!("{}", { let __tmp_x = -(7); let __tmp_y = 3; __tmp_x % __tmp_y }), { let __text = go_float_string((3.5) as f64, false); __text }, format!("{}", (1024i64)), format!("{}", { let __tmp_x = 0x7f; let __tmp_y = 0x0f; __tmp_x ^ __tmp_y }), format!("{}", { let __tmp_x = 6; let __tmp_y = 3; __tmp_x & ! __tmp_y }));
    let mut i8: Arc<GoCell<Option<i8>>> = Arc::new(GoCell::new(Some(127)));
    { let mut guard = i8.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    let mut u8: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(0)));
    { let mut guard = u8.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    let mut u32: Arc<GoCell<Option<u32>>> = Arc::new(GoCell::new(Some(((1 as u32) << (31 as u32)) as u32)));
    let (mut big7, mut neg, mut m1) = (Arc::new(GoCell::new(Some(70000i64))), Arc::new(GoCell::new(Some(-(3.99)))), Arc::new(GoCell::new(Some(-(1) as i8))));
    println!("{} {} {} {} {} {} {}", format!("{}", { let __v = (*i8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __tmp_x = { let __v = (*u32.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x << __tmp_y }), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*u32.lock().unwrap().as_ref().unwrap()); __v }) as i32))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*big7.lock().unwrap().as_ref().unwrap()); __v }) as u16))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*neg.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*m1.lock().unwrap().as_ref().unwrap()); __v }) as u8))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {} {}", format!("{}", math_bits::ones_count(Arc::new(GoCell::new(Some(255 as u64))))), format!("{}", math_bits::leading_zeros64(Arc::new(GoCell::new(Some(1 as u64))))), format!("{}", math_bits::trailing_zeros(Arc::new(GoCell::new(Some(8 as u64))))), format!("{}", math_bits::reverse8(Arc::new(GoCell::new(Some(1 as u8))))), format!("{}", math_bits::rotate_left32(Arc::new(GoCell::new(Some(1 as u32))), Arc::new(GoCell::new(Some(-1))))));
    let (mut hi, mut lo) = math_bits::mul64(Arc::new(GoCell::new(Some(math::MAX_UINT64 as u64))), Arc::new(GoCell::new(Some(3 as u64))));
    println!("{} {}", format!("{}", hi), format!("{}", lo));
    let mut c = Arc::new(GoCell::new(Some(num::Complex::new(3 as f64, 4 as f64))));
    println!("{} {} {} {} {} {} {}", format!("{}", { let __complex = { let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), { let __text = go_float_string(({ let __part = (*c.lock().unwrap().as_ref().unwrap()).re; __part }) as f64, false); __text }, { let __text = go_float_string(({ let __part = (*c.lock().unwrap().as_ref().unwrap()).im; __part }) as f64, false); __text }, { let __text = go_float_string((math_cmplx::abs(Arc::new(GoCell::new(Some({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))) as f64, false); __text }, format!("{}", { let __complex = { let __bin_c = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_c * __bin_c }; let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), format!("{}", { let __complex = (*math_cmplx::sqrt(Arc::new(GoCell::new(Some(num::Complex::<f64>::new((-1.0) as f64, 0.0 as f64))))).lock().unwrap().as_ref().unwrap()); let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), format!("{}", { let __complex = (*math_cmplx::exp(Arc::new(GoCell::new(Some(num::Complex::<f64>::new(0.0 as f64, 3.141592653589793 as f64))))).lock().unwrap().as_ref().unwrap()); let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(math::PI) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(123456.789) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(1e21) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(1e-7) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __v = Arc::new(GoCell::new(Some(0.1 as f32))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(0.3) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%.3f %8.2e %g %G %v %v\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {} {}", format!("{}", (*strconv::format_float(Arc::new(GoCell::new(Some(0.3333333333333333))), Arc::new(GoCell::new(Some(('f' as u8) as u8))), Arc::new(GoCell::new(Some(10))), Arc::new(GoCell::new(Some(32)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*strconv::format_float(Arc::new(GoCell::new(Some(2.5e-08))), Arc::new(GoCell::new(Some(('g' as u8) as u8))), Arc::new(GoCell::new(Some(-1))), Arc::new(GoCell::new(Some(64)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*strconv::format_float(Arc::new(GoCell::new(Some(123.0))), Arc::new(GoCell::new(Some(('e' as u8) as u8))), Arc::new(GoCell::new(Some(3))), Arc::new(GoCell::new(Some(64)))).lock().unwrap().as_ref().unwrap())));
    let mut m = Arc::new(GoCell::new(Some(Matrix(Arc::new(GoCell::new(Some([[1.0, 2.0, 0.0], [0.0, 1.0, 3.0], [4.0, 0.0, 1.0]])))))));
    let mut id = Arc::new(GoCell::new(Some(Matrix(Arc::new(GoCell::new(Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])))))));
    println!("{} {}", format!("{}", { let __tmp_x = (*{ let __recv = m.clone(); let __recv_ptr: *const Matrix = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Matrix }; let __result = unsafe { &*__recv_ptr }.mul(Arc::new(GoCell::new(Some({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }.lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = ({ let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __tmp_x == __tmp_y }), format!("{}", (*{ let __method_args = (Arc::new(GoCell::new(Some({ let __arg_holder = m.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),); { let __recv = m.clone(); let __recv_ptr: *const Matrix = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Matrix }; let __result = unsafe { &*__recv_ptr }.mul(__method_args.0); __result } }.lock().unwrap().as_ref().unwrap())));
    let mut buf = Arc::new(GoCell::new(Some(vec![0u8; (12) as usize])));
    { let mut __recv_value = (*encoding_binary::LittleEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint32(buf.clone(), Arc::new(GoCell::new(Some(0xdeadbeef as u32)))); __result };
    { let mut __recv_value = (*encoding_binary::BigEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint64(
        Arc::new(GoCell::new(Some({
            let __seq_holder = buf.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = (4) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))),
        Arc::new(GoCell::new(Some(0x0102030405060708 as u64))),
    ); __result };
    println!("{} {} {}", format!("{}", (*encoding_hex::encode_to_string(buf.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let mut __recv_value = (*encoding_binary::BigEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.uint16(buf.clone()); __result }), format!("{}", hash_crc32::checksum_i_e_e_e(Arc::new(GoCell::new(Some(("hello".to_string()).as_bytes().to_go_slice()))))));
    let mut vb = encoding_binary::append_uvarint(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(300 as u64))));
    let mut vb = { let __slice_header = GoSliceHeader::go_slice_header(&vb); Arc::new(GoCell::new(__slice_header)) };
    let (mut v, mut n) = encoding_binary::uvarint(vb.clone());
    println!("{} {} {}", format!("{}", format_slice(&vb)), format!("{}", v), format!("{}", n));
    print!("{}", format!("{}", (*encoding_hex::dump(Arc::new(GoCell::new(Some(("go2rust translates".to_string()).as_bytes().to_go_slice())))).lock().unwrap().as_ref().unwrap())));
    let mut d = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((((90 as i64 * time::MINUTE) as i64 + (30 as i64 * time::SECOND) as i64) as i64 + (250 as i64 * time::MILLISECOND) as i64) as i64)))))));
    println!("{} {} {} {} {}", format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string((time::r#mod::Duration_::hours(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value })) as f64, false); __text }, format!("{}", (*time::r#mod::Duration_::truncate(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*time::r#mod::Duration_::round(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(((1500 as i64) * time::MICROSECOND) as i64))))));
    let mut t0 = time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::FEBRUARY as i64))))))), Arc::new(GoCell::new(Some(28))), Arc::new(GoCell::new(Some(23))), Arc::new(GoCell::new(Some(30))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr });
    let mut t1 = { let __recv = t0.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::HOUR) as i64)))))))); __result };
    println!("{} {} {} {} {}", go_format_plus(false, || format!("{}", { let __v = (*t1.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })), format!("{}", (*{ let __recv = t1.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.weekday(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = t1.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.year_day(); __result }), format!("{}", (*{ let __recv = t1.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.sub(Arc::new(GoCell::new(Some({ let __arg_holder = t0.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = t1.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.after(Arc::new(GoCell::new(Some({ let __arg_holder = t0.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }));
    println!("{} {} {}", format!("{}", (*{ let __recv = t0.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("2006-01-02T15:04:05Z07:00".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = t1.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("Mon Jan 2 15:04:05 2006".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = t0.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("02/01/06 3:04PM".to_string())))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut t2 = { let __recv = t0.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add_date(Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(1)))); __result };
    println!("{} {} {}", format!("{}", (*{ let __recv = t2.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("2006-01-02".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = t2.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.unix(); __result }), format!("{}", (*{
        let __recv = { let __recv = t0.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.truncate(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((24 as i64 * time::HOUR) as i64)))))))); __result };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).format(
            Arc::new(GoCell::new(Some("3:04PM".to_string()))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap())));
    let (mut pt, mut err) = time::parse(Arc::new(GoCell::new(Some("2006-01-02 15:04".to_string()))), Arc::new(GoCell::new(Some("2026-12-13 09:41".to_string()))));
    println!("{} {} {} {}", go_format_plus(false, || format!("{}", { let __v = (*pt.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __recv = pt.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.month(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*(*{ let __recv = pt.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.month(); __result }.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())));
    { let (__tmp_0, __tmp_1) = time::parse(Arc::new(GoCell::new(Some("2006-01-02T15:04:05Z07:00".to_string()))), Arc::new(GoCell::new(Some("not a time".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let (mut pd, __tmp_1) = time::parse_duration(Arc::new(GoCell::new(Some("1h15m30.5s".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    println!("{} {} {}", format!("{}", { let __v = (*pd.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), { let __text = go_float_string((time::r#mod::Duration_::seconds(&{ let __recv_value = (*pd.lock().unwrap().as_ref().unwrap()).clone(); __recv_value })) as f64, false); __text });
    let mut scores = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<i64>>>>>::from([("ann".to_string(), Arc::new(GoCell::new(Some(vec![90i64, 85i64])))), ("ben".to_string(), Arc::new(GoCell::new(Some(vec![70i64])))), ("cy".to_string(), Arc::new(GoCell::new(Some(vec![88i64, 92i64, 79i64]))))]))));
    type avg = AnonymousStruct1;
    let mut avgs: Arc<GoCell<Option<Vec<avg>>>> = Arc::new(GoCell::new(None));
    for (k, __range_copy_s) in { let __range_holder = scores.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut s = Arc::new(GoCell::new(__range_copy_s.lock().unwrap().clone()));
        let mut sum = Arc::new(GoCell::new(Some(0i64)));
        { let __range_holder = s.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = avgs.clone(); let __append_value = avg { name: Arc::new(GoCell::new(Some(k.clone()))), v: Arc::new(GoCell::new(Some({ let __tmp_x = (*Arc::new(GoCell::new(Some(({ let __v = (*sum.lock().unwrap().as_ref().unwrap()); __v }) as f64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __len = (*s.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as f64))).lock().unwrap().as_ref().unwrap()); __tmp_x / __tmp_y }))), ..Default::default() }; let mut __appended: Vec<avg> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *avgs.lock().unwrap() = __slice_header; };
    }
    let avgs_closure_clone = avgs.clone(); { let __sort_target = avgs_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let avgs_closure_clone_closure_clone = avgs_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __tmp_x = (*{ let __seq = { let __seq_holder = avgs_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.v.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq = { let __seq_holder = avgs_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.v.lock().unwrap().as_ref().unwrap());
            __tmp_x > __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    print!("{} {}\n", format!("{}", go_format_plus(false, || format_slice(&avgs))), format!("{:#}", go_format_plus(true, || format!("{:#}", { let __seq = { let __seq_holder = avgs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))));
    let mut arr = Arc::new(GoCell::new(Some([1i64, 2i64, 3i64, 0, 0])));
    let mut sl = Arc::new(GoCell::new(Some({ let __array_cell = arr.clone(); GoSlice::from_array_arc_cell(&__array_cell, (1) as usize, (3) as usize, (4) as usize) })));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = sl.clone(); let __append_value = 10; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *sl.lock().unwrap() = __slice_header; };
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = sl.clone(); let __append_value = 20; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *sl.lock().unwrap() = __slice_header; };
    { let __idx = (0) as usize; let __rhs = 99; (*sl.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {} {} {}", format!("{}", format_slice(&arr)), format!("{}", format_slice(&sl)), format!("{}", ({ let __len = (*sl.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*sl.lock().unwrap()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub v: Arc<GoCell<Option<f64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            v: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            name: __go_default_0_0,
            v: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.name.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.name.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_float_string(((*self.v.lock().unwrap().as_ref().unwrap())) as f64, false);
        if __go_plus {
            return write!(f, "{{name:{} v:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl GoValueClone for Task {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
