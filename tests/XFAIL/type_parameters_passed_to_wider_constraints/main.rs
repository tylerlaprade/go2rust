#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
use std::any::Any;
use std::cmp::Ord;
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
fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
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

pub(crate) const __SLICES_UNKNOWN_HINT: i64 = 0;
pub(crate) const __SLICES_INCREASING_HINT: i64 = 1;
pub(crate) const __SLICES_DECREASING_HINT: i64 = 2;


#[derive(Debug)]
pub struct name_(pub Arc<GoCell<Option<String>>>);

impl Clone for name_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        name_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for name_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for name_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for name_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for name_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for name_ {}

impl Ord for name_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for name_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for name_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for name_ {
    type Output = name_;
    fn add(self, other: Self) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for name_ {
    type Output = name_;
    fn add(self, other: String) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for name_ {
    type Output = name_;
    fn add(self, other: &str) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug)]
pub struct count_(pub Arc<GoCell<Option<i64>>>);

impl Clone for count_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        count_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for count_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for count_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for count_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for count_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for count_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for count_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<count_> for i64 {
    fn eq(&self, other: &count_) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<count_> for i64 {
    fn partial_cmp(&self, other: &count_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for count_ {
    type Output = count_;
    fn add(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for count_ {
    type Output = count_;
    fn add(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<count_> for i64 {
    type Output = count_;
    fn add(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for count_ {
    type Output = count_;
    fn sub(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for count_ {
    type Output = count_;
    fn sub(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<count_> for i64 {
    type Output = count_;
    fn sub(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for count_ {
    type Output = count_;
    fn mul(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for count_ {
    type Output = count_;
    fn mul(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<count_> for i64 {
    type Output = count_;
    fn mul(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for count_ {
    type Output = count_;
    fn div(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for count_ {
    type Output = count_;
    fn div(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<count_> for i64 {
    type Output = count_;
    fn div(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for count_ {
    type Output = count_;
    fn neg(self) -> count_ {
        count_(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for count_ {
    type Output = count_;
    fn rem(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for count_ {
    type Output = count_;
    fn rem(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<count_> for i64 {
    type Output = count_;
    fn rem(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for count_ {
    type Output = count_;
    fn bitand(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for count_ {
    type Output = count_;
    fn bitand(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<count_> for i64 {
    type Output = count_;
    fn bitand(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for count_ {
    type Output = count_;
    fn bitor(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for count_ {
    type Output = count_;
    fn bitor(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<count_> for i64 {
    type Output = count_;
    fn bitor(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for count_ {
    type Output = count_;
    fn bitxor(self, other: Self) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for count_ {
    type Output = count_;
    fn bitxor(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<count_> for i64 {
    type Output = count_;
    fn bitxor(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for count_ {
    type Output = count_;
    fn not(self) -> count_ {
        count_(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for count_ {
    type Output = count_;
    fn shl(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for count_ {
    type Output = count_;
    fn shl(self, other: i32) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for count_ {
    type Output = count_;
    fn shl(self, other: i8) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for count_ {
    type Output = count_;
    fn shl(self, other: i16) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for count_ {
    type Output = count_;
    fn shl(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for count_ {
    type Output = count_;
    fn shl(self, other: u32) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for count_ {
    type Output = count_;
    fn shl(self, other: u8) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for count_ {
    type Output = count_;
    fn shl(self, other: u16) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for count_ {
    type Output = count_;
    fn shl(self, other: u64) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for count_ {
    type Output = count_;
    fn shl(self, other: usize) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for count_ {
    type Output = count_;
    fn shr(self, other: count_) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for count_ {
    type Output = count_;
    fn shr(self, other: i32) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for count_ {
    type Output = count_;
    fn shr(self, other: i8) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for count_ {
    type Output = count_;
    fn shr(self, other: i16) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for count_ {
    type Output = count_;
    fn shr(self, other: i64) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for count_ {
    type Output = count_;
    fn shr(self, other: u32) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for count_ {
    type Output = count_;
    fn shr(self, other: u8) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for count_ {
    type Output = count_;
    fn shr(self, other: u16) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for count_ {
    type Output = count_;
    fn shr(self, other: u64) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for count_ {
    type Output = count_;
    fn shr(self, other: usize) -> count_ {
        count_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for count_ {}

impl Ord for count_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct ratio(pub Arc<GoCell<Option<f64>>>);

impl Clone for ratio {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        ratio(Arc::new(GoCell::new(__value)))
    }
}

impl Default for ratio {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for ratio {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for ratio {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for ratio {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for ratio {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for ratio {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<ratio> for f64 {
    fn eq(&self, other: &ratio) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<ratio> for f64 {
    fn partial_cmp(&self, other: &ratio) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for ratio {
    type Output = ratio;
    fn add(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for ratio {
    type Output = ratio;
    fn add(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<ratio> for f64 {
    type Output = ratio;
    fn add(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for ratio {
    type Output = ratio;
    fn sub(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for ratio {
    type Output = ratio;
    fn sub(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<ratio> for f64 {
    type Output = ratio;
    fn sub(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for ratio {
    type Output = ratio;
    fn mul(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for ratio {
    type Output = ratio;
    fn mul(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<ratio> for f64 {
    type Output = ratio;
    fn mul(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for ratio {
    type Output = ratio;
    fn div(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for ratio {
    type Output = ratio;
    fn div(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<ratio> for f64 {
    type Output = ratio;
    fn div(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for ratio {
    type Output = ratio;
    fn neg(self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


pub trait text: std::fmt::Display + Any {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool;
}

impl Clone for Box<dyn text + Send + Sync> {
    fn clone(&self) -> Self {
        text::__go_clone_box_text(self.as_ref())
    }
}

impl text for i8 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for i16 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for i32 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for i64 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for isize {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for u8 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for u16 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for u32 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for u64 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for usize {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for f32 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for f64 {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl text for String {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub trait real: std::fmt::Display + Any {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool;
}

impl Clone for Box<dyn real + Send + Sync> {
    fn clone(&self) -> Self {
        real::__go_clone_box_real(self.as_ref())
    }
}

impl real for i8 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for i16 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for i32 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for i64 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for isize {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for u8 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for u16 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for u32 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for u64 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for usize {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for f32 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for f64 {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl real for String {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub trait whole: std::fmt::Display + Any {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool;
}

impl Clone for Box<dyn whole + Send + Sync> {
    fn clone(&self) -> Self {
        whole::__go_clone_box_whole(self.as_ref())
    }
}

impl whole for i8 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for i16 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for i32 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for i64 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for isize {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for u8 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for u16 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for u32 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for u64 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for usize {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for f32 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for f64 {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for String {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub trait bytes: std::fmt::Display + Any {
    fn __go_clone_box_bytes(&self) -> Box<dyn bytes + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_bytes(&self, other: &(dyn bytes + Send + Sync)) -> bool;
}

impl Clone for Box<dyn bytes + Send + Sync> {
    fn clone(&self) -> Self {
        bytes::__go_clone_box_bytes(self.as_ref())
    }
}

pub trait mixed: std::fmt::Display + Any {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool;
}

impl Clone for Box<dyn mixed + Send + Sync> {
    fn clone(&self) -> Self {
        mixed::__go_clone_box_mixed(self.as_ref())
    }
}

impl mixed for i8 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for i16 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for i32 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for i64 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for isize {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for u8 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for u16 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for u32 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for u64 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for usize {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for f32 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for f64 {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for String {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub trait nested: std::fmt::Display + Any {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool;
}

impl Clone for Box<dyn nested + Send + Sync> {
    fn clone(&self) -> Self {
        nested::__go_clone_box_nested(self.as_ref())
    }
}

impl nested for i8 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for i16 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for i32 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for i64 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for isize {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for u8 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for u16 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for u32 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for u64 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for usize {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for f32 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for f64 {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for String {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub trait narrowed: std::fmt::Display + Any {
    fn __go_clone_box_narrowed(&self) -> Box<dyn narrowed + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_narrowed(&self, other: &(dyn narrowed + Send + Sync)) -> bool;
}

impl Clone for Box<dyn narrowed + Send + Sync> {
    fn clone(&self) -> Self {
        narrowed::__go_clone_box_narrowed(self.as_ref())
    }
}

pub trait narrowedToReals: std::fmt::Display + Any {
    fn __go_clone_box_narrowed_to_reals(&self) -> Box<dyn narrowedToReals + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_narrowed_to_reals(&self, other: &(dyn narrowedToReals + Send + Sync)) -> bool;
}

impl Clone for Box<dyn narrowedToReals + Send + Sync> {
    fn clone(&self) -> Self {
        narrowedToReals::__go_clone_box_narrowed_to_reals(self.as_ref())
    }
}

pub trait embeddedBytes: std::fmt::Display + Any {
    fn __go_clone_box_embedded_bytes(&self) -> Box<dyn embeddedBytes + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_embedded_bytes(&self, other: &(dyn embeddedBytes + Send + Sync)) -> bool;
}

impl Clone for Box<dyn embeddedBytes + Send + Sync> {
    fn clone(&self) -> Self {
        embeddedBytes::__go_clone_box_embedded_bytes(self.as_ref())
    }
}

pub trait titled: std::fmt::Display + Any {
    fn __go_clone_box_titled(&self) -> Box<dyn titled + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_titled(&self, other: &(dyn titled + Send + Sync)) -> bool;
    fn title(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn titled + Send + Sync> {
    fn clone(&self) -> Self {
        titled::__go_clone_box_titled(self.as_ref())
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

pub trait anyNumber: std::fmt::Display + Any {
    fn __go_clone_box_any_number(&self) -> Box<dyn anyNumber + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_any_number(&self, other: &(dyn anyNumber + Send + Sync)) -> bool;
}

impl Clone for Box<dyn anyNumber + Send + Sync> {
    fn clone(&self) -> Self {
        anyNumber::__go_clone_box_any_number(self.as_ref())
    }
}

pub trait open: std::fmt::Display + Any {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool;
}

impl Clone for Box<dyn open + Send + Sync> {
    fn clone(&self) -> Self {
        open::__go_clone_box_open(self.as_ref())
    }
}

pub trait list__int: std::fmt::Display + Any {
    fn __go_clone_box_list__int(&self) -> Box<dyn list__int + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_list__int(&self, other: &(dyn list__int + Send + Sync)) -> bool;
}

impl Clone for Box<dyn list__int + Send + Sync> {
    fn clone(&self) -> Self {
        list__int::__go_clone_box_list__int(self.as_ref())
    }
}

#[derive(Debug, Clone, Default)]
pub struct heap__name {
    pub items: Arc<GoCell<Option<Vec<name_>>>>,
}

impl heap__name {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for heap__name {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct index__name__ratio {
    pub m: Arc<GoCell<Option<BTreeMap<name_, Arc<GoCell<Option<ratio>>>>>>>,
}

impl index__name__ratio {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.m.clone();
        Self {
            m: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for index__name__ratio {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.m));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct __slices_xorshift(pub Arc<GoCell<Option<u64>>>);

impl Clone for __slices_xorshift {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        __slices_xorshift(Arc::new(GoCell::new(__value)))
    }
}

impl Default for __slices_xorshift {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for __slices_xorshift {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for __slices_xorshift {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for __slices_xorshift {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for __slices_xorshift {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for __slices_xorshift {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<__slices_xorshift> for u64 {
    fn eq(&self, other: &__slices_xorshift) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<__slices_xorshift> for u64 {
    fn partial_cmp(&self, other: &__slices_xorshift) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for __slices_xorshift {
    type Output = __slices_xorshift;
    fn add(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn add(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn add(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for __slices_xorshift {
    type Output = __slices_xorshift;
    fn sub(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn sub(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn sub(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for __slices_xorshift {
    type Output = __slices_xorshift;
    fn mul(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn mul(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn mul(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for __slices_xorshift {
    type Output = __slices_xorshift;
    fn div(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn div(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn div(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for __slices_xorshift {
    type Output = __slices_xorshift;
    fn rem(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn rem(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn rem(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitand(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitand(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn bitand(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitor(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitor(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn bitor(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitxor(self, other: Self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn bitxor(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<__slices_xorshift> for u64 {
    type Output = __slices_xorshift;
    fn bitxor(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for __slices_xorshift {
    type Output = __slices_xorshift;
    fn not(self) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: i32) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: i8) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: i16) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: i64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: u32) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: u8) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: u16) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shl(self, other: usize) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: __slices_xorshift) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: i32) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: i8) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: i16) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: i64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: u32) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: u8) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: u16) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: u64) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for __slices_xorshift {
    type Output = __slices_xorshift;
    fn shr(self, other: usize) -> __slices_xorshift {
        __slices_xorshift(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for __slices_xorshift {}

impl Ord for __slices_xorshift {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct __slices_sortedHint(pub Arc<GoCell<Option<i64>>>);

impl Clone for __slices_sortedHint {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        __slices_sortedHint(Arc::new(GoCell::new(__value)))
    }
}

impl Default for __slices_sortedHint {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for __slices_sortedHint {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for __slices_sortedHint {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for __slices_sortedHint {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for __slices_sortedHint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for __slices_sortedHint {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<__slices_sortedHint> for i64 {
    fn eq(&self, other: &__slices_sortedHint) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<__slices_sortedHint> for i64 {
    fn partial_cmp(&self, other: &__slices_sortedHint) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn add(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn add(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn add(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn sub(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn sub(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn sub(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn mul(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn mul(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn mul(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn div(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn div(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn div(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn neg(self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn rem(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn rem(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn rem(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitand(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitand(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn bitand(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitor(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitor(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn bitor(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitxor(self, other: Self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn bitxor(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<__slices_sortedHint> for i64 {
    type Output = __slices_sortedHint;
    fn bitxor(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn not(self) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: i32) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: i8) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: i16) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: u32) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: u8) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: u16) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: u64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shl(self, other: usize) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: __slices_sortedHint) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: i32) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: i8) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: i16) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: i64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: u32) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: u8) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: u16) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: u64) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for __slices_sortedHint {
    type Output = __slices_sortedHint;
    fn shr(self, other: usize) -> __slices_sortedHint {
        __slices_sortedHint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for __slices_sortedHint {}

impl Ord for __slices_sortedHint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


impl name_ {
    pub fn title(&self) -> Arc<GoCell<Option<String>>> {
        strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_value = (*self.0.lock().unwrap().as_ref().unwrap()).clone(); __arg_value }))))
    }
}

impl bytes for name_ {
    fn __go_clone_box_bytes(&self) -> Box<dyn bytes + Send + Sync> {
        Box::new(self.clone()) as Box<dyn bytes + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_bytes(&self, other: &(dyn bytes + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl embeddedBytes for name_ {
    fn __go_clone_box_embedded_bytes(&self) -> Box<dyn embeddedBytes + Send + Sync> {
        Box::new(self.clone()) as Box<dyn embeddedBytes + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_embedded_bytes(&self, other: &(dyn embeddedBytes + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for name_ {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl narrowed for name_ {
    fn __go_clone_box_narrowed(&self) -> Box<dyn narrowed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn narrowed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_narrowed(&self, other: &(dyn narrowed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl open for name_ {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct name_Ptr(pub Arc<GoCell<Option<name_>>>);

impl std::fmt::Display for name_Ptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for name_Ptr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl text for name_ {
    fn __go_clone_box_text(&self) -> Box<dyn text + Send + Sync> {
        Box::new(self.clone()) as Box<dyn text + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_text(&self, other: &(dyn text + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl titled for name_ {
    fn title(&self) -> Arc<GoCell<Option<String>>> {
        name_::title(self)
    }
    fn __go_clone_box_titled(&self) -> Box<dyn titled + Send + Sync> {
        Box::new(self.clone()) as Box<dyn titled + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_titled(&self, other: &(dyn titled + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl cmp::r#mod::Ordered for name_ {
    fn __go_clone_box_ordered(&self) -> Box<dyn cmp::r#mod::Ordered + Send + Sync> {
        Box::new(self.clone()) as Box<dyn cmp::r#mod::Ordered + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_ordered(&self, other: &(dyn cmp::r#mod::Ordered + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<name_>() {
            self == __other
        } else {
            false
        }
    }
}

impl heap__name {
    pub fn push(&mut self, k: Arc<GoCell<Option<name_>>>) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.items.clone(); let __append_value = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<name_> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.items.lock().unwrap() = __slice_header; };
        __slices__sort__slice_name__name({ let __field = self.items.clone(); __field });
    }

    pub fn top(&self) -> Arc<GoCell<Option<name_>>> {
        __slices__max__slice_name__name({ let __field = self.items.clone(); __field })
    }
}

impl open for heap__name {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<heap__name>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct heap__namePtr(pub Arc<GoCell<Option<heap__name>>>);

impl std::fmt::Display for heap__namePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for heap__namePtr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<heap__namePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl index__name__ratio {
    pub fn keys(&self) -> Arc<GoCell<Option<Vec<name_>>>> {
        __slices__sorted__name(__maps__keys__map_name_ratio__name__ratio({ let __field = self.m.clone(); __field }))
    }

    pub fn best(&self) -> Arc<GoCell<Option<ratio>>> {
        __slices__max__slice_ratio__ratio(__slices__collect__ratio(__maps__values__map_name_ratio__name__ratio({ let __field = self.m.clone(); __field })))
    }
}

impl open for index__name__ratio {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<index__name__ratio>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct index__name__ratioPtr(pub Arc<GoCell<Option<index__name__ratio>>>);

impl std::fmt::Display for index__name__ratioPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for index__name__ratioPtr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<index__name__ratioPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl __slices_xorshift {
    pub fn next(&mut self) -> u64 {
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 13i32; __tmp_x << __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 7i32; __tmp_x >> __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 17i32; __tmp_x << __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as u64))).lock().unwrap().as_ref().unwrap())
    }
}

impl open for __slices_xorshift {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_xorshift>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct __slices_xorshiftPtr(pub Arc<GoCell<Option<__slices_xorshift>>>);

impl std::fmt::Display for __slices_xorshiftPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for __slices_xorshiftPtr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_xorshiftPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl cmp::r#mod::Ordered for __slices_xorshift {
    fn __go_clone_box_ordered(&self) -> Box<dyn cmp::r#mod::Ordered + Send + Sync> {
        Box::new(self.clone()) as Box<dyn cmp::r#mod::Ordered + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_ordered(&self, other: &(dyn cmp::r#mod::Ordered + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_xorshift>() {
            self == __other
        } else {
            false
        }
    }
}

impl __slices_sortedHint {
}

impl anyNumber for __slices_sortedHint {
    fn __go_clone_box_any_number(&self) -> Box<dyn anyNumber + Send + Sync> {
        Box::new(self.clone()) as Box<dyn anyNumber + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_any_number(&self, other: &(dyn anyNumber + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for __slices_sortedHint {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl narrowedToReals for __slices_sortedHint {
    fn __go_clone_box_narrowed_to_reals(&self) -> Box<dyn narrowedToReals + Send + Sync> {
        Box::new(self.clone()) as Box<dyn narrowedToReals + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_narrowed_to_reals(&self, other: &(dyn narrowedToReals + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for __slices_sortedHint {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for __slices_sortedHint {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl open for __slices_sortedHint {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct __slices_sortedHintPtr(pub Arc<GoCell<Option<__slices_sortedHint>>>);

impl std::fmt::Display for __slices_sortedHintPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for __slices_sortedHintPtr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHintPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl real for __slices_sortedHint {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for __slices_sortedHint {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl cmp::r#mod::Ordered for __slices_sortedHint {
    fn __go_clone_box_ordered(&self) -> Box<dyn cmp::r#mod::Ordered + Send + Sync> {
        Box::new(self.clone()) as Box<dyn cmp::r#mod::Ordered + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_ordered(&self, other: &(dyn cmp::r#mod::Ordered + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<__slices_sortedHint>() {
            self == __other
        } else {
            false
        }
    }
}

impl count_ {
}

impl anyNumber for count_ {
    fn __go_clone_box_any_number(&self) -> Box<dyn anyNumber + Send + Sync> {
        Box::new(self.clone()) as Box<dyn anyNumber + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_any_number(&self, other: &(dyn anyNumber + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl mixed for count_ {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync> {
        Box::new(self.clone()) as Box<dyn mixed + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl narrowedToReals for count_ {
    fn __go_clone_box_narrowed_to_reals(&self) -> Box<dyn narrowedToReals + Send + Sync> {
        Box::new(self.clone()) as Box<dyn narrowedToReals + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_narrowed_to_reals(&self, other: &(dyn narrowedToReals + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for count_ {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for count_ {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl open for count_ {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct count_Ptr(pub Arc<GoCell<Option<count_>>>);

impl std::fmt::Display for count_Ptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for count_Ptr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl real for count_ {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl whole for count_ {
    fn __go_clone_box_whole(&self) -> Box<dyn whole + Send + Sync> {
        Box::new(self.clone()) as Box<dyn whole + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_whole(&self, other: &(dyn whole + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl cmp::r#mod::Ordered for count_ {
    fn __go_clone_box_ordered(&self) -> Box<dyn cmp::r#mod::Ordered + Send + Sync> {
        Box::new(self.clone()) as Box<dyn cmp::r#mod::Ordered + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_ordered(&self, other: &(dyn cmp::r#mod::Ordered + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<count_>() {
            self == __other
        } else {
            false
        }
    }
}

impl ratio {
}

impl anyNumber for ratio {
    fn __go_clone_box_any_number(&self) -> Box<dyn anyNumber + Send + Sync> {
        Box::new(self.clone()) as Box<dyn anyNumber + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_any_number(&self, other: &(dyn anyNumber + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

impl nested for ratio {
    fn __go_clone_box_nested(&self) -> Box<dyn nested + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nested + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_nested(&self, other: &(dyn nested + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for ratio {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

impl open for ratio {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct ratioPtr(pub Arc<GoCell<Option<ratio>>>);

impl std::fmt::Display for ratioPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl open for ratioPtr {
    fn __go_clone_box_open(&self) -> Box<dyn open + Send + Sync> {
        Box::new(self.clone()) as Box<dyn open + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_open(&self, other: &(dyn open + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratioPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl real for ratio {
    fn __go_clone_box_real(&self) -> Box<dyn real + Send + Sync> {
        Box::new(self.clone()) as Box<dyn real + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_real(&self, other: &(dyn real + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

impl cmp::r#mod::Ordered for ratio {
    fn __go_clone_box_ordered(&self) -> Box<dyn cmp::r#mod::Ordered + Send + Sync> {
        Box::new(self.clone()) as Box<dyn cmp::r#mod::Ordered + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_ordered(&self, other: &(dyn cmp::r#mod::Ordered + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ratio>() {
            self == __other
        } else {
            false
        }
    }
}

pub fn largest__string(k: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_string__string(k.clone());
}

pub fn largest__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_name__name(k.clone());
}

pub fn largest_text__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_name__name(k.clone());
}

pub fn largest_real__int(k: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_int__int(k.clone());
}

pub fn largest_real__ratio(k: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_ratio__ratio(k.clone());
}

pub fn largest_nested__count(k: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_count__count(k.clone());
}

pub fn largest_int__count(k: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_count__count(k.clone());
}

pub fn largest_float__ratio(k: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some({ let __l = { let __named_float = *(*__slices__min__slice_ratio__ratio(k.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap(); __named_float }; let __r = { let __named_float = *{ let __seq = { let __seq_holder = k.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.0.lock().unwrap().as_ref().unwrap(); __named_float }; if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } })))))));
}

pub fn largest_exact__float64(k: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_float64__float64(k.clone());
}

pub fn largest_mixed__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_name__name(k.clone());
}

pub fn largest_mixed__count(k: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_count__count(k.clone());
}

pub fn largest_titled__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<String>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return {
        let __recv = __slices__max__slice_name__name(k.clone());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).title();
        __result
    };
}

pub fn largest_narrowed__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return __slices__max__slice_name__name(k.clone());
}

pub fn largest_narrow_real__int(k: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return {
        let __tmp_x = __slices__max__slice_int__int(k.clone());
        let __tmp_y = { let __seq = { let __seq_holder = k.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
        __tmp_x + __tmp_y
    };
}

pub fn largest_narrow_real__float32(k: Arc<GoCell<Option<Vec<f32>>>>) -> f32 {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return {
        let __tmp_x = __slices__max__slice_float32__float32(k.clone());
        let __tmp_y = { let __seq = { let __seq_holder = k.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
        __tmp_x + __tmp_y
    };
}

pub fn sorted__map_name_int__name__int(m: Arc<GoCell<Option<BTreeMap<name_, Arc<GoCell<Option<i64>>>>>>>) -> Arc<GoCell<Option<Vec<name_>>>> {
    __slices__sorted__name(__maps__keys__map_name_int__name__int(m.clone()))
}

pub fn sorted__map_string_bool__string__bool(m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<bool>>>>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    __slices__sorted__string(__maps__keys__map_string_bool__string__bool(m.clone()))
}

pub fn outer__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return middle__name(k.clone());
}

pub fn middle__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return largest_any__name(k.clone());
}

pub fn largest_any__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = k.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    for x in {
        let __seq_holder = k.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3(__low, __high, __max)
    }.iter().cloned() {
        if __cmp__less__name(Arc::new(GoCell::new(Some({ let __arg_holder = m.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(x.clone())))) {
        { let new_val = x.clone(); *m.lock().unwrap() = Some(new_val); };
    }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn twice__name(k: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut k = Arc::new(GoCell::new((*k.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some(format!("{}{}{}", { let __v = (*(*largest__name(k.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*(*largest_text__name(k.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*(*outer__name(k.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone(); __v }))))))));
}

pub fn sum__int(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return (*s.lock().unwrap().as_ref().unwrap());
}

pub fn sum__count(xs: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<count_>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().cloned() {
        { let __rhs = (*(x).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + __rhs); };
    } }
    s.clone()
}

pub fn sum__uint8(xs: Arc<GoCell<Option<Vec<u8>>>>) -> u8 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return (*s.lock().unwrap().as_ref().unwrap());
}

pub fn sum__float64(xs: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(0.0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return (*s.lock().unwrap().as_ref().unwrap());
}

pub fn sum__ratio(xs: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<ratio>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().cloned() {
        { let __rhs = x.clone(); let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + __rhs); };
    } }
    s.clone()
}

pub fn sum__int64(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return (*s.lock().unwrap().as_ref().unwrap());
}

pub fn total__int(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = { let __tmp_x = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x * __tmp_y }; let __tmp_y = x; __tmp_x + __tmp_y }; let __tmp_y = 0; __tmp_x - __tmp_y }; *s.lock().unwrap() = Some(new_val); };
    } }
    return -(({ let __v = (*s.lock().unwrap().as_ref().unwrap()); __v }));
}

pub fn total__count(xs: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<count_>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().cloned() {
        { let new_val = count_(Arc::new(GoCell::new(Some(((({ let __named_value = (*{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } * 1) + { let __named_value = (*x.0.lock().unwrap().as_ref().unwrap()); __named_value }) - 0))))); *s.lock().unwrap() = Some(new_val); };
    } }
    return Arc::new(GoCell::new(Some(count_(Arc::new(GoCell::new(Some(-({ let __named_value = (*{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value }))))))));
}

pub fn total__uint8(xs: Arc<GoCell<Option<Vec<u8>>>>) -> u8 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = { let __tmp_x = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as u8; __tmp_x * __tmp_y }; let __tmp_y = x; __tmp_x + __tmp_y }; let __tmp_y = 0 as u8; __tmp_x - __tmp_y }; *s.lock().unwrap() = Some(new_val); };
    } }
    return (({ let __v = (*s.lock().unwrap().as_ref().unwrap()); __v })).wrapping_neg();
}

pub fn total__float64(xs: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(0.0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = { let __tmp_x = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1.0; __tmp_x * __tmp_y }; let __tmp_y = x; __tmp_x + __tmp_y }; let __tmp_y = 0.0; __tmp_x - __tmp_y }; *s.lock().unwrap() = Some(new_val); };
    } }
    return -(({ let __v = (*s.lock().unwrap().as_ref().unwrap()); __v }));
}

pub fn total__ratio(xs: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<ratio>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().cloned() {
        { let new_val = ratio(Arc::new(GoCell::new(Some(((({ let __named_float = *{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap(); __named_float } * 1.0) + { let __named_float = *x.0.lock().unwrap().as_ref().unwrap(); __named_float }) - 0.0))))); *s.lock().unwrap() = Some(new_val); };
    } }
    return Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(-{ let __named_float = *{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap(); __named_float })))))));
}

pub fn total__complex128(xs: Arc<GoCell<Option<Vec<num::Complex<f64>>>>>) -> Arc<GoCell<Option<num::Complex<f64>>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<num::Complex<f64>>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let new_val = (({ let __tmp_x = (({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }) * num::Complex::<f64>::new(1.0 as f64, 0.0 as f64)); let __tmp_y = x.clone(); __tmp_x + __tmp_y }) - num::Complex::<f64>::new(0.0 as f64, 0.0 as f64)); *s.lock().unwrap() = Some(new_val); };
    } }
    return Arc::new(GoCell::new(Some(-(({ let __v = (*s.lock().unwrap().as_ref().unwrap()); __v })))));
}

pub fn total__int64(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = { let __tmp_x = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as i64; __tmp_x * __tmp_y }; let __tmp_y = x; __tmp_x + __tmp_y }; let __tmp_y = 0 as i64; __tmp_x - __tmp_y }; *s.lock().unwrap() = Some(new_val); };
    } }
    return -(({ let __v = (*s.lock().unwrap().as_ref().unwrap()); __v }));
}

pub fn gcd__int(mut a: Arc<GoCell<Option<i64>>>, mut b: Arc<GoCell<Option<i64>>>) -> i64 {
    while { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x != __tmp_y } {
        {
            let __tmp_0 = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_rem(__tmp_x, __tmp_y) };
            *a.lock().unwrap() = Some(__tmp_0);
            *b.lock().unwrap() = Some(__tmp_1);
        };
    }
    return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x & ! __tmp_y };
}

pub fn gcd__count(mut a: Arc<GoCell<Option<count_>>>, mut b: Arc<GoCell<Option<count_>>>) -> Arc<GoCell<Option<count_>>> {
    while { let __tmp_x = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = count_(Arc::new(GoCell::new(Some(0 as i64)))); __tmp_x != __tmp_y } {
        {
            let __tmp_0 = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x % __tmp_y };
            *a.lock().unwrap() = Some(__tmp_0);
            *b.lock().unwrap() = Some(__tmp_1);
        };
    }
    return Arc::new(GoCell::new(Some(count_(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } & ! 0))))))));
}

pub fn gcd__uint8(mut a: Arc<GoCell<Option<u8>>>, mut b: Arc<GoCell<Option<u8>>>) -> u8 {
    while { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0 as u8; __tmp_x != __tmp_y } {
        {
            let __tmp_0 = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x % __tmp_y };
            *a.lock().unwrap() = Some(__tmp_0);
            *b.lock().unwrap() = Some(__tmp_1);
        };
    }
    return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0 as u8; __tmp_x & ! __tmp_y };
}

pub fn sum_ints__int(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return {
        let __tmp_x = { let __tmp_x = sum__int(xs.clone()); let __tmp_y = total__int(xs.clone()); __tmp_x + __tmp_y };
        let __tmp_y =
            gcd__int(
                Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))),
                Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() })))
            );
        __tmp_x + __tmp_y
    };
}

pub fn sum_ints__count(xs: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(count_(Arc::new(GoCell::new(Some((({ let __named_value = (*(*sum__count(xs.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value } + { let __named_value = (*(*total__count(xs.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value }) + { let __named_value = (*(*gcd__count(
    Arc::new(GoCell::new(Some({ let __arg_value = count_(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()); __named_value })))); __arg_value }))),
    Arc::new(GoCell::new(Some({ let __arg_value = count_(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()); __named_value })))); __arg_value })))
).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value }))))))));
}

pub fn sum_bytes__uint8(a: Arc<GoCell<Option<u8>>>, b: Arc<GoCell<Option<u8>>>) -> u8 {
    return { let __tmp_x = { let __tmp_x = sum__uint8(Arc::new(GoCell::new(Some(vec![{ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }])))); let __tmp_y = gcd__uint8(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __tmp_x + __tmp_y }; let __tmp_y = total__uint8(Arc::new(GoCell::new(Some(vec![{ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }])))); __tmp_x - __tmp_y };
}

pub fn sum_floats__float64(xs: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return { let __tmp_x = sum__float64(xs.clone()); let __tmp_y = total__float64(xs.clone()); __tmp_x * __tmp_y };
}

pub fn sum_floats__ratio(xs: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(({ let __named_float = *(*sum__ratio(xs.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap(); __named_float } * { let __named_float = *(*total__ratio(xs.clone()).lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap(); __named_float }))))))));
}

pub fn sum_complex__complex128(xs: Arc<GoCell<Option<Vec<num::Complex<f64>>>>>) -> Arc<GoCell<Option<num::Complex<f64>>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return total__complex128(xs.clone());
}

pub fn sum_whole__int64(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return { let __tmp_x = sum__int64(xs.clone()); let __tmp_y = total__int64(xs.clone()); __tmp_x + __tmp_y };
}

pub fn sum_whole__uint8(xs: Arc<GoCell<Option<Vec<u8>>>>) -> u8 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return { let __tmp_x = sum__uint8(xs.clone()); let __tmp_y = total__uint8(xs.clone()); __tmp_x + __tmp_y };
}

pub fn count_bytes__string(b: Arc<GoCell<Option<String>>>) -> i64 {
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*b.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); __tmp_x < __tmp_y } {
        { let __rhs = (*Arc::new(GoCell::new(Some({ let __s = &((*b.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize] } as i64))).lock().unwrap().as_ref().unwrap()); let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn count_bytes__name(b: Arc<GoCell<Option<name_>>>) -> i64 {
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (((*(*b.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()).len() as i64); __tmp_x < __tmp_y } {
        { let __rhs = (*Arc::new(GoCell::new(Some({ let __s = &((*(*b.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize] } as i64))).lock().unwrap().as_ref().unwrap()); let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn count_bytes__slice_byte(b: Arc<GoCell<Option<Vec<u8>>>>) -> i64 {
    let mut b = Arc::new(GoCell::new((*b.lock().unwrap()).clone()));
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*b.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let __rhs = (*Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = b.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() } as i64))).lock().unwrap().as_ref().unwrap()); let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn count_text__string(s: Arc<GoCell<Option<String>>>) -> i64 {
    return { let __tmp_x = count_bytes__string(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __tmp_y = count_bytes__string(Arc::new(GoCell::new(Some({ let __s = &((*s.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; __s[__low..].to_string() })))); __tmp_x + __tmp_y };
}

pub fn count_text__name(s: Arc<GoCell<Option<name_>>>) -> i64 {
    return { let __tmp_x = count_bytes__name(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __tmp_y = count_bytes__name(Arc::new(GoCell::new(Some({ let __arg_value = name_(Arc::new(GoCell::new(Some({ let __s = &((*(*s.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; __s[__low..].to_string() })))); __arg_value })))); __tmp_x + __tmp_y };
}

pub fn count_slice__slice_byte(s: Arc<GoCell<Option<Vec<u8>>>>) -> i64 {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    return count_bytes__slice_byte(s.clone());
}

pub fn count_embedded__string(s: Arc<GoCell<Option<String>>>) -> i64 {
    return {
        let __tmp_x = ({ let __tmp_x = (count_bytes__string(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) as i64); let __tmp_y = (({ let __len = (*s.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); __tmp_x + __tmp_y } as i64);
        let __tmp_y = ((*Arc::new(GoCell::new(Some({ let __s = &((*s.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[(0) as usize] } as i64))).lock().unwrap().as_ref().unwrap()) as i64);
        __tmp_x + __tmp_y
    };
}

pub fn count_embedded__slice_byte(s: Arc<GoCell<Option<Vec<u8>>>>) -> i64 {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    return {
        let __tmp_x = ({ let __tmp_x = (count_bytes__slice_byte(s.clone()) as i64); let __tmp_y = (({ let __len = (*s.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x + __tmp_y } as i64);
        let __tmp_y = ((*Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() } as i64))).lock().unwrap().as_ref().unwrap()) as i64);
        __tmp_x + __tmp_y
    };
}

pub fn first__string(xs: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
}

pub fn first__error(xs: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return { let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
}

pub fn first__count(xs: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(count_(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __seq = { let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()); __named_value })))))));
}

pub fn first_int__count(xs: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    return first__count(xs.clone());
}

pub fn length__int__array3_int(l: Arc<GoCell<Option<[i64; 3]>>>) -> i64 {
    ({ let __len = (*l.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64
}

pub fn length__int__slice_int(l: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut l = Arc::new(GoCell::new((*l.lock().unwrap()).clone()));
    return ({ let __len = (*l.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64;
}

pub fn length_slice__slice_int__int(s: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    return length__int__slice_int(s.clone());
}

pub fn same__string(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<String>>>) -> bool {
    return { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y };
}

pub fn same__name(a: Arc<GoCell<Option<name_>>>, b: Arc<GoCell<Option<name_>>>) -> bool {
    return { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y };
}

pub fn same__bool(a: Arc<GoCell<Option<bool>>>, b: Arc<GoCell<Option<bool>>>) -> bool {
    return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y };
}

pub fn same__int(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> bool {
    return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y };
}

pub fn same__ratio(a: Arc<GoCell<Option<ratio>>>, b: Arc<GoCell<Option<ratio>>>) -> bool {
    return { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y };
}

pub fn same_text__string(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<String>>>) -> bool {
    same__string(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn same_text__name(a: Arc<GoCell<Option<name_>>>, b: Arc<GoCell<Option<name_>>>) -> bool {
    same__name(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn same_bool__bool(a: Arc<GoCell<Option<bool>>>, b: Arc<GoCell<Option<bool>>>) -> bool {
    same__bool(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) && (*Arc::new(GoCell::new(Some({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }))).lock().unwrap().as_ref().unwrap())
}

pub fn same_real__int(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> bool {
    same__int(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) || { let __tmp_x = __cmp__compare__int(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __tmp_y = 0; __tmp_x == __tmp_y }
}

pub fn same_real__ratio(a: Arc<GoCell<Option<ratio>>>, b: Arc<GoCell<Option<ratio>>>) -> bool {
    same__ratio(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) || { let __tmp_x = __cmp__compare__ratio(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __tmp_y = 0; __tmp_x == __tmp_y }
}

fn main() {
    go_install_panic_exit();
    ::cmp::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    println!("{} {} {}", format!("{}", (*largest__string(Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("y".to_string())))), name_(Arc::new(GoCell::new(Some("x".to_string()))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest_text__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("q".to_string()))))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", largest_real__int(Arc::new(GoCell::new(Some(vec![1i64, 3i64, 2i64]))))), format!("{}", (*largest_real__ratio(Arc::new(GoCell::new(Some(vec![ratio(Arc::new(GoCell::new(Some(1.5)))), ratio(Arc::new(GoCell::new(Some(0.5))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest_nested__count(Arc::new(GoCell::new(Some(vec![count_(Arc::new(GoCell::new(Some(4 as i64)))), count_(Arc::new(GoCell::new(Some(5 as i64))))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", (*largest_int__count(Arc::new(GoCell::new(Some(vec![count_(Arc::new(GoCell::new(Some(4 as i64)))), count_(Arc::new(GoCell::new(Some(9 as i64))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest_float__ratio(Arc::new(GoCell::new(Some(vec![ratio(Arc::new(GoCell::new(Some(4.0)))), ratio(Arc::new(GoCell::new(Some(9.0))))])))).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string((largest_exact__float64(Arc::new(GoCell::new(Some(vec![2.0, 8.0]))))) as f64, false); __text });
    println!("{} {} {}", format!("{}", (*largest_mixed__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("m".to_string())))), name_(Arc::new(GoCell::new(Some("n".to_string()))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest_mixed__count(Arc::new(GoCell::new(Some(vec![count_(Arc::new(GoCell::new(Some(7 as i64)))), count_(Arc::new(GoCell::new(Some(6 as i64))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*largest_titled__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("tom".to_string())))), name_(Arc::new(GoCell::new(Some("ann".to_string()))))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", (*largest_narrowed__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("m".to_string())))), name_(Arc::new(GoCell::new(Some("n".to_string()))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", largest_narrow_real__int(Arc::new(GoCell::new(Some(vec![7i64, 6i64]))))), { let __text = go_float_string((largest_narrow_real__float32(Arc::new(GoCell::new(Some(vec![7.0, 6.5]))))) as f64, true); __text });
    println!("{} {}", format!("{}", format_slice(&sorted__map_name_int__name__int(Arc::new(GoCell::new(Some(BTreeMap::<name_, Arc<GoCell<Option<i64>>>>::from([(name_(Arc::new(GoCell::new(Some("b".to_string())))), Arc::new(GoCell::new(Some(1i64)))), (name_(Arc::new(GoCell::new(Some("a".to_string())))), Arc::new(GoCell::new(Some(2i64)))), (name_(Arc::new(GoCell::new(Some("c".to_string())))), Arc::new(GoCell::new(Some(3i64))))]))))))), format!("{}", format_slice(&sorted__map_string_bool__string__bool(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<bool>>>>::from([("z".to_string(), Arc::new(GoCell::new(Some(true)))), ("y".to_string(), Arc::new(GoCell::new(Some(false))))]))))))));
    println!("{} {}", format!("{}", (*outer__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("i".to_string())))), name_(Arc::new(GoCell::new(Some("j".to_string()))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*twice__name(Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("u".to_string())))), name_(Arc::new(GoCell::new(Some("t".to_string()))))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {} {}", format!("{}", sum_ints__int(Arc::new(GoCell::new(Some(vec![12, 18]))))), format!("{}", (*sum_ints__count(Arc::new(GoCell::new(Some(vec![count_(Arc::new(GoCell::new(Some(4 as i64 as i64)))), count_(Arc::new(GoCell::new(Some(6 as i64)))), count_(Arc::new(GoCell::new(Some(8 as i64))))])))).lock().unwrap().as_ref().unwrap())), format!("{}", sum_bytes__uint8(
        Arc::new(GoCell::new(Some(200 as u8))),
        Arc::new(GoCell::new(Some(100 as u8)))
    )), { let __text = go_float_string((sum_floats__float64(Arc::new(GoCell::new(Some(vec![1.5, 2.5]))))) as f64, false); __text }, format!("{}", (*sum_floats__ratio(Arc::new(GoCell::new(Some(vec![ratio(Arc::new(GoCell::new(Some(2.0 as f64))))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", { let __complex = (*sum_complex__complex128(Arc::new(GoCell::new(Some(vec![num::Complex::<f64>::new(0.0 as f64, 1.0 as f64), num::Complex::<f64>::new(2.0 as f64, 0.0 as f64)])))).lock().unwrap().as_ref().unwrap()); let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), format!("{}", sum_whole__int64(Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*Arc::new(GoCell::new(Some(5 as i64))).lock().unwrap().as_ref().unwrap()) as i64; __arg_value }, 6 as i64]))))), format!("{}", sum_whole__uint8(Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*Arc::new(GoCell::new(Some(255 as u8))).lock().unwrap().as_ref().unwrap()) as u8; __arg_value }, 3 as u8]))))));
    println!("{} {} {} {} {}", format!("{}", count_text__string(Arc::new(GoCell::new(Some("hello".to_string()))))), format!("{}", count_text__name(Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some("hi".to_string()))))))))), format!("{}", count_slice__slice_byte(Arc::new(GoCell::new(Some(("abc".to_string()).as_bytes().to_go_slice()))))), format!("{}", count_embedded__string(Arc::new(GoCell::new(Some("xyz".to_string()))))), format!("{}", count_embedded__slice_byte(Arc::new(GoCell::new(Some(vec![1 as u8, 2 as u8]))))));
    println!("{} {}", format!("{}", length_slice__slice_int__int(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))))), format!("{}", length__int__array3_int(Arc::new(GoCell::new(Some([0, 0, 0]))))));
    println!("{} {} {} {} {}", format!("{}", same_text__string(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some("a".to_string()))))), format!("{}", same_text__name(
        Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some("a".to_string()))))))),
        Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some("b".to_string())))))))
    )), format!("{}", same_bool__bool(Arc::new(GoCell::new(Some(true))), Arc::new(GoCell::new(Some(true))))), format!("{}", same_real__int(Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(2))))), format!("{}", same_real__ratio(
        Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(3.0 as f64))))))),
        Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(3.0)))))))
    )));
    println!("{} {} {}", format!("{}", (*first__string(Arc::new(GoCell::new(Some(vec!["s".to_string()])))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match first__error(Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))])))).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*first_int__count(Arc::new(GoCell::new(Some(vec![count_(Arc::new(GoCell::new(Some(3 as i64))))])))).lock().unwrap().as_ref().unwrap())));
    let mut h = Arc::new(GoCell::new(Some(heap__name { items: Default::default() })));
    { let __recv = h.clone(); let __recv_ptr: *mut heap__name = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut heap__name }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some("k".to_string())))))))); __result };
    { let __recv = h.clone(); let __recv_ptr: *mut heap__name = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut heap__name }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(name_(Arc::new(GoCell::new(Some("e".to_string())))))))); __result };
    { let __go_print_arg_1 = { let __recv = h.clone(); let __recv_ptr: *const heap__name = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const heap__name }; let __result = unsafe { &*__recv_ptr }.top(); __result }; let __go_print_value = println!("{} {}", format!("{}", { let __slice_field = (*h.lock().unwrap().as_ref().unwrap()).items.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*h.lock().unwrap().as_ref().unwrap()).items.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut x = Arc::new(GoCell::new(Some(index__name__ratio { m: Arc::new(GoCell::new(Some(BTreeMap::<name_, Arc<GoCell<Option<ratio>>>>::from([(name_(Arc::new(GoCell::new(Some("one".to_string())))), Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(1.0)))))))), (name_(Arc::new(GoCell::new(Some("half".to_string())))), Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(0.5))))))))])))), ..Default::default() })));
    println!("{} {}", format!("{}", format_slice(&{ let __recv = x.clone(); let __recv_ptr: *const index__name__ratio = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const index__name__ratio }; let __result = unsafe { &*__recv_ptr }.keys(); __result })), format!("{}", (*{ let __recv = x.clone(); let __recv_ptr: *const index__name__ratio = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const index__name__ratio }; let __result = unsafe { &*__recv_ptr }.best(); __result }.lock().unwrap().as_ref().unwrap())));
    let mut f = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Vec<name_>>>>| -> Arc<GoCell<Option<name_>>> { largest__name(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> + Send + Sync>)));
    print!("{} {}\n", format!("{}", "func([]main.name) main.name"), format!("{}", (*{
    let __f: Arc<dyn Fn(Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some(vec![name_(Arc::new(GoCell::new(Some("f".to_string()))))])))
    )
}.lock().unwrap().as_ref().unwrap())));
}

pub fn __slices__max__slice_string__string(x: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = std::cmp::max((*m.lock().unwrap().as_ref().unwrap()).clone(), { let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __slices__max__slice_name__name(x: Arc<GoCell<Option<Vec<name_>>>>) -> Arc<GoCell<Option<name_>>> {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = name_(Arc::new(GoCell::new(Some(std::cmp::max((*(*m.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone(), (*{ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()).clone()))))); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __slices__max__slice_int__int(x: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = std::cmp::max(({ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64), ({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() } as i64)); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices__max__slice_ratio__ratio(x: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = ratio(Arc::new(GoCell::new(Some({ let __l = { let __named_float = *{ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap(); __named_float }; let __r = { let __named_float = *{ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.0.lock().unwrap().as_ref().unwrap(); __named_float }; if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } })))); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __slices__max__slice_count__count(x: Arc<GoCell<Option<Vec<count_>>>>) -> Arc<GoCell<Option<count_>>> {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some(count_(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()); __named_value })))))));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = count_(Arc::new(GoCell::new(Some(std::cmp::max({ let __named_value = (*{ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value }, { let __named_value = (*{ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.0.lock().unwrap().as_ref().unwrap()); __named_value }))))); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __slices__max__slice_float64__float64(x: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = { let __l = ({ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v } as f64); let __r = ({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() } as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } }; *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices__max__slice_float32__float32(x: Arc<GoCell<Option<Vec<f32>>>>) -> f32 {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Max: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = { let __l = ({ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v } as f32); let __r = ({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() } as f32); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } }; *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices__min__slice_ratio__ratio(x: Arc<GoCell<Option<Vec<ratio>>>>) -> Arc<GoCell<Option<ratio>>> {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    if { let __tmp_x = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x < __tmp_y } {
        std::panic::panic_any(Box::new("slices.Min: empty list".to_string()) as Box<dyn Any + Send + Sync>);
    }
    let mut m = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        { let new_val = ratio(Arc::new(GoCell::new(Some({ let __l = { let __named_float = *{ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap(); __named_float }; let __r = { let __named_float = *{ let __seq = { let __seq_holder = x.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.0.lock().unwrap().as_ref().unwrap(); __named_float }; if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))); *m.lock().unwrap() = Some(new_val); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __slices__sorted__name(seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<name_>>>> {
    let mut s = __slices__collect__name(Arc::new(GoCell::new({ let __func_value = (*seq.lock().unwrap()).clone(); __func_value })));
    let mut s = { let __slice_header = GoSliceHeader::go_slice_header(&s); Arc::new(GoCell::new(__slice_header)) };
    __slices__sort__slice_name__name(s.clone());
    return s.clone();
}

pub fn __slices__sorted__string(seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    let mut s = __slices__collect__string(Arc::new(GoCell::new({ let __func_value = (*seq.lock().unwrap()).clone(); __func_value })));
    let mut s = { let __slice_header = GoSliceHeader::go_slice_header(&s); Arc::new(GoCell::new(__slice_header)) };
    __slices__sort__slice_string__string(s.clone());
    return s.clone();
}

pub fn __maps__keys__map_name_int__name__int(m: Arc<GoCell<Option<BTreeMap<name_, Arc<GoCell<Option<i64>>>>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>> {
    let m_closure_clone = m.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>| {
        for (k, _) in { let __range_holder = m_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(k.clone())))
            )
        } {
        return;
    }
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

pub fn __maps__keys__map_string_bool__string__bool(m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<bool>>>>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>> {
    let m_closure_clone = m.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>| {
        for (k, _) in { let __range_holder = m_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(k.clone())))
            )
        } {
        return;
    }
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

pub fn __maps__keys__map_name_ratio__name__ratio(m: Arc<GoCell<Option<BTreeMap<name_, Arc<GoCell<Option<ratio>>>>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>> {
    let m_closure_clone = m.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>| {
        for (k, _) in { let __range_holder = m_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(k.clone())))
            )
        } {
        return;
    }
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

pub fn __cmp__less__name(x: Arc<GoCell<Option<name_>>>, y: Arc<GoCell<Option<name_>>>) -> bool {
    (__cmp_is_na_n__name(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) && !__cmp_is_na_n__name(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))) || { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x < __tmp_y }
}

pub fn __cmp__less__string(x: Arc<GoCell<Option<String>>>, y: Arc<GoCell<Option<String>>>) -> bool {
    (__cmp_is_na_n__string(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) && !__cmp_is_na_n__string(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))) || { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x < __tmp_y }
}

pub fn __cmp__compare__int(x: Arc<GoCell<Option<i64>>>, y: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut xNaN = __cmp_is_na_n__int(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    let mut yNaN = __cmp_is_na_n__int(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    if xNaN {
        if yNaN {
        return 0;
    }
        return -(1);
    }
    if yNaN {
        return 1;
    }
    if { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        return -(1);
    }
    if { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        return 1;
    }
    0
}

pub fn __cmp__compare__ratio(x: Arc<GoCell<Option<ratio>>>, y: Arc<GoCell<Option<ratio>>>) -> i64 {
    let mut xNaN = __cmp_is_na_n__ratio(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    let mut yNaN = __cmp_is_na_n__ratio(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    if xNaN {
        if yNaN {
        return 0;
    }
        return -(1);
    }
    if yNaN {
        return 1;
    }
    if { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x < __tmp_y } {
        return -(1);
    }
    if { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x > __tmp_y } {
        return 1;
    }
    0
}

pub fn __slices__sort__slice_name__name(x: Arc<GoCell<Option<Vec<name_>>>>) {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    let mut n = Arc::new(GoCell::new(Some(({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
    { let __call_arg3 = Arc::new(GoCell::new(Some({ let __arg_value = math_bits::len(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as u64; __arg_value })))); __arg_value }))); __slices_pdqsort_ordered__name(
    x.clone(),
    Arc::new(GoCell::new(Some(0))),
    Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg3
) };
}

pub fn __slices__sort__slice_string__string(x: Arc<GoCell<Option<Vec<String>>>>) {
    let mut x = Arc::new(GoCell::new((*x.lock().unwrap()).clone()));
    let mut n = Arc::new(GoCell::new(Some(({ let __len = (*x.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
    { let __call_arg3 = Arc::new(GoCell::new(Some({ let __arg_value = math_bits::len(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as u64; __arg_value })))); __arg_value }))); __slices_pdqsort_ordered__string(
    x.clone(),
    Arc::new(GoCell::new(Some(0))),
    Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg3
) };
}

pub fn __slices__collect__ratio(seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<ratio>>>> {
    __slices__append_seq__slice_ratio__ratio(
        Arc::new(GoCell::new(None::<Vec<ratio>>)),
        Arc::new(GoCell::new({ let __func_value = (*seq.lock().unwrap()).clone(); __func_value }))
    )
}

pub fn __slices__collect__name(seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<name_>>>> {
    __slices__append_seq__slice_name__name(
        Arc::new(GoCell::new(None::<Vec<name_>>)),
        Arc::new(GoCell::new({ let __func_value = (*seq.lock().unwrap()).clone(); __func_value }))
    )
}

pub fn __slices__collect__string(seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    __slices__append_seq__slice_string__string(
        Arc::new(GoCell::new(None::<Vec<String>>)),
        Arc::new(GoCell::new({ let __func_value = (*seq.lock().unwrap()).clone(); __func_value }))
    )
}

pub fn __maps__values__map_name_ratio__name__ratio(m: Arc<GoCell<Option<BTreeMap<name_, Arc<GoCell<Option<ratio>>>>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>> {
    let m_closure_clone = m.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>| {
        for (_, v) in { let __range_holder = m_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let v = Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone())));
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                v.clone()
            )
        } {
        return;
    }
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

pub fn __cmp_is_na_n__int(x: Arc<GoCell<Option<i64>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x != __bin_x };
}

pub fn __cmp_is_na_n__ratio(x: Arc<GoCell<Option<ratio>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x.clone() != __bin_x };
}

pub fn __cmp_is_na_n__name(x: Arc<GoCell<Option<name_>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x.clone() != __bin_x };
}

pub fn __cmp_is_na_n__string(x: Arc<GoCell<Option<String>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x != __bin_x };
}

pub fn __slices_pdqsort_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, mut a: Arc<GoCell<Option<i64>>>, mut b: Arc<GoCell<Option<i64>>>, mut limit: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    const maxInsertion: i64 = 12;

    let mut wasBalanced = Arc::new(GoCell::new(Some(true)));let mut wasPartitioned = Arc::new(GoCell::new(Some(true)));
    loop {
        let mut length = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
        if { let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 12; __tmp_x <= __tmp_y } {
        __slices_insertion_sort_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return;
    }
        if { let __tmp_x = { let __v = (*limit.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        __slices_heap_sort_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return;
    }
        if !{ let __v = (*wasBalanced.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        __slices_break_patterns_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        { let mut guard = limit.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        let (mut pivot, mut hint) = __slices_choose_pivot_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        if { let __tmp_x = ({ let __v = (*hint.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_DECREASING_HINT as i64)))); __tmp_x == __tmp_y } {
        __slices_reverse_range_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        { let new_val = { let __tmp_x = ({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }); let __tmp_y = ({ let __tmp_x = pivot; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }); __tmp_x - __tmp_y }; pivot = new_val; };
        { let new_val = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64)))); *hint.lock().unwrap() = Some(new_val); };
    }
        if { let __v = (*wasBalanced.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __v = (*wasPartitioned.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __tmp_x = ({ let __v = (*hint.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64)))); __tmp_x == __tmp_y } {
        if __slices_partial_insertion_sort_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) {
        return;
    }
    }
        if {
            let __go_cond_0 = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(pivot) as usize].clone() })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        let mut mid = __slices_partition_equal_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(pivot)))
        );
        { let new_val = mid; *a.lock().unwrap() = Some(new_val); };
        continue
    }
        let (mut mid, mut alreadyPartitioned) = __slices_partition_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(pivot)))
        );
        { let new_val = alreadyPartitioned; *wasPartitioned.lock().unwrap() = Some(new_val); };
        let (mut leftLen, mut rightLen) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = mid; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = mid; __tmp_x - __tmp_y }))); __tuple_value });
        let mut balanceThreshold = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x / __tmp_y })));
        if { let __tmp_x = { let __v = (*leftLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*rightLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        { let new_val = { let __tmp_x = { let __v = (*leftLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*balanceThreshold.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y }; *wasBalanced.lock().unwrap() = Some(new_val); };
        __slices_pdqsort_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(mid))),
            Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let new_val = { let __tmp_x = mid; let __tmp_y = 1; __tmp_x + __tmp_y }; *a.lock().unwrap() = Some(new_val); };
    } else {
        { let new_val = { let __tmp_x = { let __v = (*rightLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*balanceThreshold.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y }; *wasBalanced.lock().unwrap() = Some(new_val); };
        __slices_pdqsort_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __tmp_x = mid; let __tmp_y = 1; __tmp_x + __tmp_y }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let new_val = mid; *b.lock().unwrap() = Some(new_val); };
    }
    }
}

pub fn __slices_pdqsort_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, mut a: Arc<GoCell<Option<i64>>>, mut b: Arc<GoCell<Option<i64>>>, mut limit: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    const maxInsertion: i64 = 12;

    let mut wasBalanced = Arc::new(GoCell::new(Some(true)));let mut wasPartitioned = Arc::new(GoCell::new(Some(true)));
    loop {
        let mut length = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
        if { let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 12; __tmp_x <= __tmp_y } {
        __slices_insertion_sort_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return;
    }
        if { let __tmp_x = { let __v = (*limit.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        __slices_heap_sort_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return;
    }
        if !{ let __v = (*wasBalanced.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        __slices_break_patterns_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        { let mut guard = limit.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        let (mut pivot, mut hint) = __slices_choose_pivot_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        if { let __tmp_x = ({ let __v = (*hint.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_DECREASING_HINT as i64)))); __tmp_x == __tmp_y } {
        __slices_reverse_range_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        { let new_val = { let __tmp_x = ({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }); let __tmp_y = ({ let __tmp_x = pivot; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }); __tmp_x - __tmp_y }; pivot = new_val; };
        { let new_val = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64)))); *hint.lock().unwrap() = Some(new_val); };
    }
        if { let __v = (*wasBalanced.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __v = (*wasPartitioned.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __tmp_x = ({ let __v = (*hint.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = __slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64)))); __tmp_x == __tmp_y } {
        if __slices_partial_insertion_sort_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) {
        return;
    }
    }
        if {
            let __go_cond_0 = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(pivot) as usize].clone() })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        let mut mid = __slices_partition_equal_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(pivot)))
        );
        { let new_val = mid; *a.lock().unwrap() = Some(new_val); };
        continue
    }
        let (mut mid, mut alreadyPartitioned) = __slices_partition_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(pivot)))
        );
        { let new_val = alreadyPartitioned; *wasPartitioned.lock().unwrap() = Some(new_val); };
        let (mut leftLen, mut rightLen) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = mid; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = mid; __tmp_x - __tmp_y }))); __tuple_value });
        let mut balanceThreshold = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x / __tmp_y })));
        if { let __tmp_x = { let __v = (*leftLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*rightLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        { let new_val = { let __tmp_x = { let __v = (*leftLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*balanceThreshold.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y }; *wasBalanced.lock().unwrap() = Some(new_val); };
        __slices_pdqsort_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(mid))),
            Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let new_val = { let __tmp_x = mid; let __tmp_y = 1; __tmp_x + __tmp_y }; *a.lock().unwrap() = Some(new_val); };
    } else {
        { let new_val = { let __tmp_x = { let __v = (*rightLen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*balanceThreshold.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y }; *wasBalanced.lock().unwrap() = Some(new_val); };
        __slices_pdqsort_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __tmp_x = mid; let __tmp_y = 1; __tmp_x + __tmp_y }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let new_val = mid; *b.lock().unwrap() = Some(new_val); };
    }
    }
}

pub fn __slices__append_seq__slice_ratio__ratio(mut s: Arc<GoCell<Option<Vec<ratio>>>>, seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<ratio>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_1_0: Arc<GoCell<Option<[Vec<ratio>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Vec::nil()))));
    let mut s_closure_clone = s.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = seq.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<ratio>>>| -> bool {
        let mut s_closure_clone = s_closure_clone.clone();
        let mut v = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s_closure_clone.clone(); let __append_value = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<ratio> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *s_closure_clone.lock().unwrap() = __slice_header; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<ratio>>>) -> bool + Send + Sync>)))
        )
    };
    if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = __rf_result_1_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    }
    return s.clone();
}

pub fn __slices__append_seq__slice_name__name(mut s: Arc<GoCell<Option<Vec<name_>>>>, seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<name_>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_2_0: Arc<GoCell<Option<[Vec<name_>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Vec::nil()))));
    let mut s_closure_clone = s.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = seq.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<name_>>>| -> bool {
        let mut s_closure_clone = s_closure_clone.clone();
        let mut v = { let __owned = __rf_param_2_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s_closure_clone.clone(); let __append_value = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<name_> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *s_closure_clone.lock().unwrap() = __slice_header; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<name_>>>) -> bool + Send + Sync>)))
        )
    };
    if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = __rf_result_2_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    }
    return s.clone();
}

pub fn __slices__append_seq__slice_string__string(mut s: Arc<GoCell<Option<Vec<String>>>>, seq: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut __rf_done_3: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_3_0: Arc<GoCell<Option<[Vec<String>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Vec::nil()))));
    let mut s_closure_clone = s.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = seq.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_3_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut s_closure_clone = s_closure_clone.clone();
        let mut v = { let __owned = __rf_param_3_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s_closure_clone.clone(); let __append_value = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *s_closure_clone.lock().unwrap() = __slice_header; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))
        )
    };
    if { let __v = (*__rf_done_3.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = __rf_result_3_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    }
    return s.clone();
}

pub fn __slices_insertion_sort_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        let mut j = { let __owned = i.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = __cmp__less__name(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn __slices_insertion_sort_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        let mut j = { let __owned = i.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = __cmp__less__string(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn __slices_heap_sort_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut first = { let __owned = a.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    let mut lo = Arc::new(GoCell::new(Some(0i64)));
    let mut hi = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = ({ let __tmp_x = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }); let __tmp_y = 2; __tmp_x / __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        __slices_sift_down_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = hi.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        __slices_sift_down_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = lo.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
}

pub fn __slices_heap_sort_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut first = { let __owned = a.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    let mut lo = Arc::new(GoCell::new(Some(0i64)));
    let mut hi = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = ({ let __tmp_x = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }); let __tmp_y = 2; __tmp_x / __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        __slices_sift_down_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = hi.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        __slices_sift_down_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = lo.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        );
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
}

pub fn __slices_break_patterns_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut length = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    if { let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x >= __tmp_y } {
        let mut random = Arc::new(GoCell::new(Some(__slices_xorshift(Arc::new(GoCell::new(Some(({ let __v = (*length.lock().unwrap().as_ref().unwrap()); __v }) as u64)))))));
        let mut modulus = __slices_next_power_of_two(Arc::new(GoCell::new(Some({ let __arg_holder = length.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        let __go_binary_0 = (*a.lock().unwrap().as_ref().unwrap());
let __go_binary_1 = (*length.lock().unwrap().as_ref().unwrap());
let __go_binary_2 = 4;
let __go_binary_3 = __go_binary_1 / __go_binary_2;
let __go_binary_4 = 2;
let __go_binary_5 = __go_binary_3 * __go_binary_4;
let __go_binary_6 = __go_binary_0 + __go_binary_5;
let __go_binary_7 = 1;
let __go_binary_8 = __go_binary_6 - __go_binary_7;
let mut idx = Arc::new(GoCell::new(Some(__go_binary_8)));
    while { let __tmp_x = { let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = ({ let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }); let __tmp_y = 2; __tmp_x * __tmp_y }; __tmp_x + __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y }; __tmp_x <= __tmp_y } {
        let mut other = Arc::new(GoCell::new(Some((({ let __tmp_x = (*Arc::new(GoCell::new(Some({ let __recv = random.clone(); let __recv_ptr: *mut __slices_xorshift = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __slices_xorshift }; let __result = unsafe { &mut *__recv_ptr }.next(); __result } as u64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = ({ let __tmp_x = modulus; let __tmp_y = 1 as u64; __tmp_x - __tmp_y }); __tmp_x & __tmp_y })) as i64)));
        if { let __tmp_x = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y } {
        { let __rhs = (*length.lock().unwrap().as_ref().unwrap()); let mut guard = other.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - __rhs); };
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = idx.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
}

pub fn __slices_break_patterns_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut length = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    if { let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x >= __tmp_y } {
        let mut random = Arc::new(GoCell::new(Some(__slices_xorshift(Arc::new(GoCell::new(Some(({ let __v = (*length.lock().unwrap().as_ref().unwrap()); __v }) as u64)))))));
        let mut modulus = __slices_next_power_of_two(Arc::new(GoCell::new(Some({ let __arg_holder = length.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        let __go_binary_0 = (*a.lock().unwrap().as_ref().unwrap());
let __go_binary_1 = (*length.lock().unwrap().as_ref().unwrap());
let __go_binary_2 = 4;
let __go_binary_3 = __go_binary_1 / __go_binary_2;
let __go_binary_4 = 2;
let __go_binary_5 = __go_binary_3 * __go_binary_4;
let __go_binary_6 = __go_binary_0 + __go_binary_5;
let __go_binary_7 = 1;
let __go_binary_8 = __go_binary_6 - __go_binary_7;
let mut idx = Arc::new(GoCell::new(Some(__go_binary_8)));
    while { let __tmp_x = { let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = ({ let __tmp_x = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }); let __tmp_y = 2; __tmp_x * __tmp_y }; __tmp_x + __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y }; __tmp_x <= __tmp_y } {
        let mut other = Arc::new(GoCell::new(Some((({ let __tmp_x = (*Arc::new(GoCell::new(Some({ let __recv = random.clone(); let __recv_ptr: *mut __slices_xorshift = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __slices_xorshift }; let __result = unsafe { &mut *__recv_ptr }.next(); __result } as u64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = ({ let __tmp_x = modulus; let __tmp_y = 1 as u64; __tmp_x - __tmp_y }); __tmp_x & __tmp_y })) as i64)));
        if { let __tmp_x = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y } {
        { let __rhs = (*length.lock().unwrap().as_ref().unwrap()); let mut guard = other.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - __rhs); };
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*idx.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = idx.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
}

pub fn __slices_choose_pivot_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<__slices_sortedHint>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut pivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut hint: Arc<GoCell<Option<__slices_sortedHint>>> = Arc::new(GoCell::new(Some(Default::default())));

    const shortestNinther: i64 = 50;
const maxSwaps: i64 = 4 * 3;

    let mut l = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    let mut swaps: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 1; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 2; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));let mut k = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 3; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));
    if { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x >= __tmp_y } {
        if { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x >= __tmp_y } {
        { let new_val = __slices_median_adjacent_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *i.lock().unwrap() = Some(new_val); };
        { let new_val = __slices_median_adjacent_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = j.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *j.lock().unwrap() = Some(new_val); };
        { let new_val = __slices_median_adjacent_ordered__name(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *k.lock().unwrap() = Some(new_val); };
    }
        { let new_val = __slices_median_ordered__name(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = j.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            swaps.clone()
        ); *j.lock().unwrap() = Some(new_val); };
    }
    { let _switch_val = { let __v = (*swaps.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == (0) {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64))))))));
        } else if _switch_val == (12) {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_DECREASING_HINT as i64))))))));
        } else {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_UNKNOWN_HINT as i64))))))));
        }
    }
}

pub fn __slices_choose_pivot_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<__slices_sortedHint>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut pivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut hint: Arc<GoCell<Option<__slices_sortedHint>>> = Arc::new(GoCell::new(Some(Default::default())));

    const shortestNinther: i64 = 50;
const maxSwaps: i64 = 4 * 3;

    let mut l = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })));
    let mut swaps: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 1; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 2; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));let mut k = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x / __tmp_y }; let __tmp_y = 3; __tmp_x * __tmp_y }; __tmp_x + __tmp_y })));
    if { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x >= __tmp_y } {
        if { let __tmp_x = { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x >= __tmp_y } {
        { let new_val = __slices_median_adjacent_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *i.lock().unwrap() = Some(new_val); };
        { let new_val = __slices_median_adjacent_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = j.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *j.lock().unwrap() = Some(new_val); };
        { let new_val = __slices_median_adjacent_ordered__string(data.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), swaps.clone()); *k.lock().unwrap() = Some(new_val); };
    }
        { let new_val = __slices_median_ordered__string(
            data.clone(),
            Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = j.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            swaps.clone()
        ); *j.lock().unwrap() = Some(new_val); };
    }
    { let _switch_val = { let __v = (*swaps.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == (0) {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_INCREASING_HINT as i64))))))));
        } else if _switch_val == (12) {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_DECREASING_HINT as i64))))))));
        } else {
            return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some(__slices_sortedHint(Arc::new(GoCell::new(Some(__SLICES_UNKNOWN_HINT as i64))))))));
        }
    }
}

pub fn __slices_reverse_range_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut i = { let __owned = a.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
}

pub fn __slices_reverse_range_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut i = { let __owned = a.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
}

pub fn __slices_partial_insertion_sort_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> bool {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    const maxSteps: i64 = 5;
const shortestShifting: i64 = 50;

    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    let mut j = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x < __tmp_y } {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y } {
        return true;
    }
        if { let __tmp_x = { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 50; __tmp_x < __tmp_y } {
        return false;
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        if { let __tmp_x = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 2; __tmp_x >= __tmp_y } {
        {
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x >= __tmp_y } {
        if !__cmp__less__name(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    }
    }
        if { let __tmp_x = { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 2; __tmp_x >= __tmp_y } {
        {
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        if !__cmp__less__name(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    false
}

pub fn __slices_partial_insertion_sort_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> bool {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    const maxSteps: i64 = 5;
const shortestShifting: i64 = 50;

    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    let mut j = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x < __tmp_y } {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y } {
        return true;
    }
        if { let __tmp_x = { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 50; __tmp_x < __tmp_y } {
        return false;
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        if { let __tmp_x = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 2; __tmp_x >= __tmp_y } {
        {
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x >= __tmp_y } {
        if !__cmp__less__string(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    }
    }
        if { let __tmp_x = { let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }; let __tmp_y = 2; __tmp_x >= __tmp_y } {
        {
    let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        if !__cmp__less__string(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    false
}

pub fn __slices_partition_equal_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, pivot: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut newpivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    let (mut i, mut j) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))); __tuple_value });
    loop {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices_partition_equal_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, pivot: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut newpivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    let (mut i, mut j) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))); __tuple_value });
    loop {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices_partition_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, pivot: Arc<GoCell<Option<i64>>>) -> (i64, bool) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut newpivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut alreadyPartitioned: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));

    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    let (mut i, mut j) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))); __tuple_value });
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = __cmp__less__name(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = !__cmp__less__name(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, true);
    }
    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    loop {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, false);
}

pub fn __slices_partition_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, pivot: Arc<GoCell<Option<i64>>>) -> (i64, bool) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut newpivot: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut alreadyPartitioned: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));

    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*pivot.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    let (mut i, mut j) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))); __tuple_value });
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = __cmp__less__string(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = !__cmp__less__string(
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
            );
            __go_cond_1
        } else {
            false
        }
    } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, true);
    }
    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    loop {
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        while {
            let __go_cond_0 = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x <= __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = !__cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        break
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    {
        let __go_lhs_sequence_0 = data.clone();
        let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __go_lhs_sequence_1 = data.clone();
        let __go_lhs_index_1 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    return ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }, false);
}

pub fn __slices_sift_down_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, lo: Arc<GoCell<Option<i64>>>, hi: Arc<GoCell<Option<i64>>>, first: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut root = { let __owned = lo.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    loop {
        let mut child = Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = 2; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y })));
        if { let __tmp_x = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y } {
        break
    }
        if {
            let __go_cond_0 = { let __tmp_x = { let __tmp_x = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }; let __tmp_y = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__name(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = child.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        if !__cmp__less__name(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        return;
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let new_val = child.lock().unwrap().as_ref().unwrap().clone(); *root.lock().unwrap() = Some(new_val); };
    }
}

pub fn __slices_sift_down_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, lo: Arc<GoCell<Option<i64>>>, hi: Arc<GoCell<Option<i64>>>, first: Arc<GoCell<Option<i64>>>) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    let mut root = { let __owned = lo.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    loop {
        let mut child = Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = 2; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y })));
        if { let __tmp_x = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x >= __tmp_y } {
        break
    }
        if {
            let __go_cond_0 = { let __tmp_x = { let __tmp_x = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }; let __tmp_y = { let __v = (*hi.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = __cmp__less__string(
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value }))),
                    Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value })))
                );
                __go_cond_1
            } else {
                false
            }
        } {
        { let mut guard = child.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        if !__cmp__less__string(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() }; __arg_value })))
        ) {
        return;
    }
        {
            let __go_lhs_sequence_0 = data.clone();
            let __go_lhs_index_0 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __go_lhs_sequence_1 = data.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*child.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*root.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let new_val = child.lock().unwrap().as_ref().unwrap().clone(); *root.lock().unwrap() = Some(new_val); };
    }
}

pub fn __slices_next_power_of_two(length: Arc<GoCell<Option<i64>>>) -> u64 {
    return { let __shift_x = 1u64; let __shift_c = (math_bits::len(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __v = (*length.lock().unwrap().as_ref().unwrap()); __v }) as u64; __arg_value }))))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } };
}

pub fn __slices_median_adjacent_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    return __slices_median_ordered__name(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))),
        swaps.clone()
    );
}

pub fn __slices_median_adjacent_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    return __slices_median_ordered__string(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))),
        swaps.clone()
    );
}

pub fn __slices_median_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, mut a: Arc<GoCell<Option<i64>>>, mut b: Arc<GoCell<Option<i64>>>, mut c: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__name(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *a.lock().unwrap() = Some(__tmp_0); *b.lock().unwrap() = Some(__tmp_1); };
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__name(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *b.lock().unwrap() = Some(__tmp_0); *c.lock().unwrap() = Some(__tmp_1); };
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__name(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *a.lock().unwrap() = Some(__tmp_0); *b.lock().unwrap() = Some(__tmp_1); };
    return { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices_median_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, mut a: Arc<GoCell<Option<i64>>>, mut b: Arc<GoCell<Option<i64>>>, mut c: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__string(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *a.lock().unwrap() = Some(__tmp_0); *b.lock().unwrap() = Some(__tmp_1); };
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__string(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *b.lock().unwrap() = Some(__tmp_0); *c.lock().unwrap() = Some(__tmp_1); };
    { let (__tmp_0, __tmp_1) = __slices_order2_ordered__string(
        data.clone(),
        Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        swaps.clone()
    ); *a.lock().unwrap() = Some(__tmp_0); *b.lock().unwrap() = Some(__tmp_1); };
    return { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __slices_order2_ordered__name(data: Arc<GoCell<Option<Vec<name_>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> (i64, i64) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    if __cmp__less__name(
        Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
        Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
    ) {
        { let mut guard = swaps.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v });
    }
    return ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
}

pub fn __slices_order2_ordered__string(data: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, swaps: Arc<GoCell<Option<i64>>>) -> (i64, i64) {
    let mut data = Arc::new(GoCell::new((*data.lock().unwrap()).clone()));
    if __cmp__less__string(
        Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
        Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = data.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))
    ) {
        { let mut guard = swaps.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v });
    }
    return ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
}

impl GoValueClone for heap__name {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for index__name__ratio {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
