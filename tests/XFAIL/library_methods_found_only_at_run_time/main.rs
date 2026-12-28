#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<time::r#mod::Time>() {
        format!("{}", v)
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

// Prints a value held inside the one being printed. Nothing this program
// puts in an interface prints differently there.
fn format_any_nested(value: &(dyn Any + Send + Sync)) -> String {
    format_any(value)
}

fn go_any_eq(left: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, right: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    if Arc::ptr_eq(left, right) {
        let guard = left.lock().unwrap();
        return match guard.as_ref() {
            None => true,
            Some(value) => go_any_values_eq(value.as_ref(), value.as_ref()),
        };
    }
    let left_guard = left.lock().unwrap();
    let right_guard = right.lock().unwrap();
    match (left_guard.as_ref(), right_guard.as_ref()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(left), Some(right)) => go_any_values_eq(left.as_ref(), right.as_ref()),
    }
}

fn go_any_values_eq(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> bool {
    if left.type_id() != right.type_id() {
        return false;
    }
    if let Some(v) = left.downcast_ref::<i32>() { return right.downcast_ref::<i32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i64>() { return right.downcast_ref::<i64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i8>() { return right.downcast_ref::<i8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i16>() { return right.downcast_ref::<i16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u32>() { return right.downcast_ref::<u32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u64>() { return right.downcast_ref::<u64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u8>() { return right.downcast_ref::<u8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u16>() { return right.downcast_ref::<u16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<usize>() { return right.downcast_ref::<usize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<isize>() { return right.downcast_ref::<isize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f64>() { return right.downcast_ref::<f64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f32>() { return right.downcast_ref::<f32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<String>() { return right.downcast_ref::<String>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<&str>() { return right.downcast_ref::<&str>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<bool>() { return right.downcast_ref::<bool>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<char>() { return right.downcast_ref::<char>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>() { return right.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<netip_Addr>() { return right.downcast_ref::<netip_Addr>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<time::r#mod::Time>() { return right.downcast_ref::<time::r#mod::Time>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(__go_eq) = go_registered_any_eq(left, right) { return __go_eq; }
    panic!("interface comparison with uncomparable dynamic type")
}

struct GoAnyEqProbe<'a, T>(&'a T, &'a T);

trait GoAnyEqByPartialEq {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T: PartialEq> GoAnyEqByPartialEq for GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { self.0 == self.1 }
}

#[allow(dead_code)]
trait GoAnyEqUncomparable {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T> GoAnyEqUncomparable for &GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { panic!("interface comparison with uncomparable dynamic type") }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<netip_Addr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<time::r#mod::Time>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    go_clone_registered_any(value)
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

fn __go_type_name(val: &(dyn Any + Send + Sync)) -> &'static str {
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
    if val.is::<Arc<GoCell<Option<net_url::r#mod::URL>>>>() { return "*url.URL" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<netip_Addr>() { return "netip.Addr" }
    if val.is::<time::r#mod::Time>() { return "time.Time" }
    if let Some(__go_name) = go_registered_any_type_name(val) { return __go_name }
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
        if let Some(__v) = e.downcast_ref::<net_url::r#mod::Error>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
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
        if let Some(__v) = e.downcast_ref::<net_url::r#mod::Error>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// A filesystem sentinel of the stub crate (fs.ErrNotExist, ErrExist,
// ErrPermission, and os's names for them): an I/O error of its kind with no
// OS code and Go's text, or none.
fn go_native_error_is_sentinel(e: &std::io::Error) -> bool {
    if e.raw_os_error().is_some() {
        return false;
    }
    let text = match e.kind() {
        std::io::ErrorKind::NotFound => "file does not exist",
        std::io::ErrorKind::AlreadyExists => "file already exists",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        _ => return false,
    };
    e.get_ref().map_or(true, |inner| inner.to_string() == text)
}

// Go compares syscall.Errno values by their numeric code. Its Is method
// additionally recognizes the filesystem sentinel of its kind when it is
// the target.
fn go_native_error_is(err: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    let (Some(err), Some(target)) = (
        err.downcast_ref::<std::io::Error>(),
        target.downcast_ref::<std::io::Error>(),
    ) else { return false; };
    if let Some(target_code) = target.raw_os_error() {
        return err.raw_os_error() == Some(target_code);
    }
    go_native_error_is_sentinel(target) && err.kind() == target.kind()
        && (err.raw_os_error().is_some() || go_native_error_is_sentinel(err))
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target) || go_native_error_is(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<math_big::float::ErrNaN>(), target.downcast_ref::<math_big::float::ErrNaN>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::EscapeError>(), target.downcast_ref::<net_url::r#mod::EscapeError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::InvalidHostError>(), target.downcast_ref::<net_url::r#mod::InvalidHostError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<time::zoneinfo_read::fileSizeError>(), target.downcast_ref::<time::zoneinfo_read::fileSizeError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::Error>(), target.downcast_ref::<net_url::r#mod::Error>()) { return Arc::ptr_eq(&__a.op, &__b.op); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<time::format::ParseError>(), target.downcast_ref::<time::format::ParseError>()) { return Arc::ptr_eq(&__a.layout, &__b.layout); }
    false
}

#[derive(Debug, Clone, Default)]
struct GoReflectStructTag {
    raw: Arc<GoCell<Option<String>>>,
}

impl GoReflectStructTag {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let raw = (*self.raw.lock().unwrap().as_ref().unwrap()).clone();
        let key = (*key.lock().unwrap().as_ref().unwrap()).clone();
        Arc::new(GoCell::new(Some(go_reflect_tag_get(&raw, &key))))
    }
}

#[derive(Debug, Clone, Default)]
struct GoReflectField {
    name: Arc<GoCell<Option<String>>>,
    tag: Arc<GoCell<Option<GoReflectStructTag>>>,
}

#[derive(Debug, Clone, Default)]
struct GoReflectType {
    name: Arc<GoCell<Option<String>>>,
    kind: Arc<GoCell<Option<reflect_Kind>>>,
    elem: Arc<GoCell<Option<Box<GoReflectType>>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectField>>>>,
}

impl std::fmt::Display for GoReflectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for GoReflectType {
    fn eq(&self, other: &Self) -> bool {
        *self.name.lock().unwrap() == *other.name.lock().unwrap() &&
            *self.kind.lock().unwrap() == *other.kind.lock().unwrap()
    }
}

impl Eq for GoReflectType {}

impl GoReflectType {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some((*self.name.lock().unwrap().as_ref().unwrap()).clone())))
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.kind.clone()
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        let elem_guard = self.elem.lock().unwrap();
        let elem = elem_guard.as_ref().expect("reflect.Type.Elem requires an element type").as_ref().clone();
        Arc::new(GoCell::new(Some(elem)))
    }

    fn num_field(&self) -> i64 {
        self.fields.lock().unwrap().as_ref().unwrap().len() as i64
    }

    fn field(&self, index: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<GoReflectField>>> {
        let index = *index.lock().unwrap().as_ref().unwrap() as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }
}

type GoReflectBoolGetter = Box<dyn Fn() -> bool + Send + Sync>;
type GoReflectBoolSetter = Box<dyn FnMut(Arc<GoCell<Option<bool>>>) -> () + Send + Sync>;

#[derive(Clone)]
struct GoReflectValue {
    typ: Arc<GoCell<Option<GoReflectType>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectValue>>>>,
    bool_getter: Arc<GoCell<Option<GoReflectBoolGetter>>>,
    bool_setter: Arc<GoCell<Option<GoReflectBoolSetter>>>,
    unsupported: Option<&'static str>,
}

impl GoReflectValue {
    fn panic_if_unsupported(&self, op: &str) {
        if let Some(message) = self.unsupported {
            panic!("{}: {}", op, message);
        }
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Elem");
        Arc::new(GoCell::new(Some(self.clone())))
    }

    fn r#type(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        self.panic_if_unsupported("reflect.Value.Type");
        self.typ.clone()
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.panic_if_unsupported("reflect.Value.Kind");
        self.typ.lock().unwrap().as_ref().unwrap().kind()
    }

    fn field(&self, index: i64) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Field");
        let index = index as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }

    fn set<T>(&self, _value: T) {
        self.panic_if_unsupported("reflect.Value.Set");
        panic!("reflect.Value.Set requires typed lowering")
    }

    fn set_bool(&mut self, value: Arc<GoCell<Option<bool>>>) {
        self.panic_if_unsupported("reflect.Value.SetBool");
        let mut setter_guard = self.bool_setter.lock().unwrap();
        let setter = setter_guard.as_mut().expect("reflect.Value.SetBool requires a settable bool field");
        setter(value);
    }

    fn bool(&self) -> bool {
        self.panic_if_unsupported("reflect.Value.Bool");
        let getter_guard = self.bool_getter.lock().unwrap();
        let getter = getter_guard.as_ref().expect("reflect.Value.Bool requires a bool field");
        getter()
    }
}

fn go_reflect_tag_get(raw: &str, key: &str) -> String {
    let prefix = format!("{}:\"", key);
    let Some(start) = raw.find(&prefix) else {
        return String::new();
    };
    let rest = &raw[start + prefix.len()..];
    let mut value = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            value.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            break;
        } else {
            value.push(ch);
        }
    }
    value
}

pub trait Named: std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool;
    fn hostname(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Named + Send + Sync> {
    fn clone(&self) -> Self {
        Named::__go_clone_box_named(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct wrapped {
    pub u_r_l: Arc<GoCell<Option<net_url::r#mod::URL>>>,
    pub read_writer: Arc<GoCell<Option<bufio::r#mod::ReadWriter>>>,
}

impl wrapped {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.u_r_l.clone();
        let __go_clone_1_0 = self.read_writer.clone();
        Self {
            u_r_l: __go_clone_0_0,
            read_writer: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for wrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for wrapped {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.u_r_l.lock().unwrap().is_some(); let __right_some = other.u_r_l.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.u_r_l, &other.u_r_l)) }
                && { let __left_some = self.read_writer.lock().unwrap().is_some(); let __right_some = other.read_writer.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.read_writer, &other.read_writer)) }
        )
    }
}

impl Eq for wrapped {}

impl PartialOrd for wrapped {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for wrapped {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left_some = self.u_r_l.lock().unwrap().is_some();
            let __right_some = other.u_r_l.lock().unwrap().is_some();
            let __ord = match (__left_some, __right_some) {
                (false, false) => std::cmp::Ordering::Equal,
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => (Arc::as_ptr(&self.u_r_l) as usize).cmp(&(Arc::as_ptr(&other.u_r_l) as usize)),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left_some = self.read_writer.lock().unwrap().is_some();
            let __right_some = other.read_writer.lock().unwrap().is_some();
            let __ord = match (__left_some, __right_some) {
                (false, false) => std::cmp::Ordering::Equal,
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => (Arc::as_ptr(&self.read_writer) as usize).cmp(&(Arc::as_ptr(&other.read_writer) as usize)),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone, Default)]
pub struct ih(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for ih {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub type sl = Arc<GoCell<Option<slog_Level>>>;


#[derive(Clone)]
pub struct level {
    pub sl: sl,
}

impl level {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.sl.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            sl: __go_clone_0_0,
        }
    }
}


impl Default for level {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(slog_Level(0))));
        Self {
            sl: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for level {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for level {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.sl.lock().unwrap().as_ref().cloned() }; let __right = { other.sl.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for level {}

impl PartialOrd for level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.sl.lock().unwrap().as_ref().cloned() };
            let __right = { other.sl.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone, Default)]
pub struct s3 {
}

impl s3 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for s3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for s3 {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl Eq for s3 {}

impl PartialOrd for s3 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for s3 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn port(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

impl ih {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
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
    }

    pub fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        { let new_val = { let __base = self.0.clone(); let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push(({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    })); Arc::new(GoCell::new(Some(ih(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; *self = new_val.lock().unwrap().take().unwrap_or_default(); };
    }

    pub fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let mut o = Arc::new(GoCell::new(Some((*self).clone())));
        let mut v = Arc::new(GoCell::new(Some({ let __seq_holder = { let __named_slice = o.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __tmp_x = ({ let __slice_holder = { let __named_slice = o.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })));
        { let new_val = ih(Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = o.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = 0; let __high = ({ let __tmp_x = ({ let __slice_holder = { let __named_slice = o.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })))); *self = new_val; };
        return Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>)));
    }
}

impl sort::r#mod::Interface for ih {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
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
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ih>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct ihPtr(pub Arc<GoCell<Option<ih>>>);

impl std::fmt::Display for ihPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl container_heap::r#mod::Interface for ihPtr {
    fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let __recv_ptr: *mut ih = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut ih };
        let __recv = unsafe { &mut *__recv_ptr };
        ih::pop(__recv)
    }
    fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        let __recv_ptr: *mut ih = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut ih };
        let __recv = unsafe { &mut *__recv_ptr };
        ih::push(__recv, x)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn container_heap::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn container_heap::r#mod::Interface + Send + Sync>
    }
    fn __go_eq_interface(&self, other: &(dyn container_heap::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ihPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for ihPtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const ih = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ih };
        let __recv = unsafe { &*__recv_ptr };
        ih::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const ih = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ih };
        let __recv = unsafe { &*__recv_ptr };
        ih::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const ih = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ih };
        let __recv = unsafe { &*__recv_ptr };
        ih::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ihPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl s3 {
    pub fn seq(&self) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>> {
        slices::values(Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64]))))
    }
}

impl level {
    pub fn append_text<T0: 'static>(&self, _arg0: T0) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.append_text(_arg0)
    }

    pub fn level(&self) -> Arc<GoCell<Option<slog_Level>>> {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.level()
    }

    pub fn marshal_j_s_o_n(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.marshal_j_s_o_n()
    }

    pub fn marshal_text(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.marshal_text()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.string()
    }

    pub fn unmarshal_j_s_o_n<T0: 'static>(&self, _arg0: T0) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unmarshal_j_s_o_n(_arg0)
    }

    pub fn unmarshal_text<T0: 'static>(&self, _arg0: T0) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.sl.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unmarshal_text(_arg0)
    }
}

impl wrapped {
    pub fn append_binary(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.append_binary(_arg0)
    }

    pub fn available(&self) -> i64 {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available()
    }

    pub fn available_buffer(&self) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available_buffer()
    }

    pub fn clone_(&self) -> Arc<GoCell<Option<net_url::r#mod::URL>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.clone_()
    }

    pub fn discard(&self, _arg0: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.discard(_arg0)
    }

    pub fn escaped_fragment(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.escaped_fragment()
    }

    pub fn escaped_path(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.escaped_path()
    }

    pub fn flush(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.flush()
    }

    pub fn hostname(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.hostname()
    }

    pub fn is_abs(&self) -> bool {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.is_abs()
    }

    pub fn join_path(&self, _arg0: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<net_url::r#mod::URL>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.join_path(_arg0)
    }

    pub fn marshal_binary(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.marshal_binary()
    }

    pub fn parse(&self, _arg0: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<net_url::r#mod::URL>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.parse(_arg0)
    }

    pub fn peek(&self, _arg0: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.peek(_arg0)
    }

    pub fn port(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.port()
    }

    pub fn query(&self) -> Arc<GoCell<Option<net_url::r#mod::Values>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.query()
    }

    pub fn read(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read(_arg0)
    }

    pub fn read_byte(&self) -> (u8, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_byte()
    }

    pub fn read_bytes(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_bytes(_arg0)
    }

    pub fn read_from(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_from(_arg0)
    }

    pub fn read_line(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, bool, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_line()
    }

    pub fn read_rune(&self) -> (i32, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_rune()
    }

    pub fn read_slice(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_slice(_arg0)
    }

    pub fn read_string(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_string(_arg0)
    }

    pub fn redacted(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.redacted()
    }

    pub fn request_u_r_i(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.request_u_r_i()
    }

    pub fn resolve_reference(&self, _arg0: Arc<GoCell<Option<net_url::r#mod::URL>>>) -> Arc<GoCell<Option<net_url::r#mod::URL>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.resolve_reference(_arg0)
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn unmarshal_binary(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.u_r_l.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unmarshal_binary(_arg0)
    }

    pub fn unread_byte(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_byte()
    }

    pub fn unread_rune(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_rune()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }

    pub fn write_to(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.read_writer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_to(_arg0)
    }
}

impl AnonymousInterface1 for wrapped {
    fn port(&self) -> Arc<GoCell<Option<String>>> {
        wrapped::port(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct wrappedPtr(pub Arc<GoCell<Option<wrapped>>>);

impl std::fmt::Display for wrappedPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", format!("{}", __v)), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for wrappedPtr {
    fn port(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const wrapped = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const wrapped };
        let __recv = unsafe { &*__recv_ptr };
        wrapped::port(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Named for wrapped {
    fn hostname(&self) -> Arc<GoCell<Option<String>>> {
        wrapped::hostname(self)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl Named for wrappedPtr {
    fn hostname(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const wrapped = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const wrapped };
        let __recv = unsafe { &*__recv_ptr };
        wrapped::hostname(__recv)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::ByteReader for wrapped {
    fn read_byte(&mut self) -> (u8, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::read_byte(self)
    }
    fn __go_clone_box_byte_reader(&self) -> Box<dyn io::r#mod::ByteReader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteReader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_byte_reader(&self, other: &(dyn io::r#mod::ByteReader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::ByteScanner for wrapped {
    fn unread_byte(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        wrapped::unread_byte(self)
    }
    fn __go_clone_box_byte_scanner(&self) -> Box<dyn io::r#mod::ByteScanner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteScanner + Send + Sync>
    }
    fn __go_eq_byte_scanner(&self, other: &(dyn io::r#mod::ByteScanner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::ByteWriter for wrapped {
    fn write_byte(&mut self, c: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        wrapped::write_byte(self, c)
    }
    fn __go_clone_box_byte_writer(&self) -> Box<dyn io::r#mod::ByteWriter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteWriter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_byte_writer(&self, other: &(dyn io::r#mod::ByteWriter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::Reader for wrapped {
    fn read(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::read(self, p)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn io::r#mod::Reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn io::r#mod::Reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::ReaderFrom for wrapped {
    fn read_from(&mut self, r: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::read_from(self, r)
    }
    fn __go_clone_box_reader_from(&self) -> Box<dyn io::r#mod::ReaderFrom + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ReaderFrom + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader_from(&self, other: &(dyn io::r#mod::ReaderFrom + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::RuneReader for wrapped {
    fn read_rune(&mut self) -> (i32, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::read_rune(self)
    }
    fn __go_clone_box_rune_reader(&self) -> Box<dyn io::r#mod::RuneReader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::RuneReader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_rune_reader(&self, other: &(dyn io::r#mod::RuneReader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::StringWriter for wrapped {
    fn write_string(&mut self, s: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::write_string(self, s)
    }
    fn __go_clone_box_string_writer(&self) -> Box<dyn io::r#mod::StringWriter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::StringWriter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_string_writer(&self, other: &(dyn io::r#mod::StringWriter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::Writer for wrapped {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::write(self, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::WriterTo for wrapped {
    fn write_to(&mut self, w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        wrapped::write_to(self, w)
    }
    fn __go_clone_box_writer_to(&self) -> Box<dyn io::r#mod::WriterTo + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::WriterTo + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_writer_to(&self, other: &(dyn io::r#mod::WriterTo + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrapped>() {
            self == __other
        } else {
            false
        }
    }
}

impl io::r#mod::ByteReader for wrappedPtr {
    fn read_byte(&mut self) -> (u8, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::read_byte(__recv)
    }
    fn __go_clone_box_byte_reader(&self) -> Box<dyn io::r#mod::ByteReader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteReader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_byte_reader(&self, other: &(dyn io::r#mod::ByteReader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::ByteScanner for wrappedPtr {
    fn unread_byte(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::unread_byte(__recv)
    }
    fn __go_clone_box_byte_scanner(&self) -> Box<dyn io::r#mod::ByteScanner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteScanner + Send + Sync>
    }
    fn __go_eq_byte_scanner(&self, other: &(dyn io::r#mod::ByteScanner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::ByteWriter for wrappedPtr {
    fn write_byte(&mut self, c: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::write_byte(__recv, c)
    }
    fn __go_clone_box_byte_writer(&self) -> Box<dyn io::r#mod::ByteWriter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ByteWriter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_byte_writer(&self, other: &(dyn io::r#mod::ByteWriter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::Reader for wrappedPtr {
    fn read(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::read(__recv, p)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn io::r#mod::Reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_reader(&self, other: &(dyn io::r#mod::Reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::ReaderFrom for wrappedPtr {
    fn read_from(&mut self, r: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::read_from(__recv, r)
    }
    fn __go_clone_box_reader_from(&self) -> Box<dyn io::r#mod::ReaderFrom + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::ReaderFrom + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_reader_from(&self, other: &(dyn io::r#mod::ReaderFrom + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::RuneReader for wrappedPtr {
    fn read_rune(&mut self) -> (i32, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::read_rune(__recv)
    }
    fn __go_clone_box_rune_reader(&self) -> Box<dyn io::r#mod::RuneReader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::RuneReader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_rune_reader(&self, other: &(dyn io::r#mod::RuneReader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::StringWriter for wrappedPtr {
    fn write_string(&mut self, s: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::write_string(__recv, s)
    }
    fn __go_clone_box_string_writer(&self) -> Box<dyn io::r#mod::StringWriter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::StringWriter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_string_writer(&self, other: &(dyn io::r#mod::StringWriter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::Writer for wrappedPtr {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::write(__recv, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::WriterTo for wrappedPtr {
    fn write_to(&mut self, w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut wrapped = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut wrapped };
        let __recv = unsafe { &mut *__recv_ptr };
        wrapped::write_to(__recv, w)
    }
    fn __go_clone_box_writer_to(&self) -> Box<dyn io::r#mod::WriterTo + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::WriterTo + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_writer_to(&self, other: &(dyn io::r#mod::WriterTo + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<wrappedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for net_url::r#mod::URL {
    fn port(&self) -> Arc<GoCell<Option<String>>> {
        <net_url::r#mod::URL>::port(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<net_url::r#mod::URL>() {
            false
        } else {
            false
        }
    }
}

impl Named for net_url::r#mod::URL {
    fn hostname(&self) -> Arc<GoCell<Option<String>>> {
        <net_url::r#mod::URL>::hostname(self)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<net_url::r#mod::URL>() {
            false
        } else {
            false
        }
    }
}

pub fn use__s3(t: Arc<GoCell<Option<s3>>>) -> i64 {
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut __rf_done_22: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_22_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
    let mut n_closure_clone = n.clone(); { let __f_holder = { let __recv = t.clone(); let __recv_ptr: *const s3 = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const s3 }; let __result = unsafe { &*__recv_ptr }.seq(); __result }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_22_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut n_closure_clone = n_closure_clone.clone();
        let mut v = { let __owned = __rf_param_22_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __rhs = (*v.lock().unwrap().as_ref().unwrap()); let mut guard = n_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_22.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __seq = { let __seq_holder = __rf_result_22_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
    }
    return (*n.lock().unwrap().as_ref().unwrap());
}

fn main() {
    go_install_panic_exit();
    ::bufio::__go_init_all();
    ::bytes::__go_init_all();
    ::container_heap::__go_init_all();
    ::flag::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_big::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand::__go_init_all();
    ::net_url::__go_init_all();
    ::path::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::text_tabwriter::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let (mut u, _) = net_url::parse(Arc::new(GoCell::new(Some("https://a.b:80/x?q=1".to_string()))));
    let mut x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<net_url::r#mod::URL>>>>("*url.URL", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(u.clone()) as Box<dyn Any + Send + Sync> })));
    {
        let (mut n, mut ok) = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<net_url::r#mod::URL>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Named + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<wrapped>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Named + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<wrappedPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Named + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(wrappedPtr(typed_val.clone())) as Box<dyn Named + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Named + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Named + Send + Sync>>)), false)
        }
    });;
        if ok {
            println!("{}", format!("{}", (*{ let __recv = (*n.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.hostname(); __result }.lock().unwrap().as_ref().unwrap())));;
        }
    }
    {
        let (mut n, mut ok) = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<net_url::r#mod::URL>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<wrapped>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<wrappedPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(wrappedPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    });;
        if ok {
            println!("{}", format!("{}", (*{ let __recv = (*n.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.port(); __result }.lock().unwrap().as_ref().unwrap())));;
        }
    }
    { let new_val = Box::new({ let __v = netip::must_parse_addr("1.2.3.4".to_string()); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; *x.lock().unwrap() = Some(new_val); };
    {
        let (mut m, mut ok) = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<encoding_BinaryMarshaler>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<encoding_BinaryMarshaler>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<encoding_BinaryMarshaler>)), false)
        }
    });;
        if ok {
            let (mut b, _) = (*m.lock().unwrap().as_ref().unwrap()).marshal_binary();
let mut b = { let __slice_header = GoSliceHeader::go_slice_header(&b); Arc::new(GoCell::new(__slice_header)) };;
            println!("{}", format!("{}", format_slice(&b)));;
        }
    }
    let (_, mut ok) = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
            Arc::new(GoCell::new(Some("Is4In6".to_string()))),
        );
        __result
    };
    println!("{} {} {}", format!("{}", ok), format!("{}", {
        let __recv = reflect::type_for::<math_big::int::Int>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
        __result
    }), format!("{}", {
        let __recv = reflect::type_for::<math_big::int::Int>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
        __result
    }));
    let mut w = Arc::new(GoCell::new(Some(wrapped { u_r_l: u.clone(), read_writer: Default::default(), ..Default::default() })));
    println!("{} {}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.wrapped".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("URL".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("ReadWriter".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
        __result
    }), format!("{}", format_map_nil(&{ let __named_map = { let __recv = w.clone(); let __recv_ptr: *const wrapped = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const wrapped }; let __result = unsafe { &*__recv_ptr }.query(); __result }.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }, "[]")));
    let mut st = reflect::struct_of(Arc::new(GoCell::new(Some(vec![reflect_StructField { name: Arc::new(GoCell::new(Some("Time".to_string()))), r#type: reflect::type_for::<time::r#mod::Time>(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }]))));
    println!("{} {}", format!("{}", match st.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", (*st.lock().unwrap().as_ref().unwrap()).num_method()));
    let mut h = Arc::new(GoCell::new(Some(ih(Arc::new(GoCell::new(Some(vec![3i64, 1i64, 2i64])))))));
    container_heap::init(Arc::new(GoCell::new(Some(Box::new(ihPtr(h.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))));
    println!("{}", format!("{}", { let __text = match (container_heap::pop(Arc::new(GoCell::new(Some(Box::new(ihPtr(h.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    {
        let __recv = template::must({
            let __recv = template::new("t".to_string());
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
                "{{.Host}} {{.Port}} {{.JoinPath \"y\"}} {{len .Query}} <{{.}}>\n".to_string(),
            );
            __result
        });
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).execute(
            { let __go_arg = os::Stdout().clone(); __go_arg },
            u.clone(),
        );
        __result
    };
    let mut buf: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
    gob::register(time::r#mod::Time { ..Default::default() });
    {
        let __recv = gob::new_encoder(buf.clone());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).encode(
            AnonymousStruct1 { a: Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<time::r#mod::Time>("time.Time", |__value| { let __typed = __value.downcast_ref::<time::r#mod::Time>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<time::r#mod::Time>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<time::r#mod::Time>().expect("registered interface equality type mismatch"); __right.downcast_ref::<time::r#mod::Time>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __v = {
                let __recv = time::unix(Arc::new(GoCell::new(Some(5 as i64))), Arc::new(GoCell::new(Some(0 as i64))));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).u_t_c();
                __result
            }; let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync> }))) },
        );
        __result
    };
    let mut back: Arc<GoCell<Option<AnonymousStruct1>>> = Arc::new(GoCell::new(Some(Default::default())));
    println!("{} {}", format!("{}", { let __text = match {
        let __recv = gob::new_decoder(buf.clone());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).decode(
            back.clone(),
        );
        __result
    }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (*back.lock().unwrap().as_ref().unwrap()).a.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let (mut j, mut err) = (Arc::new(GoCell::new(Some(Vec::from({ let __unsupported: std::vec::Vec<u8> = panic!("go2rust: json.Marshal of a value that is not a struct is not supported yet"); #[allow(unreachable_code)] __unsupported })))), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)));
    let mut j = { let __slice_header = GoSliceHeader::go_slice_header(&j); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((j.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let (__tmp_0, __tmp_1) = (Arc::new(GoCell::new(Some(Vec::from({ let __unsupported: std::vec::Vec<u8> = panic!("go2rust: json.Marshal of a value that is not a struct is not supported yet"); #[allow(unreachable_code)] __unsupported })))), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))); let __moved_tmp_0 = (*__tmp_0.lock().unwrap()).clone(); *j.lock().unwrap() = __moved_tmp_0; };
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((j.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
    let mut v: Arc<GoCell<Option<AnonymousStruct2>>> = Arc::new(GoCell::new(Some(Default::default())));
    println!("{} {} {}", format!("{}", { let __text = match xml::unmarshal(Arc::new(GoCell::new(Some(("<a t=\"2020-01-02T03:04:05Z\"><l>WARN</l></a>".to_string()).as_bytes().to_go_slice()))), v.clone()).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).t.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).l.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    let mut fsys = Arc::new(GoCell::new(Some(fstest_MapFS(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<fstest_MapFile>>>>::from([("a/b.txt".to_string(), Arc::new(GoCell::new(Some(fstest_MapFile { data: Arc::new(GoCell::new(Some(("hi".to_string()).as_bytes().to_go_slice()))), ..Default::default() }))).clone())]))))))));
    fs::walk_dir(fsys.clone(), ".".to_string(), Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<String>>>, d: Arc<GoCell<Option<fs_DirEntry>>>, err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        println!("{} {} {}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", match d.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<fs_DirEntry>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))));
    println!("{}", format!("{}", { let __text = match fstest::test_f_s(fsys.clone(), ("a/b.txt".to_string(),)).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    {
        let __recv = expvar::new_int("n".to_string());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).add(
            3 as i64,
        );
        __result
    };
    expvar::r#do(Arc::new(GoCell::new(Some(Arc::new(move |kv: Arc<GoCell<Option<expvar_KeyValue>>>| {
        if { let __tmp_x = { let __selector_holder = (*kv.lock().unwrap().as_ref().unwrap()).key.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "n".to_string(); __tmp_x == __tmp_y } {
        println!("{}", format!("{}", match (*kv.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<expvar_KeyValue>>>) -> () + Send + Sync>))));
    let mut fl = flag::new_flag_set(Arc::new(GoCell::new(Some("f".to_string()))), Arc::new(GoCell::new(Some(flag::r#mod::ErrorHandling(Arc::new(GoCell::new(Some(flag::CONTINUE_ON_ERROR as i64))))))));
    { let __recv = fl.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.text_var(
        Arc::new(GoCell::new(Some(encoding_TextUnmarshaler::__go_from({ let __field_address = (*v.lock().unwrap().as_ref().unwrap()).t.clone(); __field_address })))),
        Arc::new(GoCell::new(Some("when".to_string()))),
        Arc::new(GoCell::new(Some(encoding_TextMarshaler::__go_from(time::r#mod::Time { ..Default::default() })))),
        Arc::new(GoCell::new(Some("when `it` is".to_string()))),
    ); __result };
    { let __recv = fl.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.set_output(Arc::new(GoCell::new(Some(Box::new((*os::Stdout().lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>)))); __result };
    println!("{}", format!("{}", { let __text = match { let __recv = fl.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.parse(Arc::new(GoCell::new(Some(vec!["-when".to_string(), "bad".to_string()])))); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    {
        let __recv = slog::new(slog::new_text_handler({ let __go_arg = os::Stdout().clone(); __go_arg }, Arc::new(GoCell::new(Some({ let __arg_value = slog_HandlerOptions {
            level: Arc::new(GoCell::new(Some(slog_Leveler::__go_from(level { sl: Arc::new(GoCell::new(Some(slog::LEVEL_DEBUG))), ..Default::default() })))),
            replace_attr: Arc::new(GoCell::new(Some(Arc::new(move |g: Arc<GoCell<Option<Vec<String>>>>, a: Arc<GoCell<Option<slog_Attr>>>| -> Arc<GoCell<Option<slog_Attr>>> {
        let mut g = Arc::new(GoCell::new((*g.lock().unwrap()).clone()));
        if { let __tmp_x = { let __selector_holder = (*a.lock().unwrap().as_ref().unwrap()).key.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "time".to_string(); __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some(slog_Attr { ..Default::default() })));
    }
        return { let __owned = a.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<String>>>>, Arc<GoCell<Option<slog_Attr>>>) -> Arc<GoCell<Option<slog_Attr>>> + Send + Sync>))),
            ..Default::default()
        }; __arg_value })))));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).debug(
            "m".to_string(),
            Arc::new(GoCell::new(Some(vec![
                Box::new("u".to_string()) as Box<dyn Any + Send + Sync>,
                { go_register_any_runtime_type::<Arc<GoCell<Option<net_url::r#mod::URL>>>>("*url.URL", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<net_url::r#mod::URL>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(u.clone()) as Box<dyn Any + Send + Sync> },
                Box::new("e".to_string()) as Box<dyn Any + Send + Sync>,
                { let __err_holder = Arc::new(GoCell::new(go_errors_join(vec![{ let __err_handle = { let __err_source = { let __field = io::EOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = fs::ErrExist().clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }]))).clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
        __result
    };
    let mut tw = text_tabwriter::new_writer(Arc::new(GoCell::new(Some({ let __arg_value = Box::new((*os::Stdout().lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(8))), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(('.' as u8) as u8))), Arc::new(GoCell::new(Some(text_tabwriter::DEBUG as u64))));
    { let __s = format!("a\tb\nccc\td\n"); let __recv = tw.clone(); let __recv_ptr: *mut text_tabwriter::r#mod::Writer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut text_tabwriter::r#mod::Writer }; unsafe { &mut *__recv_ptr }.write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    { let __recv = tw.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.flush(); __result };
    println!("{} {}", format!("{}", (*{ let __recv = regexp::must_compile(Arc::new(GoCell::new(Some("(\\w)(\\d+)".to_string())))); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some("a12 b3".to_string()))), Arc::new(GoCell::new(Some("$2$1".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", use__s3(Arc::new(GoCell::new(Some(s3 {  }))))));
    let mut we: Arc<GoCell<Option<Box<dyn io::r#mod::WriterTo + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(strings::reader::ReaderPtr(strings::new_reader(Arc::new(GoCell::new(Some("tail\n".to_string())))).clone())) as Box<dyn io::r#mod::WriterTo + Send + Sync>)));
    { let __recv = we.clone(); let __recv_ptr: *mut Box<dyn io::r#mod::WriterTo + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn io::r#mod::WriterTo + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.write_to(Arc::new(GoCell::new(Some(Box::new((*os::Stdout().lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>)))); __result };
    let (mut f, __tmp_1) = os::open("nonexistent".to_string()); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    println!("{} {}", format!("{}", { let __text = match { let __pointee = (*f.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = fs::ErrNotExist().clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
}

#[derive(Clone, Default)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            go_any_eq(&self.a, &other.a)
        )
    }
}

impl Eq for AnonymousStruct1 {}

impl PartialOrd for AnonymousStruct1 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct1 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { let __guard = self.a.lock().unwrap(); __guard.as_ref().map(|__value| { let __text = format_any(__value.as_ref()); (std::any::Any::type_id(__value.as_ref()), if __text == "-0" { "0".to_string() } else { __text }) }) };
            let __right = { let __guard = other.a.lock().unwrap(); __guard.as_ref().map(|__value| { let __text = format_any(__value.as_ref()); (std::any::Any::type_id(__value.as_ref()), if __text == "-0" { "0".to_string() } else { __text }) }) };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.a.clone();
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.a.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub x_m_l_name: Arc<GoCell<Option<xml_Name>>>,
    pub t: Arc<GoCell<Option<time::r#mod::Time>>>,
    pub l: Arc<GoCell<Option<level>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x_m_l_name.lock().unwrap().as_ref().cloned() }; let __right = { other.x_m_l_name.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.t.lock().unwrap().as_ref().cloned() }; let __right = { other.t.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.l.lock().unwrap().as_ref().cloned() }; let __right = { other.l.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct2 {}

impl PartialOrd for AnonymousStruct2 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct2 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.x_m_l_name.lock().unwrap().as_ref().cloned() };
            let __right = { other.x_m_l_name.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.t.lock().unwrap().as_ref().cloned() };
            let __right = { other.t.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.l.lock().unwrap().as_ref().cloned() };
            let __right = { other.l.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x_m_l_name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.t.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = { let __guard = self.l.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            x_m_l_name: __go_clone_0_0,
            t: __go_clone_1_0,
            l: __go_clone_2_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(level::default())));
        Self {
            x_m_l_name: __go_default_0_0,
            t: __go_default_1_0,
            l: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x_m_l_name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.t.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.l.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


impl GoValueClone for wrapped {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for level {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for s3 {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
