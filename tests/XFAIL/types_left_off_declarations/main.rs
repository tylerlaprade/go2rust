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

// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, false)
}

// Prints a value held inside the one being printed: a struct's interface
// field, an element of a []interface{}.
fn format_any_nested(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, true)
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<u16>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Celsius>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Failure>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Pair__int__string>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Point>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<String>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<Point>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i8>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i32>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i8>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Celsius>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Pair__int8__any>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Pair__int__string>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Pair__string__slice_int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Point>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<[f32; 2]>() {
        format_slice_values(&v[..])
    } else if let Some(v) = value.downcast_ref::<[i64; 2]>() {
        format_slice_values(&v[..])
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<GoCell<Option<Point>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<u16>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Celsius>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Failure>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Pair__int__string>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Point>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<String>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<Point>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i8>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<[i64; 2]>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i32>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i8>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<num::Complex<f64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Celsius>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Pair__int8__any>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Pair__int__string>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Pair__string__slice_int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Point>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[[i8; 2]; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[f32; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[i64; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

struct GoPointerError<T> {
    handle: Arc<GoCell<Option<T>>>,
}

impl<T> GoPointerError<T> {
    fn new(handle: Arc<GoCell<Option<T>>>) -> Self { Self { handle } }
}

impl<T: std::fmt::Display> std::fmt::Display for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.handle.lock().unwrap();
        match guard.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => Ok(()),
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Debug for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl<T: std::fmt::Display + Send + Sync + 'static> std::error::Error for GoPointerError<T> {}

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
    if val.is::<Arc<GoCell<Option<Arc<GoCell<Option<Point>>>>>>>() { return "**main.Point" }
    if val.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return "*error" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "*map[string]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<u16>>>>>>>>() { return "map[string]uint16" }
    if val.is::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() { return "*interface {}" }
    if val.is::<Arc<GoCell<Option<Celsius>>>>() { return "*main.Celsius" }
    if val.is::<Arc<GoCell<Option<Failure>>>>() { return "*main.Failure" }
    if val.is::<Arc<GoCell<Option<Pair__int__string>>>>() { return "*main.Pair[int,string]" }
    if val.is::<Arc<GoCell<Option<Point>>>>() { return "*main.Point" }
    if val.is::<Arc<GoCell<Option<String>>>>() { return "*string" }
    if val.is::<Arc<GoCell<Option<Vec<Point>>>>>() { return "[]main.Point" }
    if val.is::<Arc<GoCell<Option<Vec<String>>>>>() { return "[]string" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "*[]int" }
    if val.is::<Arc<GoCell<Option<Vec<i8>>>>>() { return "*[]int8" }
    if val.is::<Arc<GoCell<Option<[i64; 2]>>>>() { return "*[2]int" }
    if val.is::<Arc<GoCell<Option<f64>>>>() { return "*float64" }
    if val.is::<Arc<GoCell<Option<i32>>>>() { return "*int32" }
    if val.is::<Arc<GoCell<Option<i64>>>>() { return "*int" }
    if val.is::<Arc<GoCell<Option<i8>>>>() { return "*int8" }
    if val.is::<Arc<GoCell<Option<num::Complex<f64>>>>>() { return "*complex128" }
    if val.is::<Celsius>() { return "main.Celsius" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<Pair__int8__any>() { return "main.Pair[int8,interface {}]" }
    if val.is::<Pair__int__string>() { return "main.Pair[int,string]" }
    if val.is::<Pair__string__slice_int>() { return "main.Pair[string,[]int]" }
    if val.is::<Point>() { return "main.Point" }
    if val.is::<[[i8; 2]; 2]>() { return "[2][2]int8" }
    if val.is::<[f32; 2]>() { return "[2]float32" }
    if val.is::<[i64; 2]>() { return "[2]int" }
    if val.is::<num::Complex<f64>>() { return "complex128" }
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

fn go_error_wrap(msg: String, wrapped: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Arc<dyn StdError + Send + Sync> {
    let many = wrapped.len() > 1;
    Arc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Arc<dyn StdError + Send + Sync>
}

fn go_errors_join(errs: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let errs: Vec<Arc<dyn StdError + Send + Sync>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Arc::new(GoWrapError { msg, wrapped: errs, many: true }) as Arc<dyn StdError + Send + Sync>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Arc<dyn StdError + Send + Sync>>) -> Vec<Arc<dyn StdError + Send + Sync>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        if let Some(__v) = e.downcast_ref::<strconv::number::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Arc<dyn StdError + Send + Sync>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = Vec::new();
        if let Some(__v) = e.downcast_ref::<strconv::number::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<Failure>(), target.downcast_ref::<Failure>()) { return Arc::ptr_eq(&__a.code, &__b.code); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<Failure>>(), target.downcast_ref::<GoPointerError<Failure>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<Failure>>(), target.downcast_ref::<Failure>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.code, &__b.code)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<Failure>(), target.downcast_ref::<GoPointerError<Failure>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.code, &__b.code)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<strconv::number::NumError>(), target.downcast_ref::<strconv::number::NumError>()) { return Arc::ptr_eq(&__a.func, &__b.func); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<strconv::number::NumError>>(), target.downcast_ref::<GoPointerError<strconv::number::NumError>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<strconv::number::NumError>>(), target.downcast_ref::<strconv::number::NumError>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.func, &__b.func)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<strconv::number::NumError>(), target.downcast_ref::<GoPointerError<strconv::number::NumError>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.func, &__b.func)); }
    false
}

pub const LIMIT: i64 = 40;


pub const SMALL: i8 = 3;


#[derive(Debug)]
pub struct Celsius(pub Arc<GoCell<Option<f64>>>);

impl Clone for Celsius {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Celsius(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Celsius {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Celsius {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for Celsius {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for Celsius {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Celsius {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for Celsius {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Celsius> for f64 {
    fn eq(&self, other: &Celsius) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Celsius> for f64 {
    fn partial_cmp(&self, other: &Celsius) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Celsius {
    type Output = Celsius;
    fn add(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for Celsius {
    type Output = Celsius;
    fn add(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Celsius> for f64 {
    type Output = Celsius;
    fn add(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Celsius {
    type Output = Celsius;
    fn sub(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for Celsius {
    type Output = Celsius;
    fn sub(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Celsius> for f64 {
    type Output = Celsius;
    fn sub(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Celsius {
    type Output = Celsius;
    fn mul(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for Celsius {
    type Output = Celsius;
    fn mul(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Celsius> for f64 {
    type Output = Celsius;
    fn mul(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Celsius {
    type Output = Celsius;
    fn div(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for Celsius {
    type Output = Celsius;
    fn div(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Celsius> for f64 {
    type Output = Celsius;
    fn div(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for Celsius {
    type Output = Celsius;
    fn neg(self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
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


#[derive(Clone)]
pub struct Pair__int8__any {
    pub first: Arc<GoCell<Option<i8>>>,
    pub second: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}

impl Pair__int8__any {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.second.clone();
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for Pair__int8__any {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__int8__any {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", match self.second.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Pair__string__slice_int {
    pub first: Arc<GoCell<Option<String>>>,
    pub second: Arc<GoCell<Option<Vec<i64>>>>,
}

impl Pair__string__slice_int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for Pair__string__slice_int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__string__slice_int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.second));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Pair__int__string {
    pub first: Arc<GoCell<Option<i64>>>,
    pub second: Arc<GoCell<Option<String>>>,
}

impl Pair__int__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for Pair__int__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__int__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.second.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Failure {
    pub code: Arc<GoCell<Option<i64>>>,
}

impl Failure {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.code.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            code: __go_clone_0_0,
        }
    }
}


impl Default for Failure {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            code: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}


impl Failure {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "failure ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __selector_holder = self.code.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for Failure {}


impl Point {
    pub fn sum(&self) -> i64 {
        return { let __tmp_x = (*self.x.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*self.y.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
    }
}

pub fn double(n: Arc<GoCell<Option<i64>>>) -> i64 {
    return { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x * __tmp_y };
}

pub fn fail(code: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Failure>>> {
    Arc::new(GoCell::new(Some(Failure { code: Arc::new(GoCell::new(Some({ let __arg_holder = code.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })))
}

pub fn both() -> (i8, Arc<GoCell<Option<String>>>) {
    (7, Arc::new(GoCell::new(Some("both".to_string()))))
}

pub fn keep__int8(v: Arc<GoCell<Option<i8>>>) -> i8 {
    return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn keep__int(v: Arc<GoCell<Option<i64>>>) -> i64 {
    return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn keep__float32(v: Arc<GoCell<Option<f32>>>) -> f32 {
    return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn none__ptr__point() -> Arc<GoCell<Option<Point>>> {
    let mut v: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(None));

    v.clone()
}

pub fn none__int() -> i64 {
    let mut v: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    return (*v.lock().unwrap().as_ref().unwrap());
}

pub fn show(vs: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) {
    let mut vs = Arc::new(GoCell::new((*vs.lock().unwrap()).clone()));
    { let __range_holder = vs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for v in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{}={} ", format!("{}", __go_type_name(v.as_ref())), format!("{}", format_any(v.as_ref())));
    } }
    println!();
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut n = Arc::new(GoCell::new(Some(3i64)));
    let (mut a, mut b) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2.5))));
    let mut big = Arc::new(GoCell::new(Some({ let __shift_x = 1i64; let __shift_c = (({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })));
    let mut wide: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some({ let __shift_x = 1u64; let __shift_c = (({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })));
    let mut narrow = Arc::new(GoCell::new(Some(200 as u8)));
    let mut sum = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*narrow.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100 as u8; __tmp_x + __tmp_y })));
    let mut r = Arc::new(GoCell::new(Some(('x' as i32))));
    let mut c = Arc::new(GoCell::new(Some(('y' as u8) as u8)));
    let mut limit = Arc::new(GoCell::new(Some(40i64)));
    let mut small = Arc::new(GoCell::new(Some(SMALL)));
    let mut total = Arc::new(GoCell::new(Some(3600i64)));
    let mut third = Arc::new(GoCell::new(Some(0.3333333333333333)));
    let mut degrees = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(20.0 as f64)))))));
    let mut warmer = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(({ let __named_float = *{ let __v = (*degrees.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap(); __named_float } + 1.5))))))));
    let mut yes = Arc::new(GoCell::new(Some(true)));
    let mut no = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x == __tmp_y })));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = big.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = wide.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = narrow.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = sum.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = small.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = total.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = third.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*degrees.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*warmer.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = yes.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = no.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let (mut x, mut y) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*small.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as i8; __tmp_x - __tmp_y }))); __tuple_value });
    let (mut least, mut most) = ({ let __tuple_value = Arc::new(GoCell::new(Some(std::cmp::min((2 as i64), ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64))))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some(std::cmp::max(({ let __v = (*small.lock().unwrap().as_ref().unwrap()).clone(); __v } as i8), (1 as i8))))); __tuple_value });
    let mut shifted = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*small.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x << __tmp_y })));
    let mut part = Arc::new(GoCell::new(Some({ let __tmp_x = 1.0; let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as f32))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y })));
    let mut mixed = Arc::new(GoCell::new(Some((num::Complex::<f64>::new(0.0 as f64, 2.0 as f64) * ((*Arc::new(GoCell::new(Some(num::Complex::new(1.0 as f64, ({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as f64 as f64)))).lock().unwrap().as_ref().unwrap()))))));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = least.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = most.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = shifted.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = part.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = mixed.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(-(({ let __v = (*small.lock().unwrap().as_ref().unwrap()); __v }))) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(!({ let __v = (*narrow.lock().unwrap().as_ref().unwrap()); __v })) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let mut p = Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() })));
    let mut q = Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(3))), ..Default::default() })));
    let mut pair = Arc::new(GoCell::new(Some(Pair__int8__any { first: Arc::new(GoCell::new(Some(1 as i8))), second: Arc::new(GoCell::new(None)), ..Default::default() })));
    let mut pairs = Arc::new(GoCell::new(Some(Pair__string__slice_int { second: Arc::new(GoCell::new(Some(vec![1i64]))), ..Default::default() })));
    let mut inner = Arc::new(GoCell::new(Some({ let __selector_holder = (*pair.lock().unwrap().as_ref().unwrap()).first.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let mut held = (*pairs.lock().unwrap().as_ref().unwrap()).second.clone();
    let mut held = { let __slice_header = GoSliceHeader::go_slice_header(&held); Arc::new(GoCell::new(__slice_header)) };
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __v = (*q.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = pair.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __v = (*pairs.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = inner.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(held.clone()) as Box<dyn Any + Send + Sync>]))));
    let mut list = Arc::new(GoCell::new(Some(vec![1 as i8, 2 as i8, 3 as i8])));
    let mut empty = Arc::new(GoCell::new(Some(Vec::<String>::new())));
    let mut table = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<u16>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1))))]))));
    let mut made: Arc<GoCell<Option<Vec<Point>>>> = Arc::new(GoCell::new(Some((0..(2) as usize).map(|_| Default::default()).collect::<Vec<Point>>())));
    let mut array = Arc::new(GoCell::new(Some([1.0, 2.0])));
    let (mut first, mut middle, mut value) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = list.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({
    let __seq_holder = list.clone();
    let __seq_guard = __seq_holder.lock().unwrap();
    let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
    let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
    std::mem::drop(__seq_guard);
    let __low = (1) as usize;
    let __high = (2) as usize;
    let __max = __source_cap;
    __seq.reslice3_zeroed(__low, __high, __max)
}))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = table.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }))); __tuple_value });
    let (mut got, mut found) = { let __map = { let __map_holder = table.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&"b".to_string())) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(0))), false) } };
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = list.clone(); let __append_value = 4 as i8; let mut __appended: Vec<i8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *list.lock().unwrap() = __slice_header; };
    let mut longer = { let __append_target = empty.clone(); let __append_value = "z".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) };
    show(Arc::new(GoCell::new(Some(vec![Box::new(list.clone()) as Box<dyn Any + Send + Sync>, Box::new(empty.clone()) as Box<dyn Any + Send + Sync>, Box::new(table.clone()) as Box<dyn Any + Send + Sync>, Box::new(made.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = array.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(middle.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = value.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = got.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(found) as Box<dyn Any + Send + Sync>, Box::new(longer.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new(({ let __len = (*list.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let mut twice = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { double(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)));
    let mut add = Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<i8>>>, b: Arc<GoCell<Option<i8>>>| -> i8 {
        return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i8>>>, Arc<GoCell<Option<i8>>>) -> i8 + Send + Sync>)));
    let mut again = Arc::new(GoCell::new({ let __func_value = (*add.lock().unwrap()).clone(); __func_value }));
    let mut printer: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> { strconv::itoa(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)));
    let mut method = Arc::new(GoCell::new(Some({ let __recv = q.clone(); Arc::new(move || -> i64 { let __recv_ptr: *mut Point = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Point }; unsafe { &mut *__recv_ptr }.sum() }) as Arc<dyn Fn() -> i64 + Send + Sync> })));
    let mut expression = Arc::new(GoCell::new(Some(Arc::new(move |
        __arg0: Arc<GoCell<Option<Point>>>
    | -> i64 {
        {
            let __recv = __arg0.clone();
            let __recv_ptr: *const Point = {
                let __recv_guard = __recv.lock().unwrap();
                __recv_guard.as_ref().unwrap() as *const Point
            };
            let __result = unsafe { &*__recv_ptr }.sum();
            __result
        }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Point>>>) -> i64 + Send + Sync>)));
    println!("{} {} {} {} {} {}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = twice.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(4)))
        )
    }), format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i8>>>, Arc<GoCell<Option<i8>>>) -> i8 + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(1 as i8))),
            Arc::new(GoCell::new(Some(2 as i8)))
        )
    }), format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i8>>>, Arc<GoCell<Option<i8>>>) -> i8 + Send + Sync> = again.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(3 as i8))),
            Arc::new(GoCell::new(Some(4 as i8)))
        )
    }), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = printer.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(5)))
        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = method.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Point>>>) -> i64 + Send + Sync> = expression.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            q.clone()
        )
    }));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new((*fail(Arc::new(GoCell::new(Some(3)))).lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)));
    let mut other = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("other".to_string())))));
    let mut target: Arc<GoCell<Option<Failure>>> = Arc::new(GoCell::new(None));
    let mut matched = Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<Failure>>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<Failure>() { __as_found = Some(Arc::new(GoCell::new(Some(__as_value.clone())))); break; } } match __as_found { Some(new_val) => { target = new_val; true } None => false } })));
    let (mut number, mut bad) = strconv::atoi(Arc::new(GoCell::new(Some("x1".to_string()))));
    let (mut small8, mut word) = both();
    show(Arc::new(GoCell::new(Some(vec![{ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, { let __err_holder = other.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, { let __arg_value = Box::new({ let __selector_holder = (*target.lock().unwrap().as_ref().unwrap()).code.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = matched.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(number) as Box<dyn Any + Send + Sync>, { let __err_holder = bad.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, Box::new(small8) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = word.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let mut held2: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(5i64) as Box<dyn Any + Send + Sync>)));
    let mut r#box: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(keep__int8(Arc::new(GoCell::new(Some({ let __arg_holder = small.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))) as Box<dyn Any + Send + Sync>)));
    let (mut k, mut f) = (keep__int(Arc::new(GoCell::new(Some(9)))), keep__float32(Arc::new(GoCell::new(Some(2.0)))));
    let mut z = none__ptr__point();
    let (mut r#as, mut ok) = ({
        let val = held2.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<i64>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(0))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(0))), false)
        }
    });
    let (mut st, mut isString) = ({
        let val = held2.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { (Arc::new(GoCell::new(Some(typed_val.clone()))), true) } else { (Arc::new(GoCell::new(None::<fmt_Stringer>)), false) }
        } else {
            (Arc::new(GoCell::new(None::<fmt_Stringer>)), false)
        }
    });
    let mut sure = Arc::new(GoCell::new(Some(({
        let val = held2.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }))));
    show(Arc::new(GoCell::new(Some(vec![{ let __any_holder = held2.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = r#box.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, Box::new(k) as Box<dyn Any + Send + Sync>, Box::new(f) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __nil_result = (*z.lock().unwrap()).is_none(); __nil_result }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r#as.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(ok) as Box<dyn Any + Send + Sync>, { let __arg_value = match (*st.lock().unwrap()).as_ref() { Some(__stringer) => __stringer.__go_into_any(), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> }; __arg_value }, Box::new(isString) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = sure.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let mut ch = GoChannel::<i16>::new_buffered(2 as usize);
    { let __send_chan = &ch; let __send_value = 5; __send_chan.send(__send_value); }
    let mut send: GoChannel<i16> = ch.clone();
    let mut received = Arc::new(GoCell::new(Some(ch.recv().unwrap_or_default())));
    { let __send_chan = &send; let __send_value = 6; __send_chan.send(__send_value); }
    let (mut late, mut open) = match ch.recv() { Some(v) => (Arc::new(GoCell::new(Some(v))), Arc::new(GoCell::new(Some(true)))), None => (Arc::new(GoCell::new(Some(Default::default()))), Arc::new(GoCell::new(Some(false)))) };
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = received.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = late.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = open.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    let mut count: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut later: Arc<GoCell<Option<Point>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut grid: Arc<GoCell<Option<[[i8; 2]; 2]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| std::array::from_fn::<_, 2, _>(|_| 0)))));
    let mut count_closure_clone = count.clone(); let grid_closure_clone = grid.clone(); let later_closure_clone = later.clone(); let mut counter = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut count_closure_clone = count_closure_clone.clone();
        { let mut guard = count_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let __target = (*later_closure_clone.lock().unwrap().as_ref().unwrap()).x.clone(); let __rhs = (*count_closure_clone.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let __outer_idx = (1) as usize; let __idx = (0) as usize; let mut __seq_guard = grid_closure_clone.lock().unwrap(); let __seq = &mut __seq_guard.as_mut().unwrap()[__outer_idx]; __seq[__idx] = __seq[__idx] + 1; }
        return { let __v = (*count_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    let mut one = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = counter.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let (mut two, mut three) = ({ let __tuple_value = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = counter.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; __tuple_value }, { let __tuple_value = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = counter.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; __tuple_value });
    show(Arc::new(GoCell::new(Some(vec![Box::new(one) as Box<dyn Any + Send + Sync>, Box::new(two) as Box<dyn Any + Send + Sync>, Box::new(three) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = count.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = later.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = grid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    {
    let _ts_subject = r#box.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<i8>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i8>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        let mut w = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as i8; __tmp_x + __tmp_y })));;
        show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = w.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Failure>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<strconv::number::NumError>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let v = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        show(Arc::new(GoCell::new(Some(vec![{ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }]))));;
    }
    }
    let (__tmp_0, mut m) = (Arc::new(GoCell::new(Some(10i64))), { let __tuple_value = { let __owned = n.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }; __tuple_value }); let __moved_tmp_0 = { let mut __guard = __tmp_0.lock().unwrap(); __guard.take() }; *n.lock().unwrap() = __moved_tmp_0;;
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = m.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    pointed();
    pointed_vars();
    plain_vars();
    pointed_alone();
}

pub fn pointed() {
    let (mut n, mut s, mut f, mut r, mut y, mut z, mut c, mut t, mut l, mut m, mut k, mut a, mut e, mut p, mut g, mut i, mut q, mut u) = (Arc::new(GoCell::new(Some(4i64))), Arc::new(GoCell::new(Some("x".to_string()))), Arc::new(GoCell::new(Some(2.5))), Arc::new(GoCell::new(Some(('r' as i32)))), Arc::new(GoCell::new(Some(8i64))), Arc::new(GoCell::new(Some(num::Complex::<f64>::new(0.0 as f64, 2.0 as f64)))), Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(3.0 as f64))))))), Arc::new(GoCell::new(Some(SMALL))), Arc::new(GoCell::new(Some(Vec::<i64>::new()))), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(1i64))))])))), Arc::new(GoCell::new(Some(vec![0i8; (1) as usize]))), Arc::new(GoCell::new(Some([1i64, 2i64]))), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), Arc::new(GoCell::new(None::<Point>)), none__int(), Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>))).clone(), Arc::new(GoCell::new(Some(Pair__int__string { first: Arc::new(GoCell::new(Some(1))), second: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { double(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))));
    let mut pointers = Arc::new(GoCell::new(Some(vec![Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(s.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(f.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(r.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(y.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(z.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(c.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(t.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(l.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(a.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(e.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(p.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(g.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(i.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(q.clone().clone()) as Box<dyn Any + Send + Sync>])));
    { let __range_holder = pointers.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for v in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{} ", __go_type_name(v.as_ref()));
    } }
    let mut n_closure_clone = n.clone(); let mut u_closure_clone = u.clone(); let mut bump = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut n_closure_clone = n_closure_clone.clone();
        let mut u_closure_clone = u_closure_clone.clone();
        { let mut guard = n_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        *u_closure_clone.lock().unwrap() = None;
        return { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = bump.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", { let __nil_result = (*u.lock().unwrap()).is_none(); __nil_result }));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = f.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = z.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(l.clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __err_holder = e.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, Box::new(p.clone()) as Box<dyn Any + Send + Sync>, Box::new(g) as Box<dyn Any + Send + Sync>, { let __any_holder = i.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __arg_value = Box::new({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*l.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*k.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({
    let __tmp_x = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    __tmp_x + __tmp_y
}) as Box<dyn Any + Send + Sync>; __arg_value }]))));
}

pub fn pointed_vars() {
    let mut n = Arc::new(GoCell::new(Some(4i64)));let mut s = Arc::new(GoCell::new(Some("x".to_string())));let mut f = Arc::new(GoCell::new(Some(2.5)));let mut r = Arc::new(GoCell::new(Some(('r' as i32))));let mut y = Arc::new(GoCell::new(Some(8i64)));let mut z = Arc::new(GoCell::new(Some(num::Complex::<f64>::new(0.0 as f64, 2.0 as f64))));let mut c = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(3.0 as f64)))))));let mut t = Arc::new(GoCell::new(Some(SMALL)));let mut l = Arc::new(GoCell::new(Some(Vec::<i64>::new())));let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));let mut k = Arc::new(GoCell::new(Some(vec![0i8; (1) as usize])));let mut a = Arc::new(GoCell::new(Some([1i64, 2i64])));let mut e = Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>));let mut p = Arc::new(GoCell::new(None::<Point>));let mut g = none__int();let mut i = Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>)));let mut q = Arc::new(GoCell::new(Some(Pair__int__string { first: Arc::new(GoCell::new(Some(1))), second: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })));let mut u = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { double(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)));
    let mut pointers = Arc::new(GoCell::new(Some(vec![Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(s.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(f.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(r.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(y.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(z.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(c.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(t.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(l.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(a.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(e.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(p.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(g.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(i.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(q.clone().clone()) as Box<dyn Any + Send + Sync>])));
    { let __range_holder = pointers.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for v in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{} ", __go_type_name(v.as_ref()));
    } }
    let mut n_closure_clone = n.clone(); let mut u_closure_clone = u.clone(); let mut bump = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut n_closure_clone = n_closure_clone.clone();
        let mut u_closure_clone = u_closure_clone.clone();
        { let mut guard = n_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        *u_closure_clone.lock().unwrap() = None;
        return { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = bump.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", { let __nil_result = (*u.lock().unwrap()).is_none(); __nil_result }));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = f.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = z.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(l.clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __err_holder = e.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, Box::new(p.clone()) as Box<dyn Any + Send + Sync>, Box::new(g) as Box<dyn Any + Send + Sync>, { let __any_holder = i.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __arg_value = Box::new({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*l.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*k.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({
    let __tmp_x = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    __tmp_x + __tmp_y
}) as Box<dyn Any + Send + Sync>; __arg_value }]))));
}

pub fn plain_vars() {
    let mut n = Arc::new(GoCell::new(Some(4i64)));let mut s = Arc::new(GoCell::new(Some("x".to_string())));let mut f = Arc::new(GoCell::new(Some(2.5)));let mut r = Arc::new(GoCell::new(Some(('r' as i32))));let mut y = Arc::new(GoCell::new(Some(8i64)));let mut z = Arc::new(GoCell::new(Some(num::Complex::<f64>::new(0.0 as f64, 2.0 as f64))));let mut c = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(3.0 as f64)))))));let mut t = Arc::new(GoCell::new(Some(SMALL)));let mut l = Arc::new(GoCell::new(Some(Vec::<i64>::new())));let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));let mut k = Arc::new(GoCell::new(Some(vec![0i8; (1) as usize])));let mut a = Arc::new(GoCell::new(Some([1i64, 2i64])));let mut e = Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>));let mut p = Arc::new(GoCell::new(None::<Point>));let mut g = none__int();let mut i = Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>)));let mut q = Arc::new(GoCell::new(Some(Pair__int__string { first: Arc::new(GoCell::new(Some(1))), second: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })));let mut u = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { double(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)));
    println!("{}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = u.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(2)))
        )
    }));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = f.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = z.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(l.clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __err_holder = e.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, Box::new(p.clone()) as Box<dyn Any + Send + Sync>, Box::new(g) as Box<dyn Any + Send + Sync>, { let __any_holder = i.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __arg_value = Box::new({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*l.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*k.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({
    let __tmp_x = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    __tmp_x + __tmp_y
}) as Box<dyn Any + Send + Sync>; __arg_value }]))));
}

pub fn pointed_alone() {
    let mut n = Arc::new(GoCell::new(Some(4i64)));
    let mut s = Arc::new(GoCell::new(Some("x".to_string())));
    let mut f = Arc::new(GoCell::new(Some(2.5)));
    let mut r = Arc::new(GoCell::new(Some(('r' as i32))));
    let mut y = Arc::new(GoCell::new(Some(8i64)));
    let mut z = Arc::new(GoCell::new(Some(num::Complex::<f64>::new(0.0 as f64, 2.0 as f64))));
    let mut c = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(3.0 as f64)))))));
    let mut t = Arc::new(GoCell::new(Some(SMALL)));
    let mut l = Arc::new(GoCell::new(Some(Vec::<i64>::new())));
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
    let mut k = Arc::new(GoCell::new(Some(vec![0i8; (1) as usize])));
    let mut a = Arc::new(GoCell::new(Some([1i64, 2i64])));
    let mut e = Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>));
    let mut p = Arc::new(GoCell::new(None::<Point>));
    let mut g = none__int();
    let mut i = Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>)));
    let mut q = Arc::new(GoCell::new(Some(Pair__int__string { first: Arc::new(GoCell::new(Some(1))), second: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })));
    let mut u = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { double(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)));
    let mut pointers = Arc::new(GoCell::new(Some(vec![Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(s.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(f.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(r.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(y.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(z.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(c.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(t.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(l.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(a.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(e.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(p.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(g.clone()))).clone()) as Box<dyn Any + Send + Sync>, Box::new(i.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(q.clone().clone()) as Box<dyn Any + Send + Sync>])));
    { let __range_holder = pointers.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for v in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{} ", __go_type_name(v.as_ref()));
    } }
    let mut n_closure_clone = n.clone(); let mut u_closure_clone = u.clone(); let mut bump = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut n_closure_clone = n_closure_clone.clone();
        let mut u_closure_clone = u_closure_clone.clone();
        { let mut guard = n_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        *u_closure_clone.lock().unwrap() = None;
        return { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = bump.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", { let __nil_result = (*u.lock().unwrap()).is_none(); __nil_result }));
    show(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = f.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = z.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, Box::new(l.clone()) as Box<dyn Any + Send + Sync>, Box::new(m.clone()) as Box<dyn Any + Send + Sync>, Box::new(k.clone()) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __err_holder = e.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<Failure>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } }, Box::new(p.clone()) as Box<dyn Any + Send + Sync>, Box::new(g) as Box<dyn Any + Send + Sync>, { let __any_holder = i.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __arg_value = Box::new({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*l.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new(({ let __len = (*k.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({
    let __tmp_x = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    __tmp_x + __tmp_y
}) as Box<dyn Any + Send + Sync>; __arg_value }]))));
}

impl GoValueClone for Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__int8__any {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__string__slice_int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__int__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Failure {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
