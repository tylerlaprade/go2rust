#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;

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
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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

pub(crate) const LIMIT: i64 = 3;


#[derive(Debug, Clone)]
pub struct Account {
    pub owner: Arc<GoCell<Option<String>>>,
    pub cents: Arc<GoCell<Option<i64>>>,
}

impl Account {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.owner.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.cents.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            owner: __go_clone_0_0,
            cents: __go_clone_1_0,
        }
    }
}


impl Default for Account {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            owner: __go_default_0_0,
            cents: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.owner.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.cents.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Account {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.owner.lock().unwrap().as_ref().cloned() }; let __right = { other.owner.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.cents.lock().unwrap().as_ref().cloned() }; let __right = { other.cents.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Shower: std::fmt::Display + Any {
    fn __go_clone_box_shower(&self) -> Box<dyn Shower + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shower(&self, other: &(dyn Shower + Send + Sync)) -> bool;
    fn show(&self, prefix: Arc<GoCell<Option<String>>>, _: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Shower + Send + Sync> {
    fn clone(&self) -> Self {
        Shower::__go_clone_box_shower(self.as_ref())
    }
}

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


#[derive(Clone)]
pub struct Holder {
    pub shower: Arc<GoCell<Option<Box<dyn Shower + Send + Sync>>>>,
    pub at: Arc<GoCell<Option<Account>>>,
    pub limit: Arc<GoCell<Option<Celsius>>>,
}

impl Holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.shower.clone();
        let __go_clone_1_0 = { let __guard = self.at.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = { let __guard = self.limit.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            shower: __go_clone_0_0,
            at: __go_clone_1_0,
            limit: __go_clone_2_0,
        }
    }
}


impl Default for Holder {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Account::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(0.0)))))));
        Self {
            shower: __go_default_0_0,
            at: __go_default_1_0,
            limit: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.shower.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.at.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.limit.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone)]
pub struct Pair__string__int {
    pub key: Arc<GoCell<Option<String>>>,
    pub value: Arc<GoCell<Option<i64>>>,
}

impl Pair__string__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.key.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            key: __go_clone_0_0,
            value: __go_clone_1_0,
        }
    }
}


impl Default for Pair__string__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            key: __go_default_0_0,
            value: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__string__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.key.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct rot {
    pub by: Arc<GoCell<Option<i32>>>,
}

impl rot {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.by.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            by: __go_clone_0_0,
        }
    }
}


impl Default for rot {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            by: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for rot {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.by.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Account {
    pub fn deposit(&mut self, cents: Arc<GoCell<Option<i64>>>) -> i64 {
        { let __target = self.cents.clone(); let __rhs = (*cents.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        return (*self.cents.lock().unwrap().as_ref().unwrap());
    }

    pub fn owner(&self) -> Arc<GoCell<Option<String>>> {
        if false {
        return Arc::new(GoCell::new(Some("nobody".to_string())));
    }
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.owner.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }

    pub fn show(&self, prefix: Arc<GoCell<Option<String>>>, _: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        let mut more = Arc::new(GoCell::new((*more.lock().unwrap()).clone()));
        return Arc::new(GoCell::new(Some(format!("{}{}{} {}", format!("{}", { let __v = (*prefix.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*self.owner.lock().unwrap().as_ref().unwrap())), format!("{}", (*self.cents.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice(&more))))));
    }

    pub fn same(&self, a_: Arc<GoCell<Option<String>>>, r: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*self.owner.clone().lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", { let __v = (*a_.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        })));
    }

    pub fn limit(&self, limit: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = (*self.cents.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*limit.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64; __tmp_x + __tmp_y };
    }

    pub fn stop(&self) {
        println!("{} {} {}", format!("{}", "recovered".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", (*self.owner.lock().unwrap().as_ref().unwrap())));
    }
}

impl Shower for Account {
    fn show(&self, prefix: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        Account::show(self, prefix, __arg1, more)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn Shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shower(&self, other: &(dyn Shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Account>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct AccountPtr(pub Arc<GoCell<Option<Account>>>);

impl std::fmt::Display for AccountPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Shower for AccountPtr {
    fn show(&self, prefix: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Account = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Account };
        let __recv = unsafe { &*__recv_ptr };
        Account::show(__recv, prefix, __arg1, more)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn Shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shower(&self, other: &(dyn Shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AccountPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Celsius {
    pub fn above(&self, limit: Arc<GoCell<Option<Celsius>>>) -> bool {
        return { let __tmp_x = ({ let __v = (*self.0.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*limit.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x > __tmp_y };
    }
}

impl Pair__string__int {
    pub fn with(&self, value: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, i64) {
        return ({ let __return_value_0 = Arc::new(GoCell::new(Some({ let __selector_holder = self.key.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); __return_value_0 }, { let __v = (*value.lock().unwrap().as_ref().unwrap()).clone(); __v });
    }

    pub fn set(&mut self, value: Arc<GoCell<Option<i64>>>) {
        { let new_val = value.lock().unwrap().as_ref().unwrap().clone(); *self.value.lock().unwrap() = Some(new_val); };
    }
}

impl rot {
    pub fn turn(&mut self, x: Arc<GoCell<Option<i32>>>) -> i32 {
        { let __target = self.by.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*self.by.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
    }
}

impl Holder {
    pub fn show(&self, _arg0: Arc<GoCell<Option<String>>>, _arg1: Arc<GoCell<Option<i64>>>, _arg2: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        let embedded = self.shower.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.show(_arg0, _arg1, _arg2)
    }
}

impl Shower for Holder {
    fn show(&self, prefix: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        Holder::show(self, prefix, __arg1, more)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn Shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shower(&self, other: &(dyn Shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Holder>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct HolderPtr(pub Arc<GoCell<Option<Holder>>>);

impl std::fmt::Display for HolderPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Shower for HolderPtr {
    fn show(&self, prefix: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Holder = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Holder };
        let __recv = unsafe { &*__recv_ptr };
        Holder::show(__recv, prefix, __arg1, more)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn Shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shower(&self, other: &(dyn Shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<HolderPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };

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

pub fn stops(mut a: Arc<GoCell<Option<Account>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut stop = Arc::new(GoCell::new(Some({ let __recv = a.clone(); Arc::new(move || { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.stop() }) as Arc<dyn Fn() -> () + Send + Sync> })));
        let stop_defer_captured = Arc::new(GoCell::new((*stop.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        { let new_val = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("later".to_string()))), ..Default::default() }))).clone(); a = new_val; };
        std::panic::panic_any(Box::new("stopped".to_string()) as Box<dyn Any + Send + Sync>);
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

pub fn deferred() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut a = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("first".to_string()))), ..Default::default() })));
        let mut v = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(1.0 as f64)))))));
        let a_defer_captured = a.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = a_defer_captured.clone(); let __recv_ptr: *const Account = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Account }; let __result = unsafe { &*__recv_ptr }.stop(); __result };
    }));
        let v_defer_captured = v.clone(); let __defer_arg_0 = (*v_defer_captured.lock().unwrap().as_ref().unwrap()).above.clone(); __defer_stack.push(Box::new(move || {
        (move |f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync>>>>| {
        println!("{} {}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(1.0)))))))
            )
        }), format!("{}", { let __v = (*v_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        })(__defer_arg_0);
    }));
        { let new_val = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("second".to_string()))), ..Default::default() }))).clone(); a = new_val; };
        { let new_val = Celsius(Arc::new(GoCell::new(Some(5.0)))); *v.lock().unwrap() = Some(new_val); };
        let mut done = GoChannel::<i64>::new();
        let done_thread = done.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some({ let __recv = a.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.deposit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> }))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __closure = move |f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>| {
            { let __send_chan = &done_thread; let __send_value = {
                let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
                (__f)(
                    Arc::new(GoCell::new(Some(1)))
                )
            }; __send_chan.send(__send_value); };
        };
        __closure(__go_arg_0);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        { let __go_print_arg_1 = Arc::new(GoCell::new(Some(done.recv().unwrap_or_default()))); let __go_print_value = println!("{} {} {}", format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).owner.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };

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

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut a = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("Ada".to_string()))), cents: Arc::new(GoCell::new(Some(5))), ..Default::default() })));
    let (mut deposit, mut owner) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = a.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.deposit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = a.clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.owner() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> }))); __tuple_value });
    { let new_val = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("Bob".to_string()))), ..Default::default() }))).clone(); a = new_val; };
    println!("{} {} {}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = deposit.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(10)))
        )
    }), format!("{}", (*{
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = owner.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).cents.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut v = Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("Eve".to_string()))), cents: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    let (mut show, mut same) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<Vec<String>>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.show(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.same(__arg0, __arg1) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> }))); __tuple_value });
    {
        let __tmp_0 = "Mallory".to_string();
        let __tmp_1 = 2;
        *(*v.lock().unwrap().as_ref().unwrap()).owner.lock().unwrap() = Some(__tmp_0);
        *(*v.lock().unwrap().as_ref().unwrap()).cents.lock().unwrap() = Some(__tmp_1);
    };
    println!("{} {} {}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = show.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some("p".to_string()))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(None)))
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = show.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some("p".to_string()))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(vec!["x".to_string(), "y".to_string()]))))
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = same.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a".to_string()))),
            Arc::new(GoCell::new(Some("r".to_string())))
        )
    }.lock().unwrap().as_ref().unwrap())));
    let mut c = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(20.0 as f64)))))));
    let mut above = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<Celsius>>>| -> bool { let mut __recv = __recv.clone(); __recv.above(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync> })));
    { let new_val = Celsius(Arc::new(GoCell::new(Some(1.0)))); *c.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync> = above.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(10.0)))))))
        )
    }), format!("{}", { let __recv = c.clone(); let __recv_ptr: *const Celsius = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Celsius }; let __result = unsafe { &*__recv_ptr }.above(Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(10.0)))))))); __result }));
    { let new_val = Arc::new(GoCell::new(None)); a = new_val; };
    { let new_val = { let __recv = a.clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.owner() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> }; *owner.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", (*{
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = owner.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.lock().unwrap().as_ref().unwrap())));
    let a_closure_clone = a.clone(); r#try(
        Arc::new(GoCell::new(Some("nil by value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __field = (*a_closure_clone.lock().unwrap().as_ref().unwrap()).show.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut s: Arc<GoCell<Option<Box<dyn Shower + Send + Sync>>>> = Arc::new(GoCell::new(None));
    let s_closure_clone = s.clone(); r#try(
        Arc::new(GoCell::new(Some("nil interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __field = (*s_closure_clone.lock().unwrap().as_ref().unwrap()).show.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Shower + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *s.lock().unwrap() = __iface_value; };
    let mut fromInterface = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<Vec<String>>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.show(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> })));
    *s.lock().unwrap() = None;
    println!("{}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = fromInterface.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some("i".to_string()))), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(vec!["z".to_string()]))))
    }.lock().unwrap().as_ref().unwrap())));
    let mut h = {
        let __owner = Arc::new(GoCell::new(Some(Holder {
            shower: Arc::new(GoCell::new(Some(Box::new(Account { owner: Arc::new(GoCell::new(Some("held".to_string()))), ..Default::default() }) as Box<dyn Shower + Send + Sync>))),
            at: Arc::new(GoCell::new(Some(Account { owner: Arc::new(GoCell::new(Some("at".to_string()))), ..Default::default() }))),
            limit: Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(7.0))))))),
            ..Default::default()
        })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().shower.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    let (mut promoted, mut inside, mut limitOf) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<Vec<String>>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.show(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = (*h.lock().unwrap().as_ref().unwrap()).at.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Account }; unsafe { &mut *__recv_ptr }.deposit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let mut __recv = { let __selector_holder = (*h.lock().unwrap().as_ref().unwrap()).limit.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; Arc::new(move |__arg0: Arc<GoCell<Option<Celsius>>>| -> bool { let mut __recv = __recv.clone(); __recv.above(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync> }))); __tuple_value });
    {
        let __tmp_0 = Account { owner: Arc::new(GoCell::new(Some("other".to_string()))), ..Default::default() };
        let __tmp_1 = Celsius(Arc::new(GoCell::new(Some(9.0))));
        *(*h.lock().unwrap().as_ref().unwrap()).shower.lock().unwrap() = Some(__tmp_0);
        *(*h.lock().unwrap().as_ref().unwrap()).limit.lock().unwrap() = Some(__tmp_1 as f64);
    };
    { let __go_print_arg_2 = {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = promoted.lock().unwrap().as_ref().unwrap().clone();
    (__f)(Arc::new(GoCell::new(Some("h".to_string()))), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(None)))
}; let __go_print_arg_3 = {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = inside.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some(4)))
    )
}; let __go_print_arg_4 = {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<Celsius>>>) -> bool + Send + Sync> = limitOf.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(8.0)))))))
    )
}; let __go_print_value = println!("{} {} {} {}", format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_3), format!("{}", (*(*(*h.lock().unwrap().as_ref().unwrap()).at.lock().unwrap().as_ref().unwrap()).cents.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_4)); __go_print_value };
    { let new_val = Arc::new(GoCell::new(None)); h = new_val; };
    let h_closure_clone = h.clone(); r#try(
        Arc::new(GoCell::new(Some("nil holder".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __field = (*h_closure_clone.lock().unwrap().as_ref().unwrap()).show.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut p = Arc::new(GoCell::new(Some(Pair__string__int { key: Arc::new(GoCell::new(Some("k".to_string()))), value: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    let (mut with, mut set) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> (Arc<GoCell<Option<String>>>, i64) { let mut __recv = __recv.clone(); __recv.with(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, i64) + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = p.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { let __recv_ptr: *mut Pair__string__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Pair__string__int }; unsafe { &mut *__recv_ptr }.set(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))); __tuple_value });
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = set.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(8)))
        )
    };
    { let new_val = "changed".to_string(); *(*p.lock().unwrap().as_ref().unwrap()).key.lock().unwrap() = Some(new_val); };
    let (mut k, mut n) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, i64) + Send + Sync> = with.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(2)))
        )
    };
    println!("{} {} {}", format!("{}", { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", n), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut b = Arc::new(GoCell::new(Some(Account { cents: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    println!("{} {}", format!("{}", { let __recv = b.clone(); let __recv_ptr: *const Account = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Account }; let __result = unsafe { &*__recv_ptr }.limit(Arc::new(GoCell::new(Some(3)))); __result }), format!("{}", (*strings::map(Arc::new(GoCell::new(Some({ let __arg_value = { let __recv = Arc::new(GoCell::new(Some(rot::default()))); Arc::new(move |__arg0: Arc<GoCell<Option<i32>>>| -> i32 { let __recv_ptr: *mut rot = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut rot }; unsafe { &mut *__recv_ptr }.turn(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i32>>>) -> i32 + Send + Sync> }; __arg_value }))), Arc::new(GoCell::new(Some("abc".to_string())))).lock().unwrap().as_ref().unwrap())));
    let (mut express, mut dynamic, mut pointer) = ({ let __tuple_value = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Account>>>, __arg1: Arc<GoCell<Option<String>>>, __arg2: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).same(__arg1, __arg2); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Account>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn Shower + Send + Sync>>>>, __arg1: Arc<GoCell<Option<String>>>, __arg2: Arc<GoCell<Option<i64>>>, __arg3: Arc<GoCell<Option<Vec<String>>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).show(__arg1, __arg2, __arg3); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Shower + Send + Sync>>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some(Arc::new(move |
    __arg0: Arc<GoCell<Option<Account>>>,
    __arg1: Arc<GoCell<Option<i64>>>
| -> i64 {
    {
        let __recv = __arg0.clone();
        let __recv_ptr: *mut Account = {
            let mut __recv_guard = __recv.lock().unwrap();
            __recv_guard.as_mut().unwrap() as *mut Account
        };
        let __result = unsafe { &mut *__recv_ptr }.deposit(__arg1);
        __result
    }
}) as Arc<dyn Fn(Arc<GoCell<Option<Account>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))); __tuple_value });
    println!("{} {} {} {}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Account>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = express.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
            Arc::new(GoCell::new(Some("1".to_string()))),
            Arc::new(GoCell::new(Some("2".to_string())))
        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Shower + Send + Sync>>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = dynamic.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Shower + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("d".to_string()))), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(None)))
    }.lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Account>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = pointer.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            b.clone(),
            Arc::new(GoCell::new(Some(6)))
        )
    }), format!("{}", (*{
        let __recv = (Holder { shower: Arc::new(GoCell::new(Some(Box::new((*v.lock().unwrap().as_ref().unwrap()).__go_value_clone()) as Box<dyn Shower + Send + Sync>))), ..Default::default() });
        let __result = __recv.show(
            Arc::new(GoCell::new(Some("e".to_string()))),
            Arc::new(GoCell::new(Some(1))),
            Arc::new(GoCell::new(Some(vec![]))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap())));
    stops(b.clone());
    deferred();
}

pub fn __go_nil_recv_account_owner(a: Arc<GoCell<Option<Account>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*a.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("nobody".to_string())));
    }
    return Arc::new(GoCell::new(Some({ let __selector_holder = (*a.lock().unwrap().as_ref().unwrap()).owner.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
}

impl GoValueClone for Account {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__string__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for rot {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
