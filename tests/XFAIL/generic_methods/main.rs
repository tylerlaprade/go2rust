#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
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
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// The Go func value a func-typed expression holds, or None for a nil func.
/// A copy of a func value is a clone of the same closure.
trait GoFuncValue {
    type Func: ?Sized;
    fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>>;
}

macro_rules! impl_go_func_value {
    ($(($($arg:ident),*)),* $(,)?) => { $(
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { Some(self.clone()) }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.clone() }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<GoCell<Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>>>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.lock().unwrap().clone() }
        }
    )* };
}
impl_go_func_value!((), (A0), (A0, A1), (A0, A1, A2), (A0, A1, A2, A3), (A0, A1, A2, A3, A4), (A0, A1, A2, A3, A4, A5), (A0, A1, A2, A3, A4, A5, A6), (A0, A1, A2, A3, A4, A5, A6, A7), (A0, A1, A2, A3, A4, A5, A6, A7, A8), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11));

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
    let __float = __payload
        .downcast_ref::<f64>()
        .map(|__value| (format!("{:e}", __value), __value.to_string()))
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| (format!("{:e}", __value), __value.to_string())));
    if let Some((__scientific, __plain)) = __float {
        let Some((__digits, __exponent)) = __scientific.split_once('e') else {
            return __plain.replace("inf", "Inf").replacen("Inf", if __plain.starts_with('-') { "Inf" } else { "+Inf" }, 1);
        };
        let __exponent: i32 = __exponent.parse().unwrap();
        if (-4..6).contains(&__exponent) {
            return __plain;
        }
        return format!("{}e{}{:02}", __digits, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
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
    __value.to_string()
}

#[derive(Default)]
pub struct List<T: Any + Send + Sync + 'static> {
    pub items: Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>>,
}

impl<T: Any + Send + Sync + 'static> List<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for List<T> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for List<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct Scale(pub Arc<GoCell<Option<i64>>>);

impl Clone for Scale {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Scale(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Scale {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Scale {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Scale {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Scale {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Scale {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Scale {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Scale> for i64 {
    fn eq(&self, other: &Scale) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Scale> for i64 {
    fn partial_cmp(&self, other: &Scale) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Scale {
    type Output = Scale;
    fn add(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Scale {
    type Output = Scale;
    fn add(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Scale> for i64 {
    type Output = Scale;
    fn add(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Scale {
    type Output = Scale;
    fn sub(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Scale {
    type Output = Scale;
    fn sub(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Scale> for i64 {
    type Output = Scale;
    fn sub(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Scale {
    type Output = Scale;
    fn mul(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Scale {
    type Output = Scale;
    fn mul(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Scale> for i64 {
    type Output = Scale;
    fn mul(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Scale {
    type Output = Scale;
    fn div(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Scale {
    type Output = Scale;
    fn div(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Scale> for i64 {
    type Output = Scale;
    fn div(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Scale {
    type Output = Scale;
    fn neg(self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Scale {
    type Output = Scale;
    fn rem(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Scale {
    type Output = Scale;
    fn rem(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Scale> for i64 {
    type Output = Scale;
    fn rem(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Scale {
    type Output = Scale;
    fn bitand(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Scale {
    type Output = Scale;
    fn bitand(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Scale> for i64 {
    type Output = Scale;
    fn bitand(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Scale {
    type Output = Scale;
    fn bitor(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Scale {
    type Output = Scale;
    fn bitor(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Scale> for i64 {
    type Output = Scale;
    fn bitor(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Scale {
    type Output = Scale;
    fn bitxor(self, other: Self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Scale {
    type Output = Scale;
    fn bitxor(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Scale> for i64 {
    type Output = Scale;
    fn bitxor(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Scale {
    type Output = Scale;
    fn not(self) -> Scale {
        Scale(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Scale {
    type Output = Scale;
    fn shl(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Scale {
    type Output = Scale;
    fn shl(self, other: i32) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Scale {
    type Output = Scale;
    fn shl(self, other: i8) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Scale {
    type Output = Scale;
    fn shl(self, other: i16) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Scale {
    type Output = Scale;
    fn shl(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Scale {
    type Output = Scale;
    fn shl(self, other: u32) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Scale {
    type Output = Scale;
    fn shl(self, other: u8) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Scale {
    type Output = Scale;
    fn shl(self, other: u16) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Scale {
    type Output = Scale;
    fn shl(self, other: u64) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Scale {
    type Output = Scale;
    fn shl(self, other: usize) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Scale {
    type Output = Scale;
    fn shr(self, other: Scale) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Scale {
    type Output = Scale;
    fn shr(self, other: i32) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Scale {
    type Output = Scale;
    fn shr(self, other: i8) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Scale {
    type Output = Scale;
    fn shr(self, other: i16) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Scale {
    type Output = Scale;
    fn shr(self, other: i64) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Scale {
    type Output = Scale;
    fn shr(self, other: u32) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Scale {
    type Output = Scale;
    fn shr(self, other: u8) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Scale {
    type Output = Scale;
    fn shr(self, other: u16) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Scale {
    type Output = Scale;
    fn shr(self, other: u64) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Scale {
    type Output = Scale;
    fn shr(self, other: usize) -> Scale {
        Scale(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Scale {}

impl Ord for Scale {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub trait number: std::fmt::Display + Any {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool;
}

impl Clone for Box<dyn number + Send + Sync> {
    fn clone(&self) -> Self {
        number::__go_clone_box_number(self.as_ref())
    }
}

impl number for i8 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i16 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for isize {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u8 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u16 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for usize {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for f32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for f64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for String {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct Labeled {
    pub list: Arc<GoCell<Option<List<String>>>>,
    pub scale: Arc<GoCell<Option<Scale>>>,
}

impl Labeled {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.list.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.scale.clone();
        Self {
            list: __go_clone_0_0,
            scale: __go_clone_1_0,
        }
    }
}


impl Default for Labeled {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            list: __go_default_0_0,
            scale: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Labeled {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.list.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.scale.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl<T: Any + Send + Sync + 'static> List<T> {
    pub fn add(&mut self, items: Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>>) -> Arc<GoCell<Option<List<T>>>> {
        let mut items = Arc::new(GoCell::new((*items.lock().unwrap()).clone()));
        if let Some(mut l) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*l.lock().unwrap().as_ref().unwrap()).items.clone(); let __append_values: Vec<_> = { let __slice_holder = items.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<Arc<GoCell<Option<T>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *(*l.lock().unwrap().as_ref().unwrap()).items.lock().unwrap() = __slice_header; };
        return l.clone();
        } else {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.items.clone(); let __append_values: Vec<_> = { let __slice_holder = items.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<Arc<GoCell<Option<T>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *self.items.lock().unwrap() = __slice_header; };
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }
}

impl<T: Any + GoValueClone + Send + Sync + 'static> List<T> {
    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync>>>>) -> Arc<GoCell<Option<List<U>>>> {
        let mut out = Arc::new(GoCell::new(Some(List::<U> { ..Default::default() })));
        { let __range_holder = self.items.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for item in __range_values.iter() {
        { let __recv = out.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = (*{
                    let __f: Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
                    (__f)(
                        (*item).clone()
                    )
                }.lock().unwrap().as_ref().unwrap()).clone(); __arg_value },
            ]))),
        ); __result };
    } }
        return out.clone();
    }

    pub fn fold(&self, mut start: Arc<GoCell<Option<A>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<A>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<A>>> + Send + Sync>>>>) -> Arc<GoCell<Option<A>>> {
        { let __range_holder = self.items.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for item in __range_values.iter() {
        { let new_val = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<A>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<A>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                start.clone(),
                (*item).clone()
            )
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *start.lock().unwrap() = __moved_val; };
    } }
        start.clone()
    }
}

impl Scale {
    pub fn times(&self, n: N) -> Arc<GoCell<Option<N>>> {
        return {
            let __tmp_x = (*self.0.lock().unwrap().as_ref().unwrap());
            let __tmp_y = n;
            Arc::new(GoCell::new(Some(__tmp_x * __tmp_y)))
        };
    }

    pub fn set(&mut self, n: N) {
        { let new_val = Scale(Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as i64)))); let __new_value = new_val.0.lock().unwrap().take(); *self.0.lock().unwrap() = __new_value; };
    }

    pub fn pair(&self, a: Arc<GoCell<Option<A>>>, b: Arc<GoCell<Option<B>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{} {}:{} {}:{}", format!("{}", (*self.0.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __type_name = match a.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __text = match a.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __type_name = match b.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __text = match b.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })))))
    }
}

impl number for Scale {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Scale>() {
            self == __other
        } else {
            false
        }
    }
}

impl Labeled {
    pub fn add(&mut self, items: Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>>) -> Arc<GoCell<Option<List<T>>>> {
        // Forward to embedded type's method
        let embedded = self.list.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.add(items)
    }

    pub fn fold(&self, start: Arc<GoCell<Option<A>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<A>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<A>>> + Send + Sync>>>>) -> Arc<GoCell<Option<A>>> {
        // Forward to embedded type's method
        let embedded = self.list.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.fold(start, f)
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync>>>>) -> Arc<GoCell<Option<List<U>>>> {
        // Forward to embedded type's method
        let embedded = self.list.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.map(f)
    }

    pub fn pair(&self, a: Arc<GoCell<Option<A>>>, b: Arc<GoCell<Option<B>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.scale.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.pair(a, b)
    }

    pub fn set(&mut self, n: Arc<GoCell<Option<N>>>) {
        // Forward to embedded type's method
        let embedded = self.scale.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.set(n)
    }

    pub fn times(&self, n: Arc<GoCell<Option<N>>>) -> Arc<GoCell<Option<N>>> {
        // Forward to embedded type's method
        let embedded = self.scale.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.times(n)
    }
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand_v2::__go_init_all();
    ::strconv::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut numbers = {
        let __recv = (Arc::new(GoCell::new(Some(List::<i64> { ..Default::default() }))));
        let __recv_ptr: *mut List<i64> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut List<i64> };
        let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                1,
                2,
                3,
            ]))),
        );
        __result
    };
    let mut texts = { let __recv = numbers.clone(); let __recv_ptr: *const List<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const List<i64> }; let __result = unsafe { &*__recv_ptr }.map(
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> { strconv::itoa(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))),
    ); __result };
    println!("{} {}", format!("{}", { let __slice_field = (*texts.lock().unwrap().as_ref().unwrap()).items.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*texts.lock().unwrap().as_ref().unwrap()).items.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*texts.lock().unwrap().as_ref().unwrap()).items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })));
    println!("{}", format!("{}", format_slice_values(&(*(*(*{ let __field = (*numbers.lock().unwrap().as_ref().unwrap()).map.clone(); __field }.lock().unwrap().as_ref().unwrap())::<f64>(Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<f64>>> {
        return Arc::new(GoCell::new(Some({ let __tmp_x = (*Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as f64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = 2.0; __tmp_x / __tmp_y })));
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<f64>>> + Send + Sync>)))).lock().unwrap().as_ref().unwrap()).items.lock().unwrap().as_ref().unwrap()).clone())));
    println!("{}", format!("{}", (*{ let __recv = numbers.clone(); let __recv_ptr: *const List<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const List<i64> }; let __result = unsafe { &*__recv_ptr }.fold(
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))),
    ); __result }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*{ let __recv = numbers.clone(); let __recv_ptr: *const List<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const List<i64> }; let __result = unsafe { &*__recv_ptr }.fold(
        Arc::new(GoCell::new(Some(0))),
        Arc::new(GoCell::new(Some(Arc::new(move |sum: Arc<GoCell<Option<i64>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<i64>>> {
        return {
            let __tmp_x = { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v };
            let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
            Arc::new(GoCell::new(Some(__tmp_x + __tmp_y)))
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<i64>>> + Send + Sync>))),
    ); __result }.lock().unwrap().as_ref().unwrap())));
    let mut scale = Arc::new(GoCell::new(Some(Scale(Arc::new(GoCell::new(Some(3 as i64)))))));
    println!("{} {}", { let __text = go_float_string(((*Scale::times(&{ let __recv_value = (*scale.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(1.5)))).lock().unwrap().as_ref().unwrap())) as f64, false); __text }, format!("{}", (*Scale::times(&{ let __recv_value = (*scale.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(7)))).lock().unwrap().as_ref().unwrap())));
    { let __recv = scale.clone(); let __recv_ptr: *mut Scale = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Scale }; let __result = unsafe { &mut *__recv_ptr }.set(Arc::new(GoCell::new(Some(4.9)))); __result };
    println!("{}", format!("{}", (*Scale::pair(&{ let __recv_value = (*scale.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some(vec![1i64])))).lock().unwrap().as_ref().unwrap())));
    let mut double = { let __seq = { let __seq_holder = (*scale.lock().unwrap().as_ref().unwrap()).times.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*int.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.clone();
    let mut double = Arc::new(GoCell::new(GoFuncValue::go_func_value(&double)));
    { let new_val = Scale(Arc::new(GoCell::new(Some(10 as i64)))); *scale.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = double.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(2)))
        )
    }), { let __text = go_float_string(((*Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Scale>>>, __arg1: N| -> Arc<GoCell<Option<N>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).times(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Scale>>>, N) -> Arc<GoCell<Option<N>>> + Send + Sync>)))::<f64>(({ let __v = (*scale.lock().unwrap().as_ref().unwrap()).clone(); __v }), Arc::new(GoCell::new(Some(0.25)))).lock().unwrap().as_ref().unwrap())) as f64, false); __text });
    Arc::new(GoCell::new(Some(Arc::new(move |
        __arg0: Arc<GoCell<Option<Scale>>>,
        __arg1: N
    | {
        {
            let __recv = __arg0.clone();
            let __recv_ptr: *mut Scale = {
                let mut __recv_guard = __recv.lock().unwrap();
                __recv_guard.as_mut().unwrap() as *mut Scale
            };
            let __result = unsafe { &mut *__recv_ptr }.set(__arg1);
            __result
        }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Scale>>>, N) -> () + Send + Sync>)))::<i64>(scale.clone(), Arc::new(GoCell::new(Some(6))));
    let mut labeled = Arc::new(GoCell::new(Some(Labeled { scale: scale.clone().clone(), ..Default::default() })));
    { let __recv = labeled.clone(); let __recv_ptr: *mut Labeled = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Labeled }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some(vec!["x".to_string(), "yy".to_string()])))); __result };
    println!("{} {}", format!("{}", format_slice_values(&(*(*{ let __recv = labeled.clone(); let __recv_ptr: *const Labeled = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Labeled }; let __result = unsafe { &*__recv_ptr }.map(
        Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<i64>>> {
        Arc::new(GoCell::new(Some(({ let __len = (*s.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64)))
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<i64>>> + Send + Sync>))),
    ); __result }.lock().unwrap().as_ref().unwrap()).items.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", (*{ let __recv = labeled.clone(); let __recv_ptr: *const Labeled = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Labeled }; let __result = unsafe { &*__recv_ptr }.times(Arc::new(GoCell::new(Some(2)))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut r = math_rand_v2::new(Arc::new(GoCell::new(Some(Box::new(math_rand_v2::pcg::PCGPtr(math_rand_v2::new_p_c_g(Arc::new(GoCell::new(Some(1 as u64))), Arc::new(GoCell::new(Some(2 as u64)))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>))));
    println!("{} {} {}", format!("{}", /* ERROR: Type information not available for print argument */ (*{ let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.n(Arc::new(GoCell::new(Some(10)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", /* ERROR: Type information not available for print argument */ (*{ let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.n(Arc::new(GoCell::new(Some(1000 as i64)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", /* ERROR: Type information not available for print argument */ (*{ let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.n(Arc::new(GoCell::new(Some(200 as u8)))); __result }.lock().unwrap().as_ref().unwrap())));
}

impl<T: Any + Send + Sync + 'static> GoValueClone for List<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Labeled {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
