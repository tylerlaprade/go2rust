#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
use std::collections::BTreeMap;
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

/// A panic the runtime raised: recover gives it as an error value, as Go
/// gives its runtime.Error, rather than as its text.
#[derive(Clone, Debug)]
struct GoRuntimeError(pub String);

impl std::fmt::Display for GoRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GoRuntimeError {}

fn go_runtime_error_payload(__text: String) -> Box<dyn Any + Send + Sync> {
    // The text of a runtime error: Go's starts with "runtime error: ", but
    // for a failed type assertion's *runtime.TypeAssertionError and the few
    // its runtime raises as plain errors.
    if __text.starts_with("runtime error: ") || __text.starts_with("interface conversion: ") || matches!(__text.as_str(), "assignment to entry in nil map" | "close of closed channel" | "send on closed channel" | "close of nil channel" | "makechan: size out of range") {
        Box::new(GoRuntimeError(__text))
    } else {
        Box::new(__text)
    }
}

thread_local! {
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send + Sync>>> = RefCell::new(None);
}

fn go_recover() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    // A runtime error is recovered as an error value, as Go's runtime.Error.
    __GO_RECOVER_PAYLOAD.with(|slot| Arc::new(GoCell::new(slot.borrow_mut().take().map(|__payload| match __payload.downcast::<GoRuntimeError>() {
        Ok(__err) => Box::new(Arc::new(GoCell::new(Some(Arc::new(*__err) as Arc<dyn std::error::Error + Send + Sync>)))) as Box<dyn Any + Send + Sync>,
        Err(__payload) => __payload,
    }))))
}

fn go_store_panic_payload(payload: Box<dyn Any + Send>) {
    let payload = match payload.downcast::<Box<dyn Any + Send + Sync>>() {
        Ok(boxed) => {
            let mut payload = *boxed;
            loop {
                match payload.downcast::<Box<dyn Any + Send + Sync>>() {
                    Ok(boxed) => {
                        payload = *boxed;
                    }
                    Err(payload) => {
                        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(payload));
                        return;
                    }
                }
            }
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text_of_string(*value))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<&'static str>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text(value.to_string()))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i32>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i64>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let _payload = match payload.downcast::<bool>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(_payload) => _payload,
    };
    panic!("recover: unsupported Rust panic payload; emit panic_any with a Go any payload instead")
}

thread_local! {
    static __GO_PANIC_HOOK_SILENCE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

fn go_silence_panic_hook() -> usize {
    static __GO_PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_HOOK.call_once(|| {
        let __previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |__info| {
            if __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.get()) == 0 {
                __previous(__info);
            }
        }));
    });
    __GO_PANIC_HOOK_SILENCE.with(|__depth| {
        let __previous = __depth.get();
        __depth.set(__previous + 1);
        __previous
    })
}

fn go_restore_panic_hook(__previous: usize) {
    __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.set(__previous));
}

fn go_take_panic_payload() -> Option<Box<dyn Any + Send + Sync>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send + Sync>>) {
    if let Some(payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match payload.downcast::<GoRuntimeError>() {
            Ok(__err) => std::panic::panic_any(__err.0),
            Err(payload) => std::panic::panic_any(payload),
        }
    }
    // This function's panic was recovered. The panic its caller was
    // handling when it ran, if any, is still being handled.
    if __outer.is_some() {
        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = __outer);
    }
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub const SUNDAY: i64 = 0;
pub const MONDAY: i64 = 1;
pub const TUESDAY: i64 = 2;
pub const THURSDAY: i64 = 4;
pub const FRIDAY: i64 = 5 * 10;
pub const SATURDAY: i64 = 6 * 10;


pub const FLAG_READ: u8 = 1 << 0;
pub const FLAG_WRITE: u8 = 1 << 1;
pub const FLAG_EXEC: u8 = 1 << 2;
pub const FLAG_ALL: u8 = (FLAG_READ as u8 | FLAG_WRITE as u8) as u8 | FLAG_EXEC as u8;


#[derive(Debug)]
pub struct Weekday(pub Arc<GoCell<Option<i64>>>);

impl Clone for Weekday {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Weekday(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Weekday {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Weekday {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Weekday {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Weekday {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Weekday {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Weekday {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Weekday> for i64 {
    fn eq(&self, other: &Weekday) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Weekday> for i64 {
    fn partial_cmp(&self, other: &Weekday) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Weekday {
    type Output = Weekday;
    fn add(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Weekday {
    type Output = Weekday;
    fn add(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Weekday> for i64 {
    type Output = Weekday;
    fn add(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Weekday {
    type Output = Weekday;
    fn sub(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Weekday {
    type Output = Weekday;
    fn sub(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Weekday> for i64 {
    type Output = Weekday;
    fn sub(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Weekday {
    type Output = Weekday;
    fn mul(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Weekday {
    type Output = Weekday;
    fn mul(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Weekday> for i64 {
    type Output = Weekday;
    fn mul(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Weekday {
    type Output = Weekday;
    fn div(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Weekday {
    type Output = Weekday;
    fn div(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Weekday> for i64 {
    type Output = Weekday;
    fn div(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Weekday {
    type Output = Weekday;
    fn neg(self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Weekday {
    type Output = Weekday;
    fn rem(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Weekday {
    type Output = Weekday;
    fn rem(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Weekday> for i64 {
    type Output = Weekday;
    fn rem(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Weekday {
    type Output = Weekday;
    fn bitand(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Weekday {
    type Output = Weekday;
    fn bitand(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Weekday> for i64 {
    type Output = Weekday;
    fn bitand(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Weekday {
    type Output = Weekday;
    fn bitor(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Weekday {
    type Output = Weekday;
    fn bitor(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Weekday> for i64 {
    type Output = Weekday;
    fn bitor(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Weekday {
    type Output = Weekday;
    fn bitxor(self, other: Self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Weekday {
    type Output = Weekday;
    fn bitxor(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Weekday> for i64 {
    type Output = Weekday;
    fn bitxor(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Weekday {
    type Output = Weekday;
    fn not(self) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Weekday {
    type Output = Weekday;
    fn shl(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Weekday {
    type Output = Weekday;
    fn shl(self, other: i32) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Weekday {
    type Output = Weekday;
    fn shl(self, other: i8) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Weekday {
    type Output = Weekday;
    fn shl(self, other: i16) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Weekday {
    type Output = Weekday;
    fn shl(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Weekday {
    type Output = Weekday;
    fn shl(self, other: u32) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Weekday {
    type Output = Weekday;
    fn shl(self, other: u8) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Weekday {
    type Output = Weekday;
    fn shl(self, other: u16) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Weekday {
    type Output = Weekday;
    fn shl(self, other: u64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Weekday {
    type Output = Weekday;
    fn shl(self, other: usize) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Weekday {
    type Output = Weekday;
    fn shr(self, other: Weekday) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Weekday {
    type Output = Weekday;
    fn shr(self, other: i32) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Weekday {
    type Output = Weekday;
    fn shr(self, other: i8) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Weekday {
    type Output = Weekday;
    fn shr(self, other: i16) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Weekday {
    type Output = Weekday;
    fn shr(self, other: i64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Weekday {
    type Output = Weekday;
    fn shr(self, other: u32) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Weekday {
    type Output = Weekday;
    fn shr(self, other: u8) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Weekday {
    type Output = Weekday;
    fn shr(self, other: u16) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Weekday {
    type Output = Weekday;
    fn shr(self, other: u64) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Weekday {
    type Output = Weekday;
    fn shr(self, other: usize) -> Weekday {
        Weekday(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Weekday {}

impl Ord for Weekday {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Flags(pub Arc<GoCell<Option<u8>>>);

impl Clone for Flags {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Flags(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Flags {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Flags {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Flags {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for Flags {
    fn eq(&self, other: &u8) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Flags {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for Flags {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Flags> for u8 {
    fn eq(&self, other: &Flags) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Flags> for u8 {
    fn partial_cmp(&self, other: &Flags) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Flags {
    type Output = Flags;
    fn add(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for Flags {
    type Output = Flags;
    fn add(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Flags> for u8 {
    type Output = Flags;
    fn add(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Flags {
    type Output = Flags;
    fn sub(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for Flags {
    type Output = Flags;
    fn sub(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Flags> for u8 {
    type Output = Flags;
    fn sub(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Flags {
    type Output = Flags;
    fn mul(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for Flags {
    type Output = Flags;
    fn mul(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Flags> for u8 {
    type Output = Flags;
    fn mul(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Flags {
    type Output = Flags;
    fn div(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for Flags {
    type Output = Flags;
    fn div(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Flags> for u8 {
    type Output = Flags;
    fn div(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Flags {
    type Output = Flags;
    fn rem(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for Flags {
    type Output = Flags;
    fn rem(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Flags> for u8 {
    type Output = Flags;
    fn rem(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Flags {
    type Output = Flags;
    fn bitand(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for Flags {
    type Output = Flags;
    fn bitand(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Flags> for u8 {
    type Output = Flags;
    fn bitand(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for Flags {
    type Output = Flags;
    fn bitor(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Flags> for u8 {
    type Output = Flags;
    fn bitor(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Flags {
    type Output = Flags;
    fn bitxor(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for Flags {
    type Output = Flags;
    fn bitxor(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Flags> for u8 {
    type Output = Flags;
    fn bitxor(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Flags {
    type Output = Flags;
    fn not(self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Flags {
    type Output = Flags;
    fn shl(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Flags {
    type Output = Flags;
    fn shl(self, other: i32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Flags {
    type Output = Flags;
    fn shl(self, other: i8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Flags {
    type Output = Flags;
    fn shl(self, other: i16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Flags {
    type Output = Flags;
    fn shl(self, other: i64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Flags {
    type Output = Flags;
    fn shl(self, other: u32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Flags {
    type Output = Flags;
    fn shl(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Flags {
    type Output = Flags;
    fn shl(self, other: u16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Flags {
    type Output = Flags;
    fn shl(self, other: u64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Flags {
    type Output = Flags;
    fn shl(self, other: usize) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Flags {
    type Output = Flags;
    fn shr(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Flags {
    type Output = Flags;
    fn shr(self, other: i32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Flags {
    type Output = Flags;
    fn shr(self, other: i8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Flags {
    type Output = Flags;
    fn shr(self, other: i16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Flags {
    type Output = Flags;
    fn shr(self, other: i64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Flags {
    type Output = Flags;
    fn shr(self, other: u32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Flags {
    type Output = Flags;
    fn shr(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Flags {
    type Output = Flags;
    fn shr(self, other: u16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Flags {
    type Output = Flags;
    fn shr(self, other: u64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Flags {
    type Output = Flags;
    fn shr(self, other: usize) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Flags {}

impl Ord for Flags {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct Coord(pub Arc<GoCell<Option<[i64; 2]>>>);

impl Eq for Coord {}

impl PartialOrd for Coord {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Coord {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.cmp(&__right)
    }
}

impl Default for Coord {
    fn default() -> Self {
        Coord(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl Coord {
    pub fn __go_value_clone(&self) -> Self {
        Coord(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Coord {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct Cell {
    pub at: Arc<GoCell<Option<Coord>>>,
    pub alive: Arc<GoCell<Option<bool>>>,
}

impl Cell {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.at.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.alive.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            at: __go_clone_0_0,
            alive: __go_clone_1_0,
        }
    }
}


impl Default for Cell {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Coord(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0))))))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(false)));
        Self {
            at: __go_default_0_0,
            alive: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.at.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.alive.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.at.lock().unwrap().as_ref().cloned() }; let __right = { other.at.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.alive.lock().unwrap().as_ref().cloned() }; let __right = { other.alive.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


impl Flags {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let mut parts: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
        for (__range_index, name) in vec!["r".to_string(), "w".to_string(), "x".to_string()].iter().enumerate() {
        let i = __range_index as i64;
        if {
            let __tmp_x = Flags(Arc::new(GoCell::new(Some(({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } & ({ let __shift_x = (1) as u8; let __shift_c = (i) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))));
            let __tmp_y = Flags(Arc::new(GoCell::new(Some(0 as u8))));
            __tmp_x != __tmp_y
        } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = parts.clone(); let __append_value = (*name).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *parts.lock().unwrap() = __slice_header; };
    }
    }
        if { let __tmp_x = (({ let __len = (*parts.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some("-".to_string())));
    }
        return strings::join(parts.clone(), Arc::new(GoCell::new(Some("".to_string()))));
    }
}

pub fn step(board: Arc<GoCell<Option<BTreeMap<Coord, Arc<GoCell<Option<bool>>>>>>>, w: Arc<GoCell<Option<i64>>>, h: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<BTreeMap<Coord, Arc<GoCell<Option<bool>>>>>>> {
    let mut next = Arc::new(GoCell::new(Some(BTreeMap::<Coord, Arc<GoCell<Option<bool>>>>::from([]))));
    let mut y = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        let mut x = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        let mut n = Arc::new(GoCell::new(Some(0i64)));
        let mut dy = Arc::new(GoCell::new(Some((-1i64))));
    while { let __tmp_x = { let __v = (*dy.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x <= __tmp_y } {
        let mut dx = Arc::new(GoCell::new(Some((-1i64))));
    while { let __tmp_x = { let __v = (*dx.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x <= __tmp_y } {
        if ({ let __tmp_x = { let __v = (*dx.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x != __tmp_y } || { let __tmp_x = { let __v = (*dy.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x != __tmp_y }) && { let __map = { let __map_holder = board.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Coord(Arc::new(GoCell::new(Some([{ let __tmp_x = ({ let __tmp_x = { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*dx.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let __tmp_y = { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }); let __tmp_y = { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_rem(__tmp_x, __tmp_y) }, { let __tmp_x = ({ let __tmp_x = { let __tmp_x = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*dy.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let __tmp_y = { let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }); let __tmp_y = { let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_rem(__tmp_x, __tmp_y) }])))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) } {
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let mut guard = dx.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let mut guard = dy.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        let mut c = Arc::new(GoCell::new(Some(Coord(Arc::new(GoCell::new(Some([({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v })])))))));
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x == __tmp_y } || ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x == __tmp_y } && { let __map = { let __map_holder = board.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*c.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }) {
        { let __map_key = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(true))); (*next.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        { let mut guard = x.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let mut guard = y.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return next.clone();
}

pub fn render(board: Arc<GoCell<Option<BTreeMap<Coord, Arc<GoCell<Option<bool>>>>>>>, w: Arc<GoCell<Option<i64>>>, h: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let mut sb: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut y = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        let mut x = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        if { let __map = { let __map_holder = board.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Coord(Arc::new(GoCell::new(Some([({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v })])))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) } {
        { let __recv = sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('#' as u8) as u8)))); __result };
    } else {
        { let __recv = sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('.' as u8) as u8)))); __result };
    }
        { let mut guard = x.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let __recv = sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('\n' as u8) as u8)))); __result };
        { let mut guard = y.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __recv = sb.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result };
}

pub fn find(grid: Arc<GoCell<Option<Vec<Vec<i64>>>>>, target: Arc<GoCell<Option<i64>>>) -> (i64, i64) {
    let mut grid = Arc::new(GoCell::new((*grid.lock().unwrap()).clone()));
    for __range_index in 0..(({ let __range_holder = grid.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        '__go_loop_1: for __range_index in 0..({ let __range_len = { let __seq = { let __seq_holder = grid.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.len(); __range_len }) {
        let j = __range_index as i64;
        'found: {
            if {
                let __tmp_x = ({ let __seq = { let __seq_holder = grid.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() })[(j) as usize].clone();
                let __tmp_y = { let __v = (*target.lock().unwrap().as_ref().unwrap()).clone(); __v };
                __tmp_x == __tmp_y
            } {
        break 'found;
    }
            continue '__go_loop_1;
        }
        return (i, j);
    }
    }
    return (-(1), -(1));
    unreachable!()
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        println!("{} {} {} {} {} {}", format!("{}", SUNDAY), format!("{}", MONDAY), format!("{}", TUESDAY), format!("{}", THURSDAY), format!("{}", FRIDAY), format!("{}", SATURDAY));
        let mut f: Arc<GoCell<Option<Flags>>> = Arc::new(GoCell::new(Some(Flags(Arc::new(GoCell::new(Some((FLAG_READ as u8 | FLAG_EXEC as u8) as u8)))))));
        println!("{} {} {} {} {} {}", format!("{}", { let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", Flags(Arc::new(GoCell::new(Some(FLAG_ALL as u8))))), format!("{}", Flags(Arc::new(GoCell::new(Some(0 as u8))))), format!("{}", Flags(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } & ! FLAG_READ as u8)))))), format!("{}", Flags(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } ^ FLAG_ALL as u8)))))), format!("{}", true));
        let mut i8: Arc<GoCell<Option<i8>>> = Arc::new(GoCell::new(Some(127)));
        { let mut guard = i8.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        let mut u8: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(0)));
        { let mut guard = u8.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
        let mut u32: Arc<GoCell<Option<u32>>> = Arc::new(GoCell::new(Some(((1 as u32) << (31 as u32)) as u32)));
        { let __rhs = 2 as u32; let mut guard = u32.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() * __rhs); };
        println!("{} {} {} {} {} {} {}", format!("{}", { let __v = (*i8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u32.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __tmp_x = -(7); let __tmp_y = 2; __tmp_x / __tmp_y }), format!("{}", { let __tmp_x = -(7); let __tmp_y = 2; __tmp_x % __tmp_y }), format!("{}", { let __tmp_x = 7; let __tmp_y = -(2); __tmp_x % __tmp_y }), format!("{}", (2i64)));
        let mut x = Arc::new(GoCell::new(Some(300i64)));
        let (mut big, mut neg, mut pos) = (Arc::new(GoCell::new(Some(70000i64))), Arc::new(GoCell::new(Some(-(3.9)))), Arc::new(GoCell::new(Some(3.9))));
        println!("{} {} {} {} {} {}", format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v }) as u8))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v }) as i8))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*big.lock().unwrap().as_ref().unwrap()); __v }) as u16))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*neg.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*pos.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = (*Arc::new(GoCell::new(Some(math::MAX_UINT32 as u64))).lock().unwrap().as_ref().unwrap()) as u64; let __tmp_y = 1 as u64; __tmp_x + __tmp_y }));
        let mut sh = Arc::new(GoCell::new(Some(70 as u64)));
        println!("{} {} {}", format!("{}", { let __tmp_x = { let __shift_x = 1i64; let __shift_c = (({ let __v = (*sh.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }; let __tmp_y = 0; __tmp_x == __tmp_y }), format!("{}", { let __shift_x = -1i64; let __shift_c = (({ let __v = (*sh.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = 1u64; let __shift_c = ((({ let __tmp_x = { let __v = (*sh.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10 as u64; __tmp_x - __tmp_y }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }));
        println!("{} {} {} {} {}", format!("{}", math_bits::ones_count(Arc::new(GoCell::new(Some(255 as u64))))), format!("{}", math_bits::leading_zeros64(Arc::new(GoCell::new(Some(1 as u64))))), format!("{}", math_bits::trailing_zeros(Arc::new(GoCell::new(Some(8 as u64))))), format!("{}", math_bits::reverse8(Arc::new(GoCell::new(Some(1 as u8))))), format!("{}", math_bits::len(Arc::new(GoCell::new(Some(1023 as u64))))));
        let mut nan = math::na_n();
        println!("{} {} {} {} {} {} {}", format!("{}", { let __tmp_x = nan; let __tmp_y = nan; __tmp_x == __tmp_y }), format!("{}", math::is_na_n(Arc::new(GoCell::new(Some(nan))))), format!("{}", { let __tmp_x = math::inf(Arc::new(GoCell::new(Some(1)))); let __tmp_y = math::MAX_FLOAT64 as f64; __tmp_x > __tmp_y }), { let __text = go_float_string((-(math::inf(Arc::new(GoCell::new(Some(1)))))) as f64, false); __text }, { let __text = go_float_string((math::sqrt(Arc::new(GoCell::new(Some(-1.0))))) as f64, false); __text }, { let __text = go_float_string((0.3) as f64, false); __text }, { let __text = go_float_string(((*Arc::new(GoCell::new(Some(0.1 as f32))).lock().unwrap().as_ref().unwrap())) as f64, true); __text });
        println!("{} {} {} {} {} {} {}", { let __text = go_float_string((math::floor(Arc::new(GoCell::new(Some(-2.5))))) as f64, false); __text }, { let __text = go_float_string((math::round(Arc::new(GoCell::new(Some(-2.5))))) as f64, false); __text }, { let __text = go_float_string((math::trunc(Arc::new(GoCell::new(Some(2.7))))) as f64, false); __text }, { let __text = go_float_string((math::r#mod(Arc::new(GoCell::new(Some(7.0))), Arc::new(GoCell::new(Some(-3.0))))) as f64, false); __text }, { let __text = go_float_string((math::pow(Arc::new(GoCell::new(Some(2.0))), Arc::new(GoCell::new(Some(0.5))))) as f64, false); __text }, { let __text = go_float_string((math::abs(Arc::new(GoCell::new(Some(0.0))))) as f64, false); __text }, { let __text = go_float_string((math::hypot(Arc::new(GoCell::new(Some(3.0))), Arc::new(GoCell::new(Some(4.0))))) as f64, false); __text });
        print!("{} {} {} {}\n", format!("{:.3}", math::PI), format!("{}", 9223372036854775807i64), format!("{}", i64::MIN), format!("{}", (*Arc::new(GoCell::new(Some(math::MAX_UINT64 as u64))).lock().unwrap().as_ref().unwrap())));
        type pair = AnonymousStruct1;
        let (mut p1, mut p2) = (Arc::new(GoCell::new(Some(pair { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("x".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(pair { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("x".to_string()))), ..Default::default() }))));
        let (mut arr1, mut arr2) = (Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))), Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))));
        println!("{} {} {} {}", format!("{}", { let __tmp_x = ({ let __v = (*p1.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = ({ let __v = (*p2.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*arr1.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*arr2.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = Cell { at: Arc::new(GoCell::new(Some(Coord(Arc::new(GoCell::new(Some([1i64, 2i64]))))))), alive: Arc::new(GoCell::new(Some(true))), ..Default::default() }; let __tmp_y = Cell { at: Arc::new(GoCell::new(Some(Coord(Arc::new(GoCell::new(Some([1i64, 2i64]))))))), alive: Arc::new(GoCell::new(Some(true))), ..Default::default() }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = Coord(Arc::new(GoCell::new(Some([1i64, 2i64])))); let __tmp_y = Coord(Arc::new(GoCell::new(Some([2i64, 1i64])))); __tmp_x != __tmp_y }));
        let mut seen = Arc::new(GoCell::new(Some(BTreeMap::<[i64; 3], Arc<GoCell<Option<String>>>>::from([(({ let __v = (*arr1.lock().unwrap().as_ref().unwrap()).clone(); __v }), Arc::new(GoCell::new(Some("first".to_string()))))]))));
        { let __map_key = [3i64, 2i64, 1i64]; let __map_value = Arc::new(GoCell::new(Some("rev".to_string()))); (*seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        println!("{} {} {}", format!("{}", { let __map = { let __map_holder = seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*arr2.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", ({ let __len = (*seen.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map_holder = seen.clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__key, __value)| (__key.clone(), __value.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map_entries) => format!("map[{}]", __map_entries.iter().map(|(__key, __value)| { let __value_copy = { let __value_guard = __value.lock().unwrap(); __value_guard.as_ref().cloned() }; let __value_text = __value_copy.as_ref().map(|__value| go_display_value(__value)).unwrap_or_else(|| "<nil>".to_string()); format!("{}:{}", format_slice_values(&__key[..]), __value_text) }).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }));
        let mut pm = Arc::new(GoCell::new(Some(BTreeMap::<pair, Arc<GoCell<Option<i64>>>>::from([(pair { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }, Arc::new(GoCell::new(Some(1i64)))), (pair { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }, Arc::new(GoCell::new(Some(2i64))))]))));
        println!("{} {}", format!("{}", { let __map = { let __map_holder = pm.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&pair { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", format_map(&pm)));
        let mut board = Arc::new(GoCell::new(Some(BTreeMap::<Coord, Arc<GoCell<Option<bool>>>>::from([(Coord(Arc::new(GoCell::new(Some([1i64, 0i64])))), Arc::new(GoCell::new(Some(true)))), (Coord(Arc::new(GoCell::new(Some([2i64, 1i64])))), Arc::new(GoCell::new(Some(true)))), (Coord(Arc::new(GoCell::new(Some([0i64, 2i64])))), Arc::new(GoCell::new(Some(true)))), (Coord(Arc::new(GoCell::new(Some([1i64, 2i64])))), Arc::new(GoCell::new(Some(true)))), (Coord(Arc::new(GoCell::new(Some([2i64, 2i64])))), Arc::new(GoCell::new(Some(true))))]))));
        let mut gen = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*gen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x < __tmp_y } {
        { let new_val = step(board.clone(), Arc::new(GoCell::new(Some(5))), Arc::new(GoCell::new(Some(5)))); board = new_val; };
        { let mut guard = gen.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        print!("{}", format!("{}", (*render(board.clone(), Arc::new(GoCell::new(Some(5))), Arc::new(GoCell::new(Some(5)))).lock().unwrap().as_ref().unwrap())));
        let (mut __go_mv_1_0, mut __go_mv_1_1) = find(
            Arc::new(GoCell::new(Some(vec![vec![1i64, 2i64], vec![3i64, 4i64]]))),
            Arc::new(GoCell::new(Some(4)))
        );
        println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
        let (mut __go_mv_2_0, mut __go_mv_2_1) = find(
            Arc::new(GoCell::new(Some(vec![vec![1i64]]))),
            Arc::new(GoCell::new(Some(9)))
        );
        println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1));
        let mut c = Arc::new(GoCell::new(Some(num::Complex::new(3 as f64, 4 as f64))));
        println!("{} {} {} {}", { let __text = go_float_string(({ let __part = (*c.lock().unwrap().as_ref().unwrap()).re; __part }) as f64, false); __text }, { let __text = go_float_string(({ let __part = (*c.lock().unwrap().as_ref().unwrap()).im; __part }) as f64, false); __text }, format!("{}", { let __complex = { let __bin_c = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_c * __bin_c }; let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), format!("{}", (({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }) == num::Complex::<f64>::new(3.0 as f64, 4.0 as f64))));
        __defer_stack.push(Box::new(move || {
        println!("{}", format!("{}", "deferred before exit? no".to_string()));
    }));
        if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 5; __tmp_x > __tmp_y } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        eprintln!("{}", format!("{}", "to stderr".to_string()));
        os::exit(3);

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ()
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<String>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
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
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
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
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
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


impl GoValueClone for Cell {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
