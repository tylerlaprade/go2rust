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

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    go_clone_registered_any(value)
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

#[derive(Clone, Debug)]
struct GoOnce {
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
    m: std::sync::Arc<std::sync::Mutex<()>>,
}

impl GoOnce {
    fn new() -> Self {
        GoOnce {
            done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            m: std::sync::Arc::new(std::sync::Mutex::new(())),
        }
    }

    // Go's Once: the first caller runs f while it holds m, so no call
    // returns before f has finished, and f counts as done even if it
    // panics.
    fn r#do<F>(&self, mut f: F)
    where
        F: FnMut(),
    {
        if self.done.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let _running = self.m.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !self.done.load(std::sync::atomic::Ordering::Acquire) {
            struct MarkDone<'a>(&'a std::sync::atomic::AtomicBool);
            impl Drop for MarkDone<'_> {
                fn drop(&mut self) {
                    self.0.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            let _mark = MarkDone(&self.done);
            f();
        }
    }
}

impl Default for GoOnce {
    fn default() -> Self {
        Self::new()
    }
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
    if val.is::<GoNilAny>() { return "<nil>" }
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

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
        || __value.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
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
    use super::{format_any, __go_type_name, go_format_is_text, go_format_named_basic_value, go_format_fields_value, go_format_elements, GoFormatNil, GoNilAny};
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
    value.is::<GoFormatNil>() || value.is::<GoNilAny>()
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

// go_sprintf for f(format, args...), where the arguments are a slice.
pub(super) fn go_sprintf_spread(format: &str, args: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>, wraps: bool) -> String {
    let guard = args.lock().unwrap();
    go_sprintf(format, guard.as_deref().unwrap_or(&[]), wraps)
}
}
use __go_runtime_format::{go_sprintf, go_sprintf_spread};

#[derive(Clone)]
pub struct world {
    pub r: Arc<GoCell<Option<math_rand_v2::r#mod::Rand>>>,
    pub b: Arc<GoCell<Option<strings::builder::Builder>>>,
    pub left: Arc<GoCell<Option<i64>>>,
    pub stacks: Arc<GoCell<Option<bool>>>,
    pub id: Arc<GoCell<Option<i64>>>,
}

impl world {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r.clone();
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = { let __guard = self.left.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.stacks.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = { let __guard = self.id.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            r: __go_clone_0_0,
            b: __go_clone_1_0,
            left: __go_clone_2_0,
            stacks: __go_clone_3_0,
            id: __go_clone_4_0,
        }
    }
}


impl Default for world {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(false)));
        let __go_default_4_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            r: __go_default_0_0,
            b: __go_default_1_0,
            left: __go_default_2_0,
            stacks: __go_default_3_0,
            id: __go_default_4_0,
        }
    }
}

impl std::fmt::Display for world {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.left.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.stacks.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_4 = format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4)
    }
}


pub trait catcher: std::fmt::Display + Any {
    fn __go_clone_box_catcher(&self) -> Box<dyn catcher + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_catcher(&self, other: &(dyn catcher + Send + Sync)) -> bool;
    fn stop(&self, w: Arc<GoCell<Option<world>>>);
}

impl Clone for Box<dyn catcher + Send + Sync> {
    fn clone(&self) -> Self {
        catcher::__go_clone_box_catcher(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct value {
    pub id: Arc<GoCell<Option<i64>>>,
}

impl value {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.id.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            id: __go_clone_0_0,
        }
    }
}


impl Default for value {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            id: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for value {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.id.lock().unwrap().as_ref().cloned() }; let __right = { other.id.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct outer {
    pub value: Arc<GoCell<Option<value>>>,
}

impl outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            value: __go_clone_0_0,
        }
    }
}


impl Default for outer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(value::default())));
        Self {
            value: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for outer {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.value.lock().unwrap().as_ref().cloned() }; let __right = { other.value.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


impl world {
    pub fn say(&self, format: Arc<GoCell<Option<String>>>, args: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) {
        let mut args = Arc::new(GoCell::new((*args.lock().unwrap()).clone()));
        (*self.b.clone().lock().unwrap().as_mut().unwrap()).write_string(Arc::new(GoCell::new(Some(format!("{}", go_sprintf_spread(&(*format.lock().unwrap().as_ref().unwrap()).clone(), &args, false))))));
        if (*self.stacks.clone().lock().unwrap().as_ref().unwrap()) {
        let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (400) as usize])));
        let mut frames = runtime::callers_frames(Arc::new(GoCell::new(Some({
            let __seq_holder = pcs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (runtime::callers(2, pcs.clone())) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))));
        loop {
        let (mut f, mut more) = { let __recv = frames.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result };
        let (mut name, mut ours) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("main.".to_string()))));
    if ours {
            { let __recv = self.b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some(format!("{}{}", " ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); __result };
        } else if { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "runtime.gopanic".to_string(); __tmp_x == __tmp_y } || { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "runtime.Goexit".to_string(); __tmp_x == __tmp_y } {
            { let __recv = self.b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some(format!("{}{}", " ".to_string(), (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()))))); __result };
        }
        if !more {
        break
    }
    }
    }
        { let __recv = self.b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('\n' as u8) as u8)))); __result };
    }

    pub fn next(&mut self) -> i64 {
        { let __target = self.id.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return (*self.id.lock().unwrap().as_ref().unwrap());
    }

    pub fn step(&mut self) {
        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        if { let __tmp_x = (*{ let __field = (*w.lock().unwrap().as_ref().unwrap()).left.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x <= __tmp_y } {
        return;
    }
        { let __target = (*w.lock().unwrap().as_ref().unwrap()).left.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
        let mut n = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(24)))); __result };
    { let _switch_val = n;
    if _switch_val == (0) || _switch_val == (1) || _switch_val == (2) {
            let mut id = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result };
            { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("panic %d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id) as Box<dyn Any + Send + Sync>])))); __result };
            std::panic::panic_any(Box::new(id) as Box<dyn Any + Send + Sync>);
        } else if _switch_val == (3) {
            if { let __tmp_x = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("goexit".to_string()))), Arc::new(GoCell::new(Some(vec![])))); __result };
        runtime::goexit();
    }
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
        } else if _switch_val == (4) || _switch_val == (5) || _switch_val == (6) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.recovers(); __result };
        } else if _switch_val == (7) || _switch_val == (8) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.defers(); __result };
        } else if _switch_val == (9) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.named(); __result };
        } else if _switch_val == (10) || _switch_val == (11) {
            { let __method_args = (
    Arc::new(GoCell::new(Some("ranged %d".to_string()))),
    Arc::new(GoCell::new(Some(vec![
        Box::new({ let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.ranges(); __result }) as Box<dyn Any + Send + Sync>,
    ]))),); { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(__method_args.0, __method_args.1); __result } };
        } else if _switch_val == (12) {
            { let __method_args = (
    Arc::new(GoCell::new(Some("result %d".to_string()))),
    Arc::new(GoCell::new(Some(vec![
        Box::new({ let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.result(); __result }) as Box<dyn Any + Send + Sync>,
    ]))),); { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(__method_args.0, __method_args.1); __result } };
        } else if _switch_val == (13) {
            let mut once = GoOnce::new();
            { let __once = once.clone(); __once.r#do({ let __once_func = { let __recv = w.clone(); Arc::new(move || { let __recv_ptr = go_hint_receiver_mut(&__recv); unsafe { &mut *__recv_ptr }.steps() }) as Arc<dyn Fn() -> () + Send + Sync> }; move || __once_func() }) };
            { let __once = once.clone(); __once.r#do(|| {
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("never twice".to_string()))), Arc::new(GoCell::new(Some(vec![])))); __result };
    }); };
        } else if _switch_val == (14) {
            runtime::gosched();
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
        } else if _switch_val == (15) {
            { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
                Arc::new(GoCell::new(Some("wrong depth %v".to_string()))),
                Arc::new(GoCell::new(Some(vec![
                    { let __any_holder = helper().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
                ]))),
            ); __result };
        } else if _switch_val == (16) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.direct(); __result };
        } else if _switch_val == (17) {
            { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.nil_read(); __result };
        } else if _switch_val == (18) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.method(); __result };
        } else if _switch_val == (19) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.returns(); __result };
        } else if _switch_val == (20) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.repanics(); __result };
        } else if _switch_val == (21) {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.pulls(); __result };
        } else {
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
        }
    }
        } else {
        if { let __tmp_x = (*self.left.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x <= __tmp_y } {
        return;
    }
        { let __target = self.left.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
        let mut n = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(24)))); __result };
    { let _switch_val = n;
    if _switch_val == (0) || _switch_val == (1) || _switch_val == (2) {
            let mut id = self.next();
            self.say(Arc::new(GoCell::new(Some("panic %d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id) as Box<dyn Any + Send + Sync>]))));
            std::panic::panic_any(Box::new(id) as Box<dyn Any + Send + Sync>);
        } else if _switch_val == (3) {
            if { let __tmp_x = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        self.say(Arc::new(GoCell::new(Some("goexit".to_string()))), Arc::new(GoCell::new(Some(vec![]))));
        runtime::goexit();
    }
            self.steps();
        } else if _switch_val == (4) || _switch_val == (5) || _switch_val == (6) {
            self.recovers();
        } else if _switch_val == (7) || _switch_val == (8) {
            self.defers();
        } else if _switch_val == (9) {
            self.named();
        } else if _switch_val == (10) || _switch_val == (11) {
            { let __method_arg0 = Arc::new(GoCell::new(Some("ranged %d".to_string()))); self.say(__method_arg0, Arc::new(GoCell::new(Some(vec![Box::new(self.ranges()) as Box<dyn Any + Send + Sync>])))) };
        } else if _switch_val == (12) {
            { let __method_arg0 = Arc::new(GoCell::new(Some("result %d".to_string()))); self.say(__method_arg0, Arc::new(GoCell::new(Some(vec![Box::new(self.result()) as Box<dyn Any + Send + Sync>])))) };
        } else if _switch_val == (13) {
            let mut once = GoOnce::new();
            { let __once = once.clone(); __once.r#do(|| { self.steps(); }); };
            { let __once = once.clone(); __once.r#do(|| {
        self.say(Arc::new(GoCell::new(Some("never twice".to_string()))), Arc::new(GoCell::new(Some(vec![]))));
    }); };
        } else if _switch_val == (14) {
            runtime::gosched();
            self.steps();
        } else if _switch_val == (15) {
            self.say(
                Arc::new(GoCell::new(Some("wrong depth %v".to_string()))),
                Arc::new(GoCell::new(Some(vec![
                    { let __any_holder = helper().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
                ]))),
            );
        } else if _switch_val == (16) {
            self.direct();
        } else if _switch_val == (17) {
            self.nil_read();
        } else if _switch_val == (18) {
            self.method();
        } else if _switch_val == (19) {
            self.returns();
        } else if _switch_val == (20) {
            self.repanics();
        } else if _switch_val == (21) {
            self.pulls();
        } else {
            self.steps();
        }
    }
        }
    }

    pub fn steps(&mut self) {
        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        for _ in 0..(({ let __range_len = { let __tmp_x = 1; let __tmp_y = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; __tmp_x + __tmp_y }; __range_len }) as i64) {
        { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }
        } else {
        for _ in 0..(({ let __range_len = { let __tmp_x = 1; let __tmp_y = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; __tmp_x + __tmp_y }; __range_len }) as i64) {
        self.step();
    }
        }
    }

    pub fn recovers(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result };
            let id_defer_captured = id.clone(); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("r%d in".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>])))); __result };
        if { let __tmp_x = { let __recv = (*w_defer_captured.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("r%d got %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
        if { let __tmp_x = { let __recv = (*w_defer_captured.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
    }
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("r%d out".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>])))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = self.next();
            let id_defer_captured = id.clone(); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        w_defer_captured.say(Arc::new(GoCell::new(Some("r%d in".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>]))));
        if { let __tmp_x = { let __recv = w_defer_captured.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        w_defer_captured.step();
    }
        w_defer_captured.say(
            Arc::new(GoCell::new(Some("r%d got %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
        if { let __tmp_x = { let __recv = w_defer_captured.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        w_defer_captured.steps();
    }
        w_defer_captured.say(Arc::new(GoCell::new(Some("r%d out".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            self.steps();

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
    }

    pub fn defers(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result };
            for i in 0..(({ let __range_len = { let __tmp_x = 1; let __tmp_y = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; __tmp_x + __tmp_y }; __range_len }) as i64) {
        let i_defer_captured = i.clone(); let id_defer_captured = id.clone(); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("d%d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>, Box::new(i_defer_captured) as Box<dyn Any + Send + Sync>])))); __result };
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }
    }
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = self.next();
            for i in 0..(({ let __range_len = { let __tmp_x = 1; let __tmp_y = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; __tmp_x + __tmp_y }; __range_len }) as i64) {
        let i_defer_captured = i.clone(); let id_defer_captured = id.clone(); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        w_defer_captured.say(Arc::new(GoCell::new(Some("d%d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>, Box::new(i_defer_captured) as Box<dyn Any + Send + Sync>]))));
        w_defer_captured.step();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        self.step();
    }
    }
            self.steps();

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
    }

    pub fn catch(&mut self, id: Arc<GoCell<Option<i64>>>, again: Arc<GoCell<Option<bool>>>) {
        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("c%d helper %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value },
                { let __any_holder = helper().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
        let mut v = go_recover();
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("c%d got %v".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }])))); __result };
        if { let __v = (*again.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("c%d again %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value },
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
        { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }
        } else {
        self.say(
            Arc::new(GoCell::new(Some("c%d helper %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value },
                { let __any_holder = helper().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
        let mut v = go_recover();
        self.say(Arc::new(GoCell::new(Some("c%d got %v".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }]))));
        if { let __v = (*again.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        self.say(
            Arc::new(GoCell::new(Some("c%d again %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = Box::new({ let __arg_holder = id.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value },
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
        self.step();
    }
        }
    }

    pub fn named(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result };
            let mut __go_call_arg_1 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y })));
    let __go_call_arg_1_defer_captured = Arc::new(GoCell::new((*__go_call_arg_1.lock().unwrap()).clone())); let id_defer_captured = id.clone(); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.catch(Arc::new(GoCell::new(Some(id_defer_captured))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_1_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    }));
            let id_defer_captured = id.clone(); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("n%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>])))); __result };
    }));
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = self.next();
            let mut __go_call_arg_2 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y })));
    let __go_call_arg_2_defer_captured = Arc::new(GoCell::new((*__go_call_arg_2.lock().unwrap()).clone())); let id_defer_captured = id.clone(); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        w_defer_captured.catch(Arc::new(GoCell::new(Some(id_defer_captured))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_2_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }));
            let id_defer_captured = id.clone(); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        w_defer_captured.say(Arc::new(GoCell::new(Some("n%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>]))));
    }));
            self.steps();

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
    }

    pub fn direct(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
    }));
            __defer_stack.push(Box::new(move || {
        go_recover();
    }));
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        w_defer_captured.steps();
    }));
            __defer_stack.push(Box::new(move || {
        go_recover();
    }));
            self.steps();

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
    }

    pub fn nil_read(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        w_defer_captured.say(
            Arc::new(GoCell::new(Some("nil %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut p: Arc<GoCell<Option<world>>> = Arc::new(GoCell::new(None));
            { let __target = self.id.clone(); let __rhs = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).left.clone(); __field }.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };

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

    pub fn method(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c: Arc<GoCell<Option<Box<dyn catcher + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(value { id: Arc::new(GoCell::new(Some({ let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }))), ..Default::default() }) as Box<dyn catcher + Send + Sync>)));
            { let _switch_val = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result };
    if _switch_val == (0) {
            let c_defer_captured = Arc::new(GoCell::new((*c.lock().unwrap()).clone())); if c_defer_captured.lock().unwrap().is_none() { panic!("runtime error: invalid memory address or nil pointer dereference"); } let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = (*c_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.stop(w_defer_captured.clone()); __result };
    }));
        } else if _switch_val == (1) {
            let mut f = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<world>>>| { let mut __recv = __recv.clone(); __recv.stop(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<world>>>) -> () + Send + Sync> })));
            let f_defer_captured = Arc::new(GoCell::new((*f.lock().unwrap()).clone())); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<world>>>) -> () + Send + Sync> = f_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                w_defer_captured.clone()
            )
        };
    }));
        } else if _switch_val == (2) {
            let mut __go_call_arg_3 = Arc::new(GoCell::new(Some(value { id: Arc::new(GoCell::new(Some({ let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }))), ..Default::default() })));
    let __go_call_arg_3_defer_captured = { let __captured_value = (*__go_call_arg_3.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__captured_value)) }; let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __f = Arc::new(move |__arg0: Arc<GoCell<Option<value>>>, __arg1: Arc<GoCell<Option<world>>>| { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).stop(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<value>>>, Arc<GoCell<Option<world>>>) -> () + Send + Sync>; (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_3_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), w_defer_captured.clone()) };
    }));
        } else if _switch_val == (3) {
            let mut __go_call_arg_4 = Arc::new(GoCell::new(Some({ let __selector_holder = outer { value: Arc::new(GoCell::new(Some(value { id: Arc::new(GoCell::new(Some({ let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }))), ..Default::default() }))), ..Default::default() }.value.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_4_defer_captured = { let __defer_receiver = (*__go_call_arg_4.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_4_defer_captured.clone(); let __recv_ptr: *const value = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const value }; let __result = unsafe { &*__recv_ptr }.stop(w_defer_captured.clone()); __result };
    }));
        }
    }
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c: Arc<GoCell<Option<Box<dyn catcher + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(value { id: Arc::new(GoCell::new(Some(self.next()))), ..Default::default() }) as Box<dyn catcher + Send + Sync>)));
            { let _switch_val = { let __recv = self.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result };
    if _switch_val == (0) {
            let c_defer_captured = Arc::new(GoCell::new((*c.lock().unwrap()).clone())); if c_defer_captured.lock().unwrap().is_none() { panic!("runtime error: invalid memory address or nil pointer dereference"); } let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = (*c_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.stop(Arc::new(GoCell::new(Some(w_defer_captured.clone())))); __result };
    }));
        } else if _switch_val == (1) {
            let mut f = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<world>>>| { let mut __recv = __recv.clone(); __recv.stop(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<world>>>) -> () + Send + Sync> })));
            let f_defer_captured = Arc::new(GoCell::new((*f.lock().unwrap()).clone())); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<world>>>) -> () + Send + Sync> = f_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(w_defer_captured.clone())))
            )
        };
    }));
        } else if _switch_val == (2) {
            let mut __go_call_arg_5 = Arc::new(GoCell::new(Some(value { id: Arc::new(GoCell::new(Some(self.next()))), ..Default::default() })));
    let __go_call_arg_5_defer_captured = { let __captured_value = (*__go_call_arg_5.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__captured_value)) }; let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f = Arc::new(move |__arg0: Arc<GoCell<Option<value>>>, __arg1: Arc<GoCell<Option<world>>>| { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).stop(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<value>>>, Arc<GoCell<Option<world>>>) -> () + Send + Sync>; (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_5_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some(w_defer_captured.clone())))) };
    }));
        } else if _switch_val == (3) {
            let mut __go_call_arg_6 = Arc::new(GoCell::new(Some({ let __selector_holder = outer { value: Arc::new(GoCell::new(Some(value { id: Arc::new(GoCell::new(Some(self.next()))), ..Default::default() }))), ..Default::default() }.value.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_6_defer_captured = { let __defer_receiver = (*__go_call_arg_6.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_6_defer_captured.clone(); let __recv_ptr: *const value = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const value }; let __result = unsafe { &*__recv_ptr }.stop(Arc::new(GoCell::new(Some(w_defer_captured.clone())))); __result };
    }));
        }
    }
            self.steps();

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
    }

    pub fn result(&mut self) -> i64 {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut n_defer_captured = n.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut n_defer_captured = n_defer_captured.clone();
        {
        let (mut v, mut ok) = ({
        let val = go_recover().clone();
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
    });;
        if ok {
            { let __rhs = { let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100; __tmp_x * __tmp_y }; let mut guard = n_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            { let new_val = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }; *n.lock().unwrap() = Some(new_val); };
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
            {
        { let new_val = { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }; *n.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*n.lock().unwrap().as_ref().unwrap());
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
                (*n.lock().unwrap().as_ref().unwrap())
            }
        }
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut n_defer_captured = n.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut n_defer_captured = n_defer_captured.clone();
        {
        let (mut v, mut ok) = ({
        let val = go_recover().clone();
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
    });;
        if ok {
            { let __rhs = { let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100; __tmp_x * __tmp_y }; let mut guard = n_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            { let new_val = self.next(); *n.lock().unwrap() = Some(new_val); };
            self.steps();
            {
        { let new_val = { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }; *n.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*n.lock().unwrap().as_ref().unwrap());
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
                (*n.lock().unwrap().as_ref().unwrap())
            }
        }
        }
    }

    pub fn returns(&mut self) {
        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        for i in 0..((3) as i64) {
        let i_closure_clone = i.clone(); let w_closure_clone = w.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let i_defer_captured = i_closure_clone.clone(); let w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("loop %d %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(i_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __recv = (*w_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        { let __recv = w_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };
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
        } else {
        for i in 0..((3) as i64) {
        let i_closure_clone = i.clone(); let mut w_closure_clone = (*self).clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_closure_clone = w_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let i_defer_captured = i_closure_clone.clone(); let mut w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        w_defer_captured.say(
            Arc::new(GoCell::new(Some("loop %d %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(i_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __recv = w_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        w_closure_clone.steps();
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
    }

    pub fn repanics(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut v = go_recover();;
        if !{ let __nil_result = (*v.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("again %v".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }])))); __result };;
            std::panic::panic_any({ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };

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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        {
        let mut v = go_recover();;
        if !{ let __nil_result = (*v.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            w_defer_captured.say(Arc::new(GoCell::new(Some("again %v".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }]))));;
            std::panic::panic_any({ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            self.steps();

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
    }

    ///go:noinline
    pub fn ended(&self, result: Arc<GoCell<Option<i64>>>) {
        { let mut guard = result.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        self.say(Arc::new(GoCell::new(Some("seq end %d".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = (*result.lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    }

    ///go:noinline
    pub fn seq(&mut self, n: Arc<GoCell<Option<i64>>>, result: Arc<GoCell<Option<i64>>>) -> iter::r#mod::Seq<i64> {
        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let n_closure_clone = n.clone(); let result_closure_clone = result.clone(); let w_closure_clone = w.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let result_defer_captured = result_closure_clone.clone(); let w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.ended(result_defer_captured.clone()); __result };
    }));
        if { let __tmp_x = { let __recv = (*w_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        let w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }));
    }
        for i in 0..(({ let __range_len = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(i)))
            )
        } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
    }
        { let __recv = w_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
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
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
        } else {
        let n_closure_clone = n.clone(); let result_closure_clone = result.clone(); let mut w_closure_clone = (*self).clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        let mut w_closure_clone = w_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let result_defer_captured = result_closure_clone.clone(); let mut w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        w_defer_captured.ended(result_defer_captured.clone());
    }));
        if { let __tmp_x = { let __recv = w_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        let mut w_defer_captured = w_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        w_defer_captured.step();
    }));
    }
        for i in 0..(({ let __range_len = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(i)))
            )
        } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
    }
        w_closure_clone.step();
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
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
        }
    }

    pub fn ranges(&mut self) -> i64 {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut result: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result };
            let id_defer_captured = id.clone(); let w_defer_captured = w.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        if { let __tmp_x = { let __recv = (*w_defer_captured.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        { let __recv = w_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("range %d %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
            let mut __rf_result_1_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
            let mut __rf_defers_1: Arc<GoCell<Option<[Vec<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Vec::nil()))));
            let __rf_defers_1_defer_captured = __rf_defers_1.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for __rf_f_1 in { let __seq = { let __seq_holder = __rf_defers_1_defer_captured.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.iter().cloned() {
        let __rf_f_1_defer_captured = __rf_f_1.clone(); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = __rf_f_1_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
    }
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
    }));
            let __rf_defers_1_closure_clone = __rf_defers_1.clone(); let mut __rf_done_1_closure_clone = __rf_done_1.clone(); let __rf_result_1_0_closure_clone = __rf_result_1_0.clone(); let id_closure_clone = id.clone(); let mut result_closure_clone = result.clone(); let w_closure_clone = w.clone(); { let __f_holder = { let __method_args = (
    Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __recv = (*w_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; __tmp_x + __tmp_y }))),
    result_closure_clone.clone(),); { let __recv = w_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.seq(__method_args.0, __method_args.1); __result } }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let mut result_closure_clone_closure_clone = result_closure_clone.clone(); let w_closure_clone_closure_clone = w_closure_clone.clone(); Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut __rf_done_1_closure_clone = __rf_done_1_closure_clone.clone();
        let mut result_closure_clone_closure_clone = result_closure_clone_closure_clone.clone();
        let mut i = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let i_closure_clone = i.clone(); let id_closure_clone_closure_clone = id_closure_clone.clone(); let w_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone.clone(); let mut __rf_call_1_1 = Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        let i_closure_clone_closure_clone = i_closure_clone.clone(); let id_closure_clone_closure_clone_closure_clone = id_closure_clone_closure_clone.clone(); let w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("body %d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_closure_clone_closure_clone_closure_clone) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = i_closure_clone_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
        { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> }))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }) as Arc<dyn Fn() -> () + Send + Sync> })));
        { let __idx = (0) as usize; let __rhs = { let __append_idx = (0) as usize; let __append_value = Arc::new(GoCell::new({ let __func_value = (*__rf_call_1_1.lock().unwrap()).clone(); __func_value })); let mut __appended = (*__rf_defers_1_closure_clone.lock().unwrap().as_ref().unwrap())[__append_idx].clone(); __appended.push(__append_value); __appended }; (*__rf_defers_1_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        if { let __tmp_x = { let __recv = (*w_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        let mut __rf_result_2_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let __rf_defers_1_closure_clone_closure_clone = __rf_defers_1_closure_clone.clone(); let mut __rf_done_2_closure_clone = __rf_done_2.clone(); let __rf_result_2_0_closure_clone = __rf_result_2_0.clone(); let i_closure_clone = i.clone(); let id_closure_clone_closure_clone = id_closure_clone.clone(); let w_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone.clone(); { let __f_holder = { let __recv = w_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.seq(Arc::new(GoCell::new(Some(2))), result_closure_clone_closure_clone.clone()); __result }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut __rf_done_2_closure_clone = __rf_done_2_closure_clone.clone();
        let mut j = { let __owned = __rf_param_2_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __rf_arg_1_2_1 = Arc::new(GoCell::new(Some(id_closure_clone_closure_clone)));
        let mut __rf_arg_1_2_2 = { let __owned = i_closure_clone.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __rf_arg_1_2_3 = { let __owned = j.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let __rf_arg_1_2_1_closure_clone = __rf_arg_1_2_1.clone(); let __rf_arg_1_2_2_closure_clone = __rf_arg_1_2_2.clone(); let __rf_arg_1_2_3_closure_clone = __rf_arg_1_2_3.clone(); let w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let mut __rf_call_1_2 = Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("inner %d.%d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __rf_arg_1_2_1_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = __rf_arg_1_2_2_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = __rf_arg_1_2_3_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })));
        { let __idx = (0) as usize; let __rhs = { let __append_idx = (0) as usize; let __append_value = Arc::new(GoCell::new({ let __func_value = (*__rf_call_1_2.lock().unwrap()).clone(); __func_value })); let mut __appended = (*__rf_defers_1_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap())[__append_idx].clone(); __appended.push(__append_value); __appended }; (*__rf_defers_1_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
        if { let __tmp_x = { let __recv = (*w_closure_clone_closure_clone_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        {
            { let __idx = (0) as usize; let __rhs = { let __tmp_x = 10; let __tmp_y = { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }; __tmp_x * __tmp_y }; (*__rf_result_2_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let new_val = true; *__rf_done_2_closure_clone.lock().unwrap() = Some(new_val); };
            return false;
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> })))) };
        if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
            { let __idx = (0) as usize; let __rhs = { let __seq = { let __seq_holder = __rf_result_2_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
            return false;
        }
    }
    }
        { let __recv = w_closure_clone_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
        { let _switch_val = { let __recv = (*w_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(10)))); __result };
    if _switch_val == (0) {
            {
                { let __idx = (0) as usize; let __rhs = { let __tmp_x = 100; let __tmp_y = { let __recv = w_closure_clone_closure_clone.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }; __tmp_x * __tmp_y }; (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
                { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
                return false;
            }
        } else if _switch_val == (1) {
            {
                { let __idx = (0) as usize; let __rhs = { let __v = (*result_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
                { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
                return false;
            }
        } else if _switch_val == (2) {
            { let __rhs = 1000; let mut guard = result_closure_clone_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> })))) };
            if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        { let new_val = { let __seq = { let __seq_holder = __rf_result_1_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; *result.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*result.lock().unwrap().as_ref().unwrap());
    }
    }
            {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*result.lock().unwrap().as_ref().unwrap());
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
                (*result.lock().unwrap().as_ref().unwrap())
            }
        }
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut id = self.next();
            let id_defer_captured = id.clone(); let mut w_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w_defer_captured = w_defer_captured.clone();
        if { let __tmp_x = { let __recv = w_defer_captured.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(2)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        w_defer_captured.say(
            Arc::new(GoCell::new(Some("range %d %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                Box::new(id_defer_captured) as Box<dyn Any + Send + Sync>,
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        );
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut __rf_done_3: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
            let mut __rf_result_3_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
            let mut __rf_defers_3: Arc<GoCell<Option<[Vec<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Vec::nil()))));
            let __rf_defers_3_defer_captured = __rf_defers_3.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for __rf_f_3 in { let __seq = { let __seq_holder = __rf_defers_3_defer_captured.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.iter().cloned() {
        let __rf_f_3_defer_captured = __rf_f_3.clone(); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = __rf_f_3_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
    }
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
    }));
            let __rf_defers_3_closure_clone = __rf_defers_3.clone(); let mut __rf_done_3_closure_clone = __rf_done_3.clone(); let __rf_result_3_0_closure_clone = __rf_result_3_0.clone(); let id_closure_clone = id.clone(); let mut result_closure_clone = result.clone(); let mut w_closure_clone = (*self).clone(); { let __f_holder = { let __method_arg0 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __recv = w_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(3)))); __result }; __tmp_x + __tmp_y }))); let __method_arg1 = result_closure_clone.clone(); w_closure_clone.seq(__method_arg0, __method_arg1) }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let mut result_closure_clone_closure_clone = result_closure_clone.clone(); let mut w_closure_clone_closure_clone = w_closure_clone.clone(); Arc::new(move |__rf_param_3_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut __rf_done_3_closure_clone = __rf_done_3_closure_clone.clone();
        let mut result_closure_clone_closure_clone = result_closure_clone_closure_clone.clone();
        let mut w_closure_clone_closure_clone = w_closure_clone_closure_clone.clone();
        let mut i = { let __owned = __rf_param_3_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let i_closure_clone = i.clone(); let id_closure_clone_closure_clone = id_closure_clone.clone(); let mut w_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone.clone(); let mut __rf_call_3_1 = Arc::new(GoCell::new(Some({ let mut w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        let mut w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone();
        let i_closure_clone_closure_clone = i_closure_clone.clone(); let id_closure_clone_closure_clone_closure_clone = id_closure_clone_closure_clone.clone(); let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some({ let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone();
        w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.say(Arc::new(GoCell::new(Some("body %d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(id_closure_clone_closure_clone_closure_clone) as Box<dyn Any + Send + Sync>, { let __arg_value = Box::new({ let __arg_holder = i_closure_clone_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
        w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.step();
    }) as Arc<dyn Fn() -> () + Send + Sync> }))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }) as Arc<dyn Fn() -> () + Send + Sync> })));
        { let __idx = (0) as usize; let __rhs = { let __append_idx = (0) as usize; let __append_value = Arc::new(GoCell::new({ let __func_value = (*__rf_call_3_1.lock().unwrap()).clone(); __func_value })); let mut __appended = (*__rf_defers_3_closure_clone.lock().unwrap().as_ref().unwrap())[__append_idx].clone(); __appended.push(__append_value); __appended }; (*__rf_defers_3_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        if { let __tmp_x = { let __recv = w_closure_clone_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        let mut __rf_done_4: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        let mut __rf_result_4_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let __rf_defers_3_closure_clone_closure_clone = __rf_defers_3_closure_clone.clone(); let mut __rf_done_4_closure_clone = __rf_done_4.clone(); let __rf_result_4_0_closure_clone = __rf_result_4_0.clone(); let i_closure_clone = i.clone(); let id_closure_clone_closure_clone = id_closure_clone.clone(); let mut w_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone.clone(); { let __f_holder = w_closure_clone_closure_clone_closure_clone.seq(Arc::new(GoCell::new(Some(2))), result_closure_clone_closure_clone.clone()); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let mut w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move |__rf_param_4_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut __rf_done_4_closure_clone = __rf_done_4_closure_clone.clone();
        let mut w_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone();
        let mut j = { let __owned = __rf_param_4_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __rf_arg_3_2_1 = Arc::new(GoCell::new(Some(id_closure_clone_closure_clone)));
        let mut __rf_arg_3_2_2 = { let __owned = i_closure_clone.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __rf_arg_3_2_3 = { let __owned = j.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let __rf_arg_3_2_1_closure_clone = __rf_arg_3_2_1.clone(); let __rf_arg_3_2_2_closure_clone = __rf_arg_3_2_2.clone(); let __rf_arg_3_2_3_closure_clone = __rf_arg_3_2_3.clone(); let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone.clone(); let mut __rf_call_3_2 = Arc::new(GoCell::new(Some({ let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone(); Arc::new(move || {
        let mut w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone = w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.clone();
        w_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone_closure_clone.say(Arc::new(GoCell::new(Some("inner %d.%d.%d".to_string()))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __rf_arg_3_2_1_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = __rf_arg_3_2_2_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = __rf_arg_3_2_3_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    }) as Arc<dyn Fn() -> () + Send + Sync> })));
        { let __idx = (0) as usize; let __rhs = { let __append_idx = (0) as usize; let __append_value = Arc::new(GoCell::new({ let __func_value = (*__rf_call_3_2.lock().unwrap()).clone(); __func_value })); let mut __appended = (*__rf_defers_3_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap())[__append_idx].clone(); __appended.push(__append_value); __appended }; (*__rf_defers_3_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        w_closure_clone_closure_clone_closure_clone_closure_clone.step();
        if { let __tmp_x = { let __recv = w_closure_clone_closure_clone_closure_clone_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(4)))); __result }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        {
            { let __idx = (0) as usize; let __rhs = { let __tmp_x = 10; let __tmp_y = w_closure_clone_closure_clone_closure_clone_closure_clone.next(); __tmp_x * __tmp_y }; (*__rf_result_4_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let new_val = true; *__rf_done_4_closure_clone.lock().unwrap() = Some(new_val); };
            return false;
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> })))) };
        if { let __v = (*__rf_done_4.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
            { let __idx = (0) as usize; let __rhs = { let __seq = { let __seq_holder = __rf_result_4_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; (*__rf_result_3_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let new_val = true; *__rf_done_3_closure_clone.lock().unwrap() = Some(new_val); };
            return false;
        }
    }
    }
        w_closure_clone_closure_clone.step();
        { let _switch_val = { let __recv = w_closure_clone_closure_clone.r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(10)))); __result };
    if _switch_val == (0) {
            {
                { let __idx = (0) as usize; let __rhs = { let __tmp_x = 100; let __tmp_y = w_closure_clone_closure_clone.next(); __tmp_x * __tmp_y }; (*__rf_result_3_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
                { let new_val = true; *__rf_done_3_closure_clone.lock().unwrap() = Some(new_val); };
                return false;
            }
        } else if _switch_val == (1) {
            {
                { let __idx = (0) as usize; let __rhs = { let __v = (*result_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__rf_result_3_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
                { let new_val = true; *__rf_done_3_closure_clone.lock().unwrap() = Some(new_val); };
                return false;
            }
        } else if _switch_val == (2) {
            { let __rhs = 1000; let mut guard = result_closure_clone_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> })))) };
            if { let __v = (*__rf_done_3.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        { let new_val = { let __seq = { let __seq_holder = __rf_result_3_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; *result.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*result.lock().unwrap().as_ref().unwrap());
    }
    }
            {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*result.lock().unwrap().as_ref().unwrap());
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
                (*result.lock().unwrap().as_ref().unwrap())
            }
        }
        }
    }

    pub fn pulls(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut w) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut ended = Arc::new(GoCell::new(Some(0i64)));
            let (mut next, mut stop) = iter::pull::<i64>({ let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.seq(Arc::new(GoCell::new(Some(2))), ended.clone()); __result });
            let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
            let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
            let stop_defer_captured = Arc::new(GoCell::new((*stop.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
            loop {
        let (mut v, mut ok) = {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        { let __recv = w.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.say(Arc::new(GoCell::new(Some("pull %d %v".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(v) as Box<dyn Any + Send + Sync>, Box::new(ok) as Box<dyn Any + Send + Sync>])))); __result };
        if !ok {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        { let __recv = w.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.step(); __result };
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
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut ended = Arc::new(GoCell::new(Some(0i64)));
            let (mut next, mut stop) = iter::pull::<i64>(self.seq(Arc::new(GoCell::new(Some(2))), ended.clone()));
            let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
            let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
            let stop_defer_captured = Arc::new(GoCell::new((*stop.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
            loop {
        let (mut v, mut ok) = {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        self.say(Arc::new(GoCell::new(Some("pull %d %v".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(v) as Box<dyn Any + Send + Sync>, Box::new(ok) as Box<dyn Any + Send + Sync>]))));
        if !ok {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        self.step();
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
    }
}

impl value {
    pub fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        { let __recv = w.clone(); let __recv_ptr: *mut world = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut world }; let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("m%d got %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __arg_value = Box::new({ let __selector_holder = self.id.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __arg_value },
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
    }
}

impl catcher for value {
    fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        value::stop(self, w)
    }
    fn __go_clone_box_catcher(&self) -> Box<dyn catcher + Send + Sync> {
        Box::new(self.clone()) as Box<dyn catcher + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_catcher(&self, other: &(dyn catcher + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<value>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct valuePtr(pub Arc<GoCell<Option<value>>>);

impl std::fmt::Display for valuePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl catcher for valuePtr {
    fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        let __recv_ptr: *const value = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const value };
        let __recv = unsafe { &*__recv_ptr };
        value::stop(__recv, w)
    }
    fn __go_clone_box_catcher(&self) -> Box<dyn catcher + Send + Sync> {
        Box::new(self.clone()) as Box<dyn catcher + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_catcher(&self, other: &(dyn catcher + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<valuePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl outer {
    pub fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        // Forward to embedded type's method
        let embedded = self.value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.stop(w)
    }
}

impl catcher for outer {
    fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        outer::stop(self, w)
    }
    fn __go_clone_box_catcher(&self) -> Box<dyn catcher + Send + Sync> {
        Box::new(self.clone()) as Box<dyn catcher + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_catcher(&self, other: &(dyn catcher + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outer>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct outerPtr(pub Arc<GoCell<Option<outer>>>);

impl std::fmt::Display for outerPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl catcher for outerPtr {
    fn stop(&self, w: Arc<GoCell<Option<world>>>) {
        let __recv_ptr: *const outer = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const outer };
        let __recv = unsafe { &*__recv_ptr };
        outer::stop(__recv, w)
    }
    fn __go_clone_box_catcher(&self) -> Box<dyn catcher + Send + Sync> {
        Box::new(self.clone()) as Box<dyn catcher + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_catcher(&self, other: &(dyn catcher + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn helper() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    go_recover().clone()
}

pub fn run(seed: Arc<GoCell<Option<u64>>>, stacks: Arc<GoCell<Option<bool>>>) -> u32 {
    let mut w = Arc::new(GoCell::new(Some(world {
        r: math_rand_v2::new(Arc::new(GoCell::new(Some({ let __arg_value = Box::new(math_rand_v2::pcg::PCGPtr(math_rand_v2::new_p_c_g(Arc::new(GoCell::new(Some({ let __arg_holder = seed.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(1 as u64)))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>; __arg_value })))).clone(),
        left: Arc::new(GoCell::new(Some(40))),
        stacks: Arc::new(GoCell::new(Some({ let __arg_holder = stacks.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        ..Default::default()
    })));
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); let w_thread = w.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let done_defer_captured = done_thread.clone(); __defer_stack.push(Box::new(move || {
        done_defer_captured.close();
    }));;
        let w_defer_captured = w_thread.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = w_defer_captured.clone(); let __recv_ptr: *mut world = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut world }; let __result = unsafe { &mut *__recv_ptr }.say(
            Arc::new(GoCell::new(Some("end %v".to_string()))),
            Arc::new(GoCell::new(Some(vec![
                { let __any_holder = go_recover().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } },
            ]))),
        ); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));;
        { let __recv = w_thread.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };;
        { let __recv = w_thread.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.steps(); __result };;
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
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    return hash_crc32::checksum_i_e_e_e(Arc::new(GoCell::new(Some({ let __arg_value = (*{ let __recv = (*w.lock().unwrap().as_ref().unwrap()).b.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap()).as_bytes().to_go_slice(); __arg_value }))));
}

fn main() {
    go_install_panic_exit();
    ::hash::__go_init_all();
    ::hash_crc32::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::internal_race::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::iter::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand_v2::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    for seed in 0..(({ let __range_len = (*Arc::new(GoCell::new(Some(400 as u64))).lock().unwrap().as_ref().unwrap()) as u64; __range_len }) as u64) {
        print!("{} {}\n", format!("{}", seed), format!("{}", format!("{:08x}", run(Arc::new(GoCell::new(Some(seed))), Arc::new(GoCell::new(Some(false)))))));
        if { let __tmp_x = { let __tmp_x = seed; let __tmp_y = 10 as u64; __tmp_x % __tmp_y }; let __tmp_y = 0 as u64; __tmp_x == __tmp_y } {
        print!("{} with stacks {}\n", format!("{}", seed), format!("{}", format!("{:08x}", run(Arc::new(GoCell::new(Some(seed))), Arc::new(GoCell::new(Some(true)))))));
    }
    }
}

impl GoValueClone for world {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for value {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for outer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
