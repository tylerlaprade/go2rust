#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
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
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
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

pub(crate) const NANS_ARE_ALL_ONE: bool = true;


#[derive(Debug)]
pub struct sum(pub Arc<GoCell<Option<u64>>>);

impl Clone for sum {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        sum(Arc::new(GoCell::new(__value)))
    }
}

impl Default for sum {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for sum {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for sum {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for sum {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for sum {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for sum {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<sum> for u64 {
    fn eq(&self, other: &sum) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<sum> for u64 {
    fn partial_cmp(&self, other: &sum) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for sum {
    type Output = sum;
    fn add(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for sum {
    type Output = sum;
    fn add(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<sum> for u64 {
    type Output = sum;
    fn add(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for sum {
    type Output = sum;
    fn sub(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for sum {
    type Output = sum;
    fn sub(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<sum> for u64 {
    type Output = sum;
    fn sub(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for sum {
    type Output = sum;
    fn mul(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for sum {
    type Output = sum;
    fn mul(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<sum> for u64 {
    type Output = sum;
    fn mul(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for sum {
    type Output = sum;
    fn div(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for sum {
    type Output = sum;
    fn div(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<sum> for u64 {
    type Output = sum;
    fn div(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for sum {
    type Output = sum;
    fn rem(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for sum {
    type Output = sum;
    fn rem(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<sum> for u64 {
    type Output = sum;
    fn rem(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for sum {
    type Output = sum;
    fn bitand(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for sum {
    type Output = sum;
    fn bitand(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<sum> for u64 {
    type Output = sum;
    fn bitand(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for sum {
    type Output = sum;
    fn bitor(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for sum {
    type Output = sum;
    fn bitor(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<sum> for u64 {
    type Output = sum;
    fn bitor(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for sum {
    type Output = sum;
    fn bitxor(self, other: Self) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for sum {
    type Output = sum;
    fn bitxor(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<sum> for u64 {
    type Output = sum;
    fn bitxor(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for sum {
    type Output = sum;
    fn not(self) -> sum {
        sum(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for sum {
    type Output = sum;
    fn shl(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for sum {
    type Output = sum;
    fn shl(self, other: i32) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for sum {
    type Output = sum;
    fn shl(self, other: i8) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for sum {
    type Output = sum;
    fn shl(self, other: i16) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for sum {
    type Output = sum;
    fn shl(self, other: i64) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for sum {
    type Output = sum;
    fn shl(self, other: u32) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for sum {
    type Output = sum;
    fn shl(self, other: u8) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for sum {
    type Output = sum;
    fn shl(self, other: u16) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for sum {
    type Output = sum;
    fn shl(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for sum {
    type Output = sum;
    fn shl(self, other: usize) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for sum {
    type Output = sum;
    fn shr(self, other: sum) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for sum {
    type Output = sum;
    fn shr(self, other: i32) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for sum {
    type Output = sum;
    fn shr(self, other: i8) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for sum {
    type Output = sum;
    fn shr(self, other: i16) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for sum {
    type Output = sum;
    fn shr(self, other: i64) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for sum {
    type Output = sum;
    fn shr(self, other: u32) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for sum {
    type Output = sum;
    fn shr(self, other: u8) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for sum {
    type Output = sum;
    fn shr(self, other: u16) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for sum {
    type Output = sum;
    fn shr(self, other: u64) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for sum {
    type Output = sum;
    fn shr(self, other: usize) -> sum {
        sum(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for sum {}

impl Ord for sum {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct random(pub Arc<GoCell<Option<u64>>>);

impl Clone for random {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        random(Arc::new(GoCell::new(__value)))
    }
}

impl Default for random {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for random {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for random {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for random {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for random {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for random {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<random> for u64 {
    fn eq(&self, other: &random) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<random> for u64 {
    fn partial_cmp(&self, other: &random) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for random {
    type Output = random;
    fn add(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for random {
    type Output = random;
    fn add(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<random> for u64 {
    type Output = random;
    fn add(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for random {
    type Output = random;
    fn sub(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for random {
    type Output = random;
    fn sub(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<random> for u64 {
    type Output = random;
    fn sub(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for random {
    type Output = random;
    fn mul(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for random {
    type Output = random;
    fn mul(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<random> for u64 {
    type Output = random;
    fn mul(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for random {
    type Output = random;
    fn div(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for random {
    type Output = random;
    fn div(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<random> for u64 {
    type Output = random;
    fn div(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for random {
    type Output = random;
    fn rem(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for random {
    type Output = random;
    fn rem(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<random> for u64 {
    type Output = random;
    fn rem(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for random {
    type Output = random;
    fn bitand(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for random {
    type Output = random;
    fn bitand(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<random> for u64 {
    type Output = random;
    fn bitand(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for random {
    type Output = random;
    fn bitor(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for random {
    type Output = random;
    fn bitor(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<random> for u64 {
    type Output = random;
    fn bitor(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for random {
    type Output = random;
    fn bitxor(self, other: Self) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for random {
    type Output = random;
    fn bitxor(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<random> for u64 {
    type Output = random;
    fn bitxor(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for random {
    type Output = random;
    fn not(self) -> random {
        random(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for random {
    type Output = random;
    fn shl(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for random {
    type Output = random;
    fn shl(self, other: i32) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for random {
    type Output = random;
    fn shl(self, other: i8) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for random {
    type Output = random;
    fn shl(self, other: i16) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for random {
    type Output = random;
    fn shl(self, other: i64) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for random {
    type Output = random;
    fn shl(self, other: u32) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for random {
    type Output = random;
    fn shl(self, other: u8) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for random {
    type Output = random;
    fn shl(self, other: u16) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for random {
    type Output = random;
    fn shl(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for random {
    type Output = random;
    fn shl(self, other: usize) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for random {
    type Output = random;
    fn shr(self, other: random) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for random {
    type Output = random;
    fn shr(self, other: i32) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for random {
    type Output = random;
    fn shr(self, other: i8) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for random {
    type Output = random;
    fn shr(self, other: i16) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for random {
    type Output = random;
    fn shr(self, other: i64) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for random {
    type Output = random;
    fn shr(self, other: u32) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for random {
    type Output = random;
    fn shr(self, other: u8) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for random {
    type Output = random;
    fn shr(self, other: u16) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for random {
    type Output = random;
    fn shr(self, other: u64) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for random {
    type Output = random;
    fn shr(self, other: usize) -> random {
        random(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for random {}

impl Ord for random {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub(crate) static edges: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ofOne: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *edges.lock().unwrap() = Some(Vec::nil());
    *ofOne.lock().unwrap() = Some(Vec::nil());
    {
        let mut __go_slice = Vec::<u64>::with_capacity(25);
        __go_slice.push(0 as u64);
        __go_slice.push(1 as u64);
        __go_slice.push(0x000FFFFFFFFFFFFF as u64);
        __go_slice.push(0x0010000000000000 as u64);
        __go_slice.push(0x3CA0000000000000 as u64);
        __go_slice.push(0x3FDFFFFFFFFFFFFF as u64);
        __go_slice.push(0x3FE0000000000000 as u64);
        __go_slice.push(0x3FE0000000000001 as u64);
        __go_slice.push(0x3FEFFFFFFFFFFFFF as u64);
        __go_slice.push(0x3FF0000000000000 as u64);
        __go_slice.push(0x3FF0000000000001 as u64);
        __go_slice.push(0x3FF8000000000000 as u64);
        __go_slice.push(0x4004000000000000 as u64);
        __go_slice.push(0x400C000000000000 as u64);
        __go_slice.push(0x431FFFFFFFFFFFFF as u64);
        __go_slice.push(0x432FFFFFFFFFFFFF as u64);
        __go_slice.push(0x4330000000000000 as u64);
        __go_slice.push(0x4330000000000001 as u64);
        __go_slice.push(0x7FE0000000000000 as u64);
        __go_slice.push(0x7FEFFFFFFFFFFFFF as u64);
        __go_slice.push(0x7FF0000000000000 as u64);
        __go_slice.push(0x7FF0000000000001 as u64);
        __go_slice.push(0x7FF8000000000000 as u64);
        __go_slice.push(0x7FF8000000000123 as u64);
        __go_slice.push(0x7FF8000000000001 as u64);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *edges.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(9);
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Sqrt".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::sqrt(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::sqrt(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Floor".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::floor(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::floor(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Ceil".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::ceil(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::ceil(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Trunc".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::trunc(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::trunc(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Round".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::round(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::round(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("RoundToEven".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::round_to_even(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::round_to_even(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Abs".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        math::abs(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::abs(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Sqrt of a float32".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        (*Arc::new(GoCell::new(Some(math::sqrt(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v }) as f32 as f64; __arg_value })))) as f32 as f64))).lock().unwrap().as_ref().unwrap())
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::sqrt(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("Floor of a float32".to_string()))),
            direct: Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<f64>>>| -> f64 {
        (*Arc::new(GoCell::new(Some(math::floor(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v }) as f32 as f64; __arg_value })))) as f32 as f64))).lock().unwrap().as_ref().unwrap())
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            value: Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<f64>>>| -> f64 { math::floor(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *ofOne.lock().unwrap() = Some(__go_slice);
    }
}


impl sum {
    pub fn add(&mut self, words: Arc<GoCell<Option<Vec<u64>>>>) {
        let mut words = Arc::new(GoCell::new((*words.lock().unwrap()).clone()));
        { let __range_holder = words.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = (sum(Arc::new(GoCell::new(Some(({ let __named_value = (*(*self).clone().0.lock().unwrap().as_ref().unwrap()); __named_value } ^ w as u64)))))); let __tmp_y = sum(Arc::new(GoCell::new(Some(1099511628211 as u64)))); __tmp_x * __tmp_y }; let __new_value = new_val.0.lock().unwrap().take(); *self.0.lock().unwrap() = __new_value; };
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 29i32; __tmp_x >> __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
    } }
    }
}

impl random {
    pub fn next(&mut self) -> u64 {
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 13i32; __tmp_x << __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 7i32; __tmp_x >> __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        { let __rhs = (*({ let __tmp_x = (*self).clone(); let __tmp_y = 17i32; __tmp_x << __tmp_y }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() ^ __rhs); };
        (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as u64))).lock().unwrap().as_ref().unwrap())
    }

    pub fn near(&mut self, exponent: Arc<GoCell<Option<u64>>>, spread: Arc<GoCell<Option<u64>>>) -> f64 {
        let mut b = self.next();
        let __go_binary_0 = (*exponent.lock().unwrap().as_ref().unwrap());
let __go_binary_1 = (*spread.lock().unwrap().as_ref().unwrap());
let __go_binary_2 = __go_binary_0 - __go_binary_1;
let __go_binary_3 = self.next();
let __go_binary_4 = 2 as u64;
let __go_binary_5 = (*spread.lock().unwrap().as_ref().unwrap());
let __go_binary_6 = __go_binary_4 * __go_binary_5;
let __go_binary_7 = __go_binary_3 % __go_binary_6;
let __go_binary_8 = __go_binary_2 + __go_binary_7;
let mut e = Arc::new(GoCell::new(Some(__go_binary_8)));
        return math::float64frombits(Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = { let __tmp_x = b; let __tmp_y = ((1 as u64) << (63 as u64)) as u64; __tmp_x & __tmp_y }; let __tmp_y = { let __tmp_x = { let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 52; __tmp_x << __tmp_y }; __tmp_x | __tmp_y }; let __tmp_y = { let __tmp_x = b; let __tmp_y = 12; __tmp_x >> __tmp_y }; __tmp_x | __tmp_y }))));
    }
}

pub fn bits_of(x: Arc<GoCell<Option<f64>>>) -> u64 {
    if NANS_ARE_ALL_ONE && { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x != __bin_x } {
        return 0x7FF8000000000001;
    }
    math::float64bits(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn float64s() {
    let mut values: Arc<GoCell<Option<Vec<f64>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = edges.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for e in __range_values.iter().copied() {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = values.clone(); let __append_values = vec![
            math::float64frombits(Arc::new(GoCell::new(Some(e.clone())))),
            math::float64frombits(Arc::new(GoCell::new(Some({ let __tmp_x = e; let __tmp_y = ((1 as u64) << (63 as u64)) as u64; __tmp_x | __tmp_y })))),
        ]; let mut __appended: Vec<f64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) })); *values.lock().unwrap() = __slice_header; };
    } }
    { let __range_holder = ofOne.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for f in __range_values.iter() {
        let f = &f.__go_value_clone();
        print!("{}{}", format!("{}", (*f.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", ":".to_string()));
        { let __range_holder = values.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        print!(" {}", format!("{:x}", bits_of(Arc::new(GoCell::new(Some({ let __f_holder = f.direct.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(x)))) }))))));
        if !NANS_ARE_ALL_ONE && { let __tmp_x = x; let __tmp_y = x; __tmp_x != __tmp_y } {
        continue
    }
        {
        let mut v = bits_of(Arc::new(GoCell::new(Some({ let __f_holder = f.value.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(x)))) }))));;
        if {
            let __go_cond_0 = { let __tmp_x = v; let __tmp_y = bits_of(Arc::new(GoCell::new(Some({ let __f_holder = f.direct.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(x)))) })))); __tmp_x != __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = {
                    let __tmp_x = (*Arc::new(GoCell::new(Some({ let __s = &((*f.name.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __tmp_x = (({ let __len = (*f.name.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 2; __tmp_x - __tmp_y }) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap()).clone();
                    let __tmp_y = "32".to_string();
                    __tmp_x != __tmp_y
                };
                __go_cond_1
            } else {
                false
            }
        } {
            print!(" ({} through a value)", format!("{:x}", v));;
        }
    }
    } }
        let (mut r, mut s) = (Arc::new(GoCell::new(Some(random(Arc::new(GoCell::new(Some(88172645463325252 as u64))))))), Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0 as u64))))))));
        for _ in 0..((200000) as i64) {
        { let __recv = s.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = bits_of(Arc::new(GoCell::new(Some({ let __arg_value = { let __f_holder = f.direct.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.near(Arc::new(GoCell::new(Some(1040 as u64))), Arc::new(GoCell::new(Some(24 as u64)))); __result })))) }; __arg_value })))); __arg_value },
            ]))),
        ); __result };
        { let __recv = s.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = bits_of(Arc::new(GoCell::new(Some({ let __arg_value = { let __f_holder = f.direct.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __arg_value = math::float64frombits(Arc::new(GoCell::new(Some({ let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.next(); __result })))); __arg_value })))) }; __arg_value })))); __arg_value },
            ]))),
        ); __result };
    }
        print!("\n  {}\n", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap())));
    } }
    let mut copied: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));let mut fused: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));
    { let __range_holder = values.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __range_holder = values.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for y in __range_values.iter().copied() {
        { let __recv = copied.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                bits_of(Arc::new(GoCell::new(Some(math::copysign(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y)))))))),
            ]))),
        ); __result };
        { let __range_holder = values.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for z in __range_values.iter().copied() {
        { let __recv = fused.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                bits_of(Arc::new(GoCell::new(Some(math::f_m_a(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y))), Arc::new(GoCell::new(Some(z)))))))),
            ]))),
        ); __result };
    } }
    } }
    } }
    print!("Copysign {} FMA {}\n", format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*copied.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))), format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*fused.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))));
    for e in vec![
        [1023 as u64, 1023 as u64],
        [512 as u64, 24 as u64],
        [520 as u64, 60 as u64],
        [1500 as u64, 1980 as u64],
        [30 as u64, 40 as u64],
    ].iter().copied() {
        let (mut r, mut s) = (Arc::new(GoCell::new(Some(random(Arc::new(GoCell::new(Some(88172645463325252 as u64))))))), Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0 as u64))))))));
        for _ in 0..((200000) as i64) {
        let (mut x, mut y, mut z) = ({ let __tuple_value = { let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.near(
    Arc::new(GoCell::new(Some(e[(0) as usize].clone()))),
    Arc::new(GoCell::new(Some(24 as u64))),
); __result }; __tuple_value }, { let __tuple_value = { let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.near(
    Arc::new(GoCell::new(Some(e[(0) as usize].clone()))),
    Arc::new(GoCell::new(Some(24 as u64))),
); __result }; __tuple_value }, { let __tuple_value = { let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.near(
    Arc::new(GoCell::new(Some(e[(1) as usize].clone()))),
    Arc::new(GoCell::new(Some(20 as u64))),
); __result }; __tuple_value });
        { let __recv = s.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                bits_of(Arc::new(GoCell::new(Some(math::f_m_a(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y))), Arc::new(GoCell::new(Some(z)))))))),
                bits_of(Arc::new(GoCell::new(Some(math::f_m_a(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y))), Arc::new(GoCell::new(Some(-((({ let __tmp_x = x; let __tmp_y = y; __tmp_x * __tmp_y })) as f64))))))))),
            ]))),
        ); __result };
    }
        print!("FMA near {}: {}\n", format!("{}", format_slice_values(&e)), format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))));
    }
    println!("{} {} {} {} {} {} {}", { let __text = go_float_string((math::sqrt(Arc::new(GoCell::new(Some(2.0))))) as f64, false); __text }, { let __text = go_float_string((math::sqrt(Arc::new(GoCell::new(Some(-1.0))))) as f64, false); __text }, { let __text = go_float_string((math::floor(Arc::new(GoCell::new(Some(-0.5))))) as f64, false); __text }, { let __text = go_float_string((math::round(Arc::new(GoCell::new(Some(-0.4))))) as f64, false); __text }, { let __text = go_float_string((math::round_to_even(Arc::new(GoCell::new(Some(2.5))))) as f64, false); __text }, { let __text = go_float_string((math::abs(Arc::new(GoCell::new(Some(-3.0))))) as f64, false); __text }, { let __text = go_float_string((math::f_m_a(Arc::new(GoCell::new(Some(0.1))), Arc::new(GoCell::new(Some(10.0))), Arc::new(GoCell::new(Some(-1.0))))) as f64, false); __text });
}

pub fn the_processors_own(x: Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<String>>> {
    let mut own = Arc::new(GoCell::new(Some(0x7FF8000000000000 as u64)));
    if true {
        { let __rhs = ((1 as u64) << (63 as u64)) as u64; let mut guard = own.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() | __rhs); };
    }
    if { let __tmp_x = math::float64bits(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __tmp_y = { let __v = (*own.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some("the processor's own NaN".to_string())));
    }
    Arc::new(GoCell::new(Some(format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))))))))
}

pub fn constants() {
    let mut exact = Arc::new(GoCell::new(Some(Arc::new(move |name: Arc<GoCell<Option<String>>>, x: Arc<GoCell<Option<f64>>>| {
        print!("{}: {} {}\n", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))))), format!("{}", math::signbit(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync>)));
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("half of a NaN".to_string()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = math::na_n(); let __tmp_y = 2.0; __tmp_x / __tmp_y })))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a NaN and 1".to_string()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = math::float64frombits(Arc::new(GoCell::new(Some(0x7FF8000000000123 as u64)))); let __tmp_y = 1.0; __tmp_x + __tmp_y })))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a signaling NaN and 1".to_string()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = math::float64frombits(Arc::new(GoCell::new(Some(0x7FF0000000000123 as u64)))); let __tmp_y = 1.0; __tmp_x + __tmp_y })))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a negative NaN twice".to_string()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = math::float64frombits(Arc::new(GoCell::new(Some(0xFFF8000000000123 as u64)))); let __tmp_y = 2.0; __tmp_x * __tmp_y })))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a wider NaN".to_string()))),
            Arc::new(GoCell::new(Some(math::float32frombits(Arc::new(GoCell::new(Some(0x7FC00123 as u32)))) as f64)))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a wider signaling NaN".to_string()))),
            Arc::new(GoCell::new(Some(math::float32frombits(Arc::new(GoCell::new(Some(0xFF800123 as u32)))) as f64)))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("no NaN".to_string()))),
            Arc::new(GoCell::new(Some({ let __tmp_x = math::float64frombits(Arc::new(GoCell::new(Some(0x3FF8000000000000 as u64)))); let __tmp_y = 2.0; __tmp_x * __tmp_y })))
        )
    };
    print!("a narrower NaN: {}\n", format!("{:x}", math::float32bits(Arc::new(GoCell::new(Some(math::float64frombits(Arc::new(GoCell::new(Some(0x7FF8012300000000 as u64)))) as f32))))));
    print!("a float32 NaN and 1: {}\n", format!("{:x}", math::float32bits(Arc::new(GoCell::new(Some({ let __tmp_x = math::float32frombits(Arc::new(GoCell::new(Some(0xFFC00123 as u32)))); let __tmp_y = 1.0; __tmp_x + __tmp_y }))))));
    let (mut endless, mut none) = (math::inf(Arc::new(GoCell::new(Some(1)))), math::float64frombits(Arc::new(GoCell::new(Some(0 as u64)))));
    println!("{} {}", format!("{}", "Inf - Inf:".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some({ let __tmp_x = endless; let __tmp_y = endless; __tmp_x - __tmp_y })))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "Inf + -Inf:".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some({ let __tmp_x = endless; let __tmp_y = math::inf(Arc::new(GoCell::new(Some(-1)))); __tmp_x + __tmp_y })))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "0 * Inf:".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some({ let __tmp_x = none; let __tmp_y = endless; __tmp_x * __tmp_y })))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "0 / 0:".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some({ let __tmp_x = none; let __tmp_y = none; __tmp_x / __tmp_y })))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "Inf / Inf:".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some({ let __tmp_x = endless; let __tmp_y = endless; __tmp_x / __tmp_y })))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "Sqrt(-1):".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some(math::sqrt(Arc::new(GoCell::new(Some(-1.0)))))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", "Sqrt(-Inf):".to_string()), format!("{}", (*the_processors_own(Arc::new(GoCell::new(Some(math::sqrt(Arc::new(GoCell::new(Some(math::inf(Arc::new(GoCell::new(Some(-1)))))))))))).lock().unwrap().as_ref().unwrap())));
    for x in vec![math::na_n(), math::float64frombits(Arc::new(GoCell::new(Some(0xFFF0000000000123 as u64))))].iter().copied() {
        for f in &{
            let __seq_holder = ofOne.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __tmp_x = (({ let __len = (*ofOne.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 2; __tmp_x - __tmp_y }) as usize;
            let __max = __source_cap;
            __seq.reslice3(__low, __high, __max)
        } {
        let f = &f.__go_value_clone();
        let mut y = { let __f_holder = f.direct.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(x.clone())))) };
        if { let __tmp_x = { let __selector_holder = f.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "Round".to_string(); __tmp_x == __tmp_y } && { let __tmp_x = math::float64bits(Arc::new(GoCell::new(Some(x.clone())))); let __tmp_y = 0xFFF0000000000123 as u64; __tmp_x == __tmp_y } {
        let mut want = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<u64>>>>::from([("amd64".to_string(), Arc::new(GoCell::new(Some(0xFFF0000000000123)))), ("arm64".to_string(), Arc::new(GoCell::new(Some(0xFFF8000000000123))))])))).clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&runtime::G_O_A_R_C_H.to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) })));
        println!("{} {}", format!("{}", "Round leaves a signaling NaN as it is on Intel only:".to_string()), format!("{}", { let __tmp_x = math::float64bits(Arc::new(GoCell::new(Some(y)))); let __tmp_y = { let __v = (*want.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y }));
        continue
    }
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __selector_holder = f.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
                Arc::new(GoCell::new(Some(y)))
            )
        };
    }
    }
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("Sqrt of a constant NaN".to_string()))),
            Arc::new(GoCell::new(Some(math::sqrt(Arc::new(GoCell::new(Some(math::float64frombits(Arc::new(GoCell::new(Some(0xFFF8000000000123 as u64)))))))))))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("Floor of a constant NaN".to_string()))),
            Arc::new(GoCell::new(Some(math::floor(Arc::new(GoCell::new(Some(math::float64frombits(Arc::new(GoCell::new(Some(0xFFF0000000000123 as u64)))))))))))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<f64>>>) -> () + Send + Sync> = exact.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("Copysign of a constant NaN".to_string()))),
            Arc::new(GoCell::new(Some(math::copysign(Arc::new(GoCell::new(Some(math::na_n()))), Arc::new(GoCell::new(Some(-1.0)))))))
        )
    };
}

pub fn integers() {
    let mut words: Arc<GoCell<Option<Vec<u64>>>> = Arc::new(GoCell::new(None));
    for i in 0..((65) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = words.clone(); let __append_values = vec![
            { let __shift_x = 1u64; let __shift_c = (i) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } },
            { let __tmp_x = { let __shift_x = 1u64; let __shift_c = (i) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }; let __tmp_y = 1 as u64; __tmp_x - __tmp_y },
            { let __shift_x = 18446744073709551615u64; let __shift_c = (i) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } },
        ]; let mut __appended: Vec<u64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) })); *words.lock().unwrap() = __slice_header; };
    }
    let mut r = Arc::new(GoCell::new(Some(random(Arc::new(GoCell::new(Some(88172645463325252 as u64)))))));
    for _ in 0..((20000) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = words.clone(); let __append_values = vec![
            { let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.next(); __result },
            { let __shift_x = ({ let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.next(); __result }) as u64; let __shift_c = ((({ let __tmp_x = { let __recv = r.clone(); let __recv_ptr: *mut random = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut random }; let __result = unsafe { &mut *__recv_ptr }.next(); __result }; let __tmp_y = 63 as u64; __tmp_x & __tmp_y }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } },
        ]; let mut __appended: Vec<u64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) })); *words.lock().unwrap() = __slice_header; };
    }
    let mut zeros: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));let mut length: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));let mut ones: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));let mut turned: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));let mut wide: Arc<GoCell<Option<sum>>> = Arc::new(GoCell::new(Some(sum(Arc::new(GoCell::new(Some(0)))))));
    { let __range_holder = words.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, w) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        { let __recv = zeros.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::trailing_zeros(Arc::new(GoCell::new(Some(w as u64)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::trailing_zeros64(Arc::new(GoCell::new(Some(w)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::trailing_zeros32(Arc::new(GoCell::new(Some(w as u32)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::trailing_zeros16(Arc::new(GoCell::new(Some(w as u16)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::trailing_zeros8(Arc::new(GoCell::new(Some(w as u8)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            ]))),
        ); __result };
        { let __recv = length.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::len(Arc::new(GoCell::new(Some(w as u64)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::len64(Arc::new(GoCell::new(Some(w)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::len32(Arc::new(GoCell::new(Some(w as u32)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::len16(Arc::new(GoCell::new(Some(w as u16)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::len8(Arc::new(GoCell::new(Some(w as u8)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::leading_zeros64(Arc::new(GoCell::new(Some(w)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::leading_zeros8(Arc::new(GoCell::new(Some(w as u8)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            ]))),
        ); __result };
        { let __recv = ones.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::ones_count(Arc::new(GoCell::new(Some(w as u64)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::ones_count64(Arc::new(GoCell::new(Some(w)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::ones_count32(Arc::new(GoCell::new(Some(w as u32)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::ones_count16(Arc::new(GoCell::new(Some(w as u16)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::ones_count8(Arc::new(GoCell::new(Some(w as u8)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            ]))),
        ); __result };
        { let __recv = turned.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                math_bits::reverse64(Arc::new(GoCell::new(Some(w)))),
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::reverse32(Arc::new(GoCell::new(Some(w as u32)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::reverse16(Arc::new(GoCell::new(Some(w as u16)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::reverse8(Arc::new(GoCell::new(Some(w as u8)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                math_bits::reverse_bytes64(Arc::new(GoCell::new(Some(w)))),
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::reverse_bytes32(Arc::new(GoCell::new(Some(w as u32)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::reverse_bytes16(Arc::new(GoCell::new(Some(w as u16)))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            ]))),
        ); __result };
        for by in vec![{ let __tmp_x = i; let __tmp_y = 131; __tmp_x % __tmp_y }, { let __tmp_x = -(i); let __tmp_y = 131; __tmp_x % __tmp_y }].iter().copied() {
        { let __recv = turned.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                math_bits::rotate_left64(Arc::new(GoCell::new(Some(w))), Arc::new(GoCell::new(Some(by.clone())))),
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::rotate_left32(Arc::new(GoCell::new(Some(w as u32))), Arc::new(GoCell::new(Some(by.clone())))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::rotate_left16(Arc::new(GoCell::new(Some(w as u16))), Arc::new(GoCell::new(Some(by.clone())))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
                { let __arg_value = (*Arc::new(GoCell::new(Some(math_bits::rotate_left8(Arc::new(GoCell::new(Some(w as u8))), Arc::new(GoCell::new(Some(by.clone())))) as u64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            ]))),
        ); __result };
    }
        let mut v = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = words.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __tmp_x = { let __tmp_x = i; let __tmp_y = 7; __tmp_x * __tmp_y }; let __tmp_y = 3; __tmp_x + __tmp_y }) as i64); let __tmp_y = (({ let __len = (*words.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); i64::wrapping_rem(__tmp_x, __tmp_y) }) as usize].clone() })));
        let (mut high, mut low) = math_bits::mul64(Arc::new(GoCell::new(Some(w))), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        let (mut plus, mut carried) = math_bits::add64(Arc::new(GoCell::new(Some(w))), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __tmp_x = w; let __tmp_y = 1 as u64; __tmp_x & __tmp_y }))));
        let (mut minus, mut borrowed) = math_bits::sub64(Arc::new(GoCell::new(Some(w))), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as u64; __tmp_x & __tmp_y }))));
        { let __recv = wide.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(
            Arc::new(GoCell::new(Some(vec![
                high,
                low,
                plus,
                carried,
                minus,
                borrowed,
            ]))),
        ); __result };
        if { let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0 as u64; __tmp_x != __tmp_y } {
        let (mut __go_mv_1_0, mut __go_mv_1_1) = math_bits::div64(Arc::new(GoCell::new(Some({ let __tmp_x = w; let __tmp_y = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x % __tmp_y }))), Arc::new(GoCell::new(Some(high))), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        { let __recv = wide.clone(); let __recv_ptr: *mut sum = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut sum }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some(vec![__go_mv_1_0, __go_mv_1_1])))); __result };
    }
    } }
    print!("TrailingZeros {} Len {} OnesCount {}\n", format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*zeros.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))), format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*length.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))), format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*ones.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))));
    print!("Reverse and RotateLeft {} Mul64, Add64, Sub64 and Div64 {}\n", format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*turned.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))), format!("{}", format!("{:x}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*wide.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as u64))).lock().unwrap().as_ref().unwrap()))));
    for c in vec![[1 as u64, 2 as u64, 0 as u64], [5 as u64, 0 as u64, 5 as u64]].iter().copied() {
        let c_closure_clone = c.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let c_defer_captured = c_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", "Div64".to_string()), format!("{}", format_slice_values(&c)), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let (mut __go_mv_2_0, mut __go_mv_2_1) = math_bits::div64(Arc::new(GoCell::new(Some(c_closure_clone[(0) as usize].clone()))), Arc::new(GoCell::new(Some(c_closure_clone[(1) as usize].clone()))), Arc::new(GoCell::new(Some(c_closure_clone[(2) as usize].clone()))));
println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    __go_init_all();
    float64s();
    constants();
    integers();
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub direct: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>>>>,
    pub value: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> f64 + Send + Sync>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.direct.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            direct: __go_clone_1_0,
            value: __go_clone_2_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            direct: __go_default_1_0,
            value: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", "<func>");
        let __go_fmt_2 = format!("{}", "<func>");
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
