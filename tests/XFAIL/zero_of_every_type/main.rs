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


// A slice of pointers whose element type's String has a pointer receiver:
// each pointee prints as text gives it, from a copy (#467). The pointers
// are copied out first, and the slice's lock released, since String can
// read the slice again.
fn format_slice_wrapped_text<T, C>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __elems: Option<std::vec::Vec<Arc<GoCell<Option<T>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().to_vec()) };
    match __elems {
        Some(s) => format_slice_wrapped_text_values(&s, text),
        None => "[]".to_string(),
    }
}

// A slice of slices of such pointers, [][]*T, row by row.
fn format_nested_slice_wrapped_text<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __rows: Option<std::vec::Vec<std::vec::Vec<Arc<GoCell<Option<T>>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().iter().map(|inner| inner.as_ref().to_vec()).collect::<std::vec::Vec<_>>()) };
    match __rows {
        Some(rows) => format!("[{}]", rows.iter().map(|row| format_slice_wrapped_text_values(row, text)).collect::<std::vec::Vec<_>>().join(" ")),
        None => "[]".to_string(),
    }
}

fn format_slice_wrapped_text_values<T: Clone>(slice: &[Arc<GoCell<Option<T>>>], text: fn(&T) -> String) -> String {
    let formatted: Vec<String> = slice.iter().map(|v| {
        let __pointee = (*v.lock().unwrap()).clone();
        match __pointee.as_ref() {
            Some(value) => text(value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped_stringer<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_slice_wrapped_stringer_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}

fn format_slice_wrapped_stringer_values<T>(slice: &[Arc<GoCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.lock().unwrap();
        match inner.as_ref() {
            Some(value) => value.to_string(),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

#[allow(dead_code)]
fn go_any_handle_copy(handle: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let __copy = match handle.lock().unwrap().as_ref() {
        None => None,
        Some(value) => match go_any_try_clone(&**value) {
            Some(copy) => Some(copy),
            None => return handle.clone(),
        },
    };
    Arc::new(GoCell::new(__copy))
}

/// Stores Go's copy of source's value in target's cell. A source that no
/// one else holds gives up its value; a value whose type has no copy comes
/// back for the caller to share instead.
#[allow(dead_code)]
fn go_any_store(target: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, source: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Option<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> {
    if Arc::ptr_eq(target, &source) {
        return None;
    }
    let __value = if Arc::strong_count(&source) == 1 {
        source.lock().unwrap().take()
    } else {
        let __copy = match source.lock().unwrap().as_ref() {
            None => None,
            Some(value) => match go_any_try_clone(&**value) {
                Some(copy) => Some(copy),
                None => return Some(source.clone()),
            },
        };
        __copy
    };
    *target.lock().unwrap() = __value;
    None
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

#[derive(Debug, Clone)]
pub struct Point {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
}

impl Point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for Point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Counter {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl Counter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for Counter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Counter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Counter {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Gauge {
    pub level: Arc<GoCell<Option<f64>>>,
}

impl Gauge {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.level.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            level: __go_clone_0_0,
        }
    }
}


impl Default for Gauge {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            level: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Gauge {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.level.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Gauge {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.level.lock().unwrap().as_ref().cloned() }; let __right = { other.level.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Holder {
    pub gauge: Arc<GoCell<Option<Gauge>>>,
}

impl Holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.gauge.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            gauge: __go_clone_0_0,
        }
    }
}


impl Default for Holder {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Gauge::default())));
        Self {
            gauge: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.gauge.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct Level(pub Arc<GoCell<Option<i64>>>);

impl Clone for Level {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Level(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Level {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Level {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Level {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Level {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Level {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Level> for i64 {
    fn eq(&self, other: &Level) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Level> for i64 {
    fn partial_cmp(&self, other: &Level) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Level {
    type Output = Level;
    fn add(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Level {
    type Output = Level;
    fn add(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Level> for i64 {
    type Output = Level;
    fn add(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Level {
    type Output = Level;
    fn sub(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Level {
    type Output = Level;
    fn sub(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Level> for i64 {
    type Output = Level;
    fn sub(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Level {
    type Output = Level;
    fn mul(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Level {
    type Output = Level;
    fn mul(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Level> for i64 {
    type Output = Level;
    fn mul(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Level {
    type Output = Level;
    fn div(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Level {
    type Output = Level;
    fn div(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Level> for i64 {
    type Output = Level;
    fn div(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Level {
    type Output = Level;
    fn neg(self) -> Level {
        Level(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Level {
    type Output = Level;
    fn rem(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Level {
    type Output = Level;
    fn rem(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Level> for i64 {
    type Output = Level;
    fn rem(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Level {
    type Output = Level;
    fn bitand(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Level {
    type Output = Level;
    fn bitand(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Level> for i64 {
    type Output = Level;
    fn bitand(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Level {
    type Output = Level;
    fn bitor(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Level {
    type Output = Level;
    fn bitor(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Level> for i64 {
    type Output = Level;
    fn bitor(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Level {
    type Output = Level;
    fn bitxor(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Level {
    type Output = Level;
    fn bitxor(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Level> for i64 {
    type Output = Level;
    fn bitxor(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Level {
    type Output = Level;
    fn not(self) -> Level {
        Level(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Level {
    type Output = Level;
    fn shl(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Level {
    type Output = Level;
    fn shl(self, other: i32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Level {
    type Output = Level;
    fn shl(self, other: i8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Level {
    type Output = Level;
    fn shl(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Level {
    type Output = Level;
    fn shl(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Level {
    type Output = Level;
    fn shl(self, other: u32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Level {
    type Output = Level;
    fn shl(self, other: u8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Level {
    type Output = Level;
    fn shl(self, other: u16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Level {
    type Output = Level;
    fn shl(self, other: u64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Level {
    type Output = Level;
    fn shl(self, other: usize) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Level {
    type Output = Level;
    fn shr(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Level {
    type Output = Level;
    fn shr(self, other: i32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Level {
    type Output = Level;
    fn shr(self, other: i8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Level {
    type Output = Level;
    fn shr(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Level {
    type Output = Level;
    fn shr(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Level {
    type Output = Level;
    fn shr(self, other: u32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Level {
    type Output = Level;
    fn shr(self, other: u8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Level {
    type Output = Level;
    fn shr(self, other: u16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Level {
    type Output = Level;
    fn shr(self, other: u64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Level {
    type Output = Level;
    fn shr(self, other: usize) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Level {}

impl Ord for Level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub trait Zeroer: std::fmt::Display + Any {
    fn __go_clone_box_zeroer(&self) -> Box<dyn Zeroer + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_zeroer(&self, other: &(dyn Zeroer + Send + Sync)) -> bool;
    fn zero(&self) -> bool;
}

impl Clone for Box<dyn Zeroer + Send + Sync> {
    fn clone(&self) -> Self {
        Zeroer::__go_clone_box_zeroer(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Box__string {
    pub value: Arc<GoCell<Option<String>>>,
    pub next: Arc<GoCell<Option<Box__string>>>,
}

impl Box__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for Box__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            value: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Box__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Box__int {
    pub value: Arc<GoCell<Option<i64>>>,
    pub next: Arc<GoCell<Option<Box__int>>>,
}

impl Box__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for Box__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            value: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Box__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Box__Point {
    pub value: Arc<GoCell<Option<Point>>>,
    pub next: Arc<GoCell<Option<Box__Point>>>,
}

impl Box__Point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for Box__Point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Point::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            value: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Box__Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct Names(pub Arc<GoCell<Option<Vec<String>>>>);

impl Display for Names {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub type Handler = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>;


impl Counter {
    pub fn zero(&self) -> bool {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x == __tmp_y };
    }
}

impl Zeroer for Counter {
    fn zero(&self) -> bool {
        Counter::zero(self)
    }
    fn __go_clone_box_zeroer(&self) -> Box<dyn Zeroer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Zeroer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_zeroer(&self, other: &(dyn Zeroer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Counter>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct CounterPtr(pub Arc<GoCell<Option<Counter>>>);

impl std::fmt::Display for CounterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Zeroer for CounterPtr {
    fn zero(&self) -> bool {
        let __recv_ptr: *const Counter = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter };
        let __recv = unsafe { &*__recv_ptr };
        Counter::zero(__recv)
    }
    fn __go_clone_box_zeroer(&self) -> Box<dyn Zeroer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Zeroer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_zeroer(&self, other: &(dyn Zeroer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<CounterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Gauge {
    pub fn zero(&mut self) {
        { let new_val = 0.0; *self.level.lock().unwrap() = Some(new_val); };
    }

    pub fn nil(&self) -> bool {
        return false;
    }
}

impl Level {
    pub fn zero(&self) -> Arc<GoCell<Option<Level>>> {
        return Arc::new(GoCell::new(Some(Level(Arc::new(GoCell::new(Some(({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } - { let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value }))))))));
    }
}

impl Holder {
    pub fn nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.gauge.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn zero(&mut self) {
        // Forward to embedded type's method
        let embedded = self.gauge.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.zero()
    }
}

pub fn zero_of___point() -> Arc<GoCell<Option<Point>>> {
    let mut v: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(Some(Default::default())));
    return { let __owned = v.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn zero_of__ptr__point() -> Arc<GoCell<Option<Point>>> {
    let mut v: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(None));
    return v.clone();
}

pub fn zero_of___counter() -> Arc<GoCell<Option<Counter>>> {
    let mut v: Arc<GoCell<Option<Counter>>> = Arc::new(GoCell::new(Some(Default::default())));
    return { let __owned = v.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn zero_of__slice_int() -> Arc<GoCell<Option<Vec<i64>>>> {
    let mut v: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));
    return v.clone();
}

pub fn zero_of__map_string_int() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
    let mut v: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
    return v.clone();
}

pub fn zero_of___box_int() -> Arc<GoCell<Option<Box__int>>> {
    let mut v: Arc<GoCell<Option<Box__int>>> = Arc::new(GoCell::new(Some(Default::default())));
    return { let __owned = v.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn zero_of__error() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    let mut v: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
    return { let __err_source = v.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
}

pub fn zero_of__array2_string() -> Arc<GoCell<Option<[String; 2]>>> {
    let mut v: Arc<GoCell<Option<[String; 2]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| String::new()))));
    return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn zero_of___level() -> Arc<GoCell<Option<Level>>> {
    let mut v: Arc<GoCell<Option<Level>>> = Arc::new(GoCell::new(Some(Level(Arc::new(GoCell::new(Some(0)))))));
    return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn or_zero___point(v: Arc<GoCell<Option<Point>>>, keep: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<Point>>> {
    let mut result: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(Some(Default::default())));

    if { let __v = (*keep.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __owned = v.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
    result.clone()
}

pub fn or_zero___counter(v: Arc<GoCell<Option<Counter>>>, keep: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<Counter>>> {
    let mut result: Arc<GoCell<Option<Counter>>> = Arc::new(GoCell::new(Some(Default::default())));

    if { let __v = (*keep.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __owned = v.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
    result.clone()
}

pub fn or_zero__string(v: Arc<GoCell<Option<String>>>, keep: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<String>>> {
    let mut result: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

    if { let __v = (*keep.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
    result.clone()
}

pub fn or_zero___level(v: Arc<GoCell<Option<Level>>>, keep: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<Level>>> {
    let mut result: Arc<GoCell<Option<Level>>> = Arc::new(GoCell::new(Some(Default::default())));

    if { let __v = (*keep.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
    result.clone()
}

pub fn reset___counter(v: Arc<GoCell<Option<Counter>>>) -> (Arc<GoCell<Option<Counter>>>, bool) {
    let mut fresh: Arc<GoCell<Option<Counter>>> = Arc::new(GoCell::new(Some(Default::default())));
    return (
        { let __owned = fresh.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) },
        { let __recv = v.clone(); let __recv_ptr: *const Counter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter }; let __result = unsafe { &*__recv_ptr }.zero(); __result }
    );
}

pub fn pick__ptr__point(a: Arc<GoCell<Option<Point>>>, b: Arc<GoCell<Option<Point>>>) -> Arc<GoCell<Option<Point>>> {
    b.clone()
}

pub fn pick__slice_int(a: Arc<GoCell<Option<Vec<i64>>>>, b: Arc<GoCell<Option<Vec<i64>>>>) -> Arc<GoCell<Option<Vec<i64>>>> {
    let mut a = Arc::new(GoCell::new((*a.lock().unwrap()).clone()));
    let mut b = Arc::new(GoCell::new((*b.lock().unwrap()).clone()));
    return b.clone();
}

pub fn pick__map_int_int(a: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>, b: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>) -> Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>> {
    return b.clone();
}

pub fn pick__chan_int(a: GoChannel<i64>, b: GoChannel<i64>) -> GoChannel<i64> {
    b.clone()
}

pub fn pick__func0_0(a: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, b: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>> {
    Arc::new(GoCell::new({ let __func_value = (*b.lock().unwrap()).clone(); __func_value }))
}

pub fn pick__error(a: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, b: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    { let __err_source = b.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
}

pub fn pick__any(a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, b: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    go_any_handle_copy(&b)
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    let mut p: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(Some(Default::default())));let mut c: Arc<GoCell<Option<Counter>>> = Arc::new(GoCell::new(Some(Default::default())));let mut g: Arc<GoCell<Option<Gauge>>> = Arc::new(GoCell::new(Some(Default::default())));let mut h: Arc<GoCell<Option<Holder>>> = Arc::new(GoCell::new(Some(Default::default())));let mut l: Arc<GoCell<Option<Level>>> = Arc::new(GoCell::new(Some(Level(Arc::new(GoCell::new(Some(0)))))));let mut b: Arc<GoCell<Option<Box__string>>> = Arc::new(GoCell::new(Some(Default::default())));let mut n: Arc<GoCell<Option<Names>>> = Arc::new(GoCell::new(Some(Default::default())));let mut f: Handler = Arc::new(GoCell::new(None));let mut e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));let mut z: Arc<GoCell<Option<Box<dyn Zeroer + Send + Sync>>>> = Arc::new(GoCell::new(None));let mut s: Arc<GoCell<Option<AnonymousStruct1>>> = Arc::new(GoCell::new(Some(Default::default())));let mut u: Arc<GoCell<Option<usize>>> = Arc::new(GoCell::new(Some(0)));let mut w: Arc<GoCell<Option<usize>>> = Arc::new(GoCell::new(Some(0)));let mut x: Arc<GoCell<Option<num::Complex<f64>>>> = Arc::new(GoCell::new(Some(Default::default())));let mut d: Arc<GoCell<Option<time::r#mod::Duration_>>> = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0)))))));let mut t: Arc<GoCell<Option<time::r#mod::Time>>> = Arc::new(GoCell::new(Some(Default::default())));let mut a: Arc<GoCell<Option<[Point; 3]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| Point::default()))));let mut ch: GoChannel<i64> = <GoChannel<i64>>::default();let mut r: GoChannel<i64> = <GoChannel<i64>>::default();let mut ok: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));let mut st: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
    { let __go_print_arg_1 = { let __recv = c.clone(); let __recv_ptr: *const Counter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter }; let __result = unsafe { &*__recv_ptr }.zero(); __result }; let __go_print_arg_2 = Level::zero(&{ let __recv_value = (*l.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_arg_3 = { let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.is_zero(); __result }; let __go_print_value = println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*c.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_1), format!("{}", { let __v = (*g.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __slice_holder = { let __named_slice = n.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __nil = (*__slice_guard).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil }), format!("{}", { let __nil_result = (*f.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match e.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __nil_result = (*z.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*u.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __complex = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_3), format!("{}", format_slice(&a)), format!("{}", ch.is_nil()), format!("{}", r.is_nil()), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __tmp_x = ({ let __v = (*st.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "".to_string(); __tmp_x == __tmp_y })); __go_print_value };
    { let new_val = 2.0; *(*g.lock().unwrap().as_ref().unwrap()).level.lock().unwrap() = Some(new_val); };
    { let __recv = g.clone(); let __recv_ptr: *mut Gauge = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Gauge }; let __result = unsafe { &mut *__recv_ptr }.zero(); __result };
    { let new_val = 3.0; *(*(*h.lock().unwrap().as_ref().unwrap()).gauge.lock().unwrap().as_ref().unwrap()).level.lock().unwrap() = Some(new_val); };
    { let __recv = h.clone(); let __recv_ptr: *mut Holder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Holder }; let __result = unsafe { &mut *__recv_ptr }.zero(); __result };
    let mut none: Arc<GoCell<Option<Gauge>>> = Arc::new(GoCell::new(None));
    { let __go_print_arg_4 = __go_nil_recv_gauge_nil(none.clone()); let __go_print_arg_5 = __go_nil_recv_gauge_nil((g.clone())); let __go_print_value = println!("{} {} {} {}", format!("{}", { let __v = (*g.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_4), format!("{}", __go_print_arg_5)); __go_print_value };
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", (*zero_of___point().lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match { let __pointee = (*zero_of__ptr__point().lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*zero_of___counter().lock().unwrap().as_ref().unwrap())), format!("{}", { let __nil_result = (*zero_of__slice_int().lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", format_map(&zero_of__map_string_int())), format!("{}", (*zero_of___box_int().lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match zero_of__error().lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", format_slice(&zero_of__array2_string())), format!("{}", (*zero_of___level().lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", (*or_zero___point(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some(true)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*or_zero___counter(
        Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(4))), ..Default::default() }))),
        Arc::new(GoCell::new(Some(false)))
    ).lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = (*or_zero__string(Arc::new(GoCell::new(Some("text".to_string()))), Arc::new(GoCell::new(Some(false)))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "".to_string(); __tmp_x == __tmp_y }), format!("{}", (*or_zero___level(
        Arc::new(GoCell::new(Some(Level(Arc::new(GoCell::new(Some(3 as i64))))))),
        Arc::new(GoCell::new(Some(false)))
    ).lock().unwrap().as_ref().unwrap())));
    let (mut fresh, mut was) = reset___counter(Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(5))), ..Default::default() }))));
    println!("{} {}", format!("{}", { let __v = (*fresh.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", was));
    println!("{} {} {} {} {} {} {}", format!("{}", { let __nil_result = (*pick__ptr__point(p.clone(), Arc::new(GoCell::new(None))).lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*pick__slice_int(
        Arc::new(GoCell::new(Some(vec![1i64]))),
        Arc::new(GoCell::new(None))
    ).lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", { let __nil_result = (*pick__map_int_int(
        Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([])))),
        Arc::new(GoCell::new(None))
    ).lock().unwrap()).is_none(); __nil_result }), format!("{}", pick__chan_int(ch.clone(), GoChannel::<i64>::default()).is_nil()), format!("{}", { let __nil_result = (*pick__func0_0(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(None))).lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*pick__error({ let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, Arc::new(GoCell::new(None))).lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*pick__any(
        Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))).clone(),
        Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>))
    ).lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }));
    let mut pointers = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None::<Point>)), Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }))), Arc::new(GoCell::new(None::<Point>))])));
    let mut lists = Arc::new(GoCell::new(Some(vec![Vec::nil(), vec![1i64], Vec::nil()])));
    let mut tables = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::from([("a".to_string(), Arc::new(GoCell::new(None))), ("b".to_string(), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("c".to_string(), Arc::new(GoCell::new(Some(1i64))))])))))]))));
    let mut calls = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        7
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)))])));
    let mut errs = Arc::new(GoCell::new(Some([Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }])));
    let mut boxes = Arc::new(GoCell::new(Some(vec![Box__int { ..Default::default() }, Box__int { value: Arc::new(GoCell::new(Some(2))), next: Default::default(), ..Default::default() }])));
    { let __go_print_arg_6 = Arc::new(GoCell::new(Some(({ let __len = (*lists.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); let __go_print_arg_7 = { let __f_holder = { let __seq = { let __seq_holder = calls.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }; let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }; let __go_print_value = println!("{} {} {} {} {} {} {} {} {} {}", format!("{}", { let __nil_result = (*{ let __seq = { let __seq_holder = pointers.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __v = (*{ let __seq = { let __seq_holder = pointers.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __nil_element = { let __seq = { let __seq_holder = lists.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; __nil_element.is_nil() }), format!("{}", { let __v = (*__go_print_arg_6.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __nil_result = (*{ let __map = { let __map_holder = tables.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __map_holder = tables.clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__k, __v)| (__k.clone(), __v.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map) => format!("map[{}]", __map.iter().map(|(__k, __v)| format!("{}:{}", go_display_value(__k), format_map(__v))).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }), format!("{}", { let __nil_result = (*{ let __seq = { let __seq_holder = calls.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap()).is_none(); __nil_result }), format!("{}", __go_print_arg_7), format!("{}", format_slice_wrapped_stringer(&errs)), format!("{}", format_slice(&boxes))); __go_print_value };
    let mut made = Arc::new(GoCell::new(Some(Box__Point::default())));
    { let new_val = 3; *(*(*made.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap()).x.lock().unwrap() = Some(new_val); };
    { let new_val = Box__Point { value: Arc::new(GoCell::new(Some(Default::default()))), next: Default::default() }; *made.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_8 = {
    let __recv = Arc::new(GoCell::new(Some(Counter::default())));
    let __recv_ptr: *const Counter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter };
    let __result = unsafe { &*__recv_ptr }.zero();
    __result
}; let __go_print_arg_9 = Arc::new(GoCell::new(Some(Level(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*Arc::new(GoCell::new(Some(Level::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value }))))))); let __go_print_value = println!("{} {} {}", format!("{}", { let __v = (*made.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_8), format!("{}", { let __v = (*__go_print_arg_9.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let new_val = Point { x: Arc::new(GoCell::new(Some(0))), y: Arc::new(GoCell::new(Some(0))) }; let __deref_target = { let __seq = { let __seq_holder = pointers.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.clone(); *__deref_target.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", { let __v = (*{ let __seq = { let __seq_holder = pointers.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }));
}

pub fn __go_nil_recv_gauge_nil(g: Arc<GoCell<Option<Gauge>>>) -> bool {
    return { let __nil_result = (*g.lock().unwrap()).is_none(); __nil_result };
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl GoValueClone for Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Counter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Gauge {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Box__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Box__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Box__Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
