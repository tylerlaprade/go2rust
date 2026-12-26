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
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_native_error_is(e, &target)),
        _ => false,
    }
}

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub trait addressed: std::fmt::Display + Any {
    fn __go_clone_box_addressed(&self) -> Box<dyn addressed + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_addressed(&self, other: &(dyn addressed + Send + Sync)) -> bool;
    fn addr(&self) -> usize;
}

impl Clone for Box<dyn addressed + Send + Sync> {
    fn clone(&self) -> Self {
        addressed::__go_clone_box_addressed(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct big {
    pub pad: Arc<GoCell<Option<[u8; 16384]>>>,
    pub last: Arc<GoCell<Option<i64>>>,
}

impl big {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.pad.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.last.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            pad: __go_clone_0_0,
            last: __go_clone_1_0,
        }
    }
}


impl Default for big {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 16384, _>(|_| 0))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            pad: __go_default_0_0,
            last: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for big {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.pad));
        let __go_fmt_1 = format!("{}", (*self.last.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for big {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.pad.lock().unwrap().as_ref().cloned() }; let __right = { other.pad.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.last.lock().unwrap().as_ref().cloned() }; let __right = { other.last.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub(crate) static data_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static size: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static crashes: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static signal: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static address_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static frame: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *data_1.lock().unwrap() = Some(Vec::nil());
    *size.lock().unwrap() = Some(0);
    *crashes.lock().unwrap() = Some(Vec::nil());
    *signal.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *address_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *frame.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *size.lock().unwrap() = Some(syscall::getpagesize());
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(10);
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("not asked".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("not asked, under a recover".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        fault(
            Arc::new(GoCell::new(Some("never".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("not asked, in a goroutine".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("asked in another goroutine".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut done = GoChannel::<bool>::new();
        let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        debug::set_panic_on_fault(true);;
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        done.recv().unwrap_or_default();
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("asked, not recovered".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        debug::set_panic_on_fault(true);
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("asked, recovered, then another panic".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        debug::set_panic_on_fault(true);
        fault(
            Arc::new(GoCell::new(Some("first".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        std::panic::panic_any(Box::new("second".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("not asked, comparing".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", compares(
            Arc::new(GoCell::new(Some({ let __bytes_holder = data_1.clone(); let __bytes_guard = __bytes_holder.lock().unwrap(); let __bytes = __bytes_guard.as_ref().unwrap(); let __start = ((*size.lock().unwrap().as_ref().unwrap())) as usize; let __len = (300) as usize; let __end = __start + __len; String::from_utf8(__bytes[__start..__end].to_vec()).unwrap() }))),
            strings::repeat(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some(300))))
        )));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("not asked, copying".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", copies(
            Arc::new(GoCell::new(Some(vec![0u8; (5000) as usize]))),
            Arc::new(GoCell::new(Some({
                let __seq_holder = data_1.clone();
                let __seq_guard = __seq_holder.lock().unwrap();
                let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
                let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
                std::mem::drop(__seq_guard);
                let __low = ((*size.lock().unwrap().as_ref().unwrap())) as usize;
                let __high = __seq.len();
                let __max = __source_cap;
                __seq.reslice3_zeroed(__low, __high, __max)
            })))
        )));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("asked, comparing, not recovered".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        debug::set_panic_on_fault(true);
        println!("{}", format!("{}", compares(
            Arc::new(GoCell::new(Some({ let __bytes_holder = data_1.clone(); let __bytes_guard = __bytes_holder.lock().unwrap(); let __bytes = __bytes_guard.as_ref().unwrap(); let __start = ((*size.lock().unwrap().as_ref().unwrap())) as usize; let __len = (300) as usize; let __end = __start + __len; String::from_utf8(__bytes[__start..__end].to_vec()).unwrap() }))),
            strings::repeat(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some(300))))
        )));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("a low address".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __v = (*Arc::new(GoCell::new({ let __ptr = Arc::new(GoCell::new(Some(16 as usize))).clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } })).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *crashes.lock().unwrap() = Some(__go_slice);
    }
    *signal.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("\\[signal SIG[A-Z]+: [a-z ]+ code=0x[0-9a-f]+ addr=0x[0-9a-f]+ pc=0x[0-9a-f]+\\]".to_string())))));
    *address_1.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("address 0x[0-9a-f]+".to_string())))));
    *frame.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("(?m)^(main\\.[^(]*)\\(.*\\n.*/main\\.go:([0-9]+)".to_string())))));
}


pub fn fault(what: Arc<GoCell<Option<String>>>, r#do: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let what_defer_captured = what.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut r = go_recover();
        let mut at: Arc<GoCell<Option<Box<dyn addressed + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let (mut e, mut isError) = ({
        let val = r.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
                ({ let __err_source = typed_val; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<exec_Error>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<exec_ExitError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<fs_PathError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<os_LinkError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<os_SyscallError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<syscall_Errno>() {
                (Arc::new(GoCell::new(Some(Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<syscall_Errno>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(__registered_error) = go_registered_any_error(any_val.as_ref()) {
                (Arc::new(GoCell::new(Some(__registered_error))), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), false)
        }
    });
        let (_, mut isRuntime) = ({
        let val = r.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>().filter(|__h| (*__h.lock().unwrap()).as_ref().is_some_and(|__e| (__e.downcast_ref::<GoRuntimeError>().is_some()))) {
                ({ let __err_source = typed_val; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() {
                (Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), false)
        }
    });
        if isError && (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { } match __as_found { Some(__as_value) => { let __as_inner = __as_value.lock().unwrap().take(); *at.lock().unwrap() = __as_inner; true } None => false } }))).lock().unwrap().as_ref().unwrap()) {
        let mut offset = Arc::new(GoCell::new(Some((({
            let __tmp_x = { let __recv = (*at.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.addr(); __result };
            let __tmp_y = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some({ let __seq_holder = data_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); &__seq_guard.as_ref().unwrap()[(0) as usize] as *const _ as usize }))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap());
            __tmp_x - __tmp_y
        })) as i64)));
        print!("{}: {} ({}) {}, in the closed page: {}", format!("{}", { let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __type_name = match r.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", isRuntime), format!("{}", { let __tmp_x = { let __v = (*offset.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x >= __tmp_y } && { let __tmp_x = { let __v = (*offset.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = 2; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y }; __tmp_x < __tmp_y }));
        if { let __tmp_x = ({ let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "copy".to_string(); __tmp_x != __tmp_y } {
        print!("{}{}", format!("{}", " at ".to_string()), format!("{}", { let __tmp_x = { let __v = (*offset.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x - __tmp_y }));
    }
        println!();
        return;
    }
        print!("{}: {} ({}) {}\n", format!("{}", { let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __type_name = match r.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", isRuntime));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = r#do.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "went on".to_string()));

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

pub fn partial(dst: Arc<GoCell<Option<Vec<u8>>>>, src: Arc<GoCell<Option<Vec<u8>>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut dst = Arc::new(GoCell::new((*dst.lock().unwrap()).clone()));
    let mut src = Arc::new(GoCell::new((*src.lock().unwrap()).clone()));
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        for __range_index in 0..(({ let __range_holder = src.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = { let __seq = { let __seq_holder = src.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }; (*dst.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        {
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

pub fn counted(src: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut src = Arc::new(GoCell::new((*src.lock().unwrap()).clone()));
    let mut sum: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let __range_holder = src.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for b in __range_values.iter().copied() {
        { let __rhs = (*Arc::new(GoCell::new(Some(b as i64))).lock().unwrap().as_ref().unwrap()); let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    } }
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*sum.lock().unwrap().as_ref().unwrap()), (*n.lock().unwrap().as_ref().unwrap()));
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
            ((*sum.lock().unwrap().as_ref().unwrap()), (*n.lock().unwrap().as_ref().unwrap()))
        }
    }
}

pub fn nested(depth: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut s: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let depth_defer_captured = depth.clone(); let mut s_defer_captured = s.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut s_defer_captured = s_defer_captured.clone();
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            { let new_val = Arc::new(GoCell::new(Some(format!("{}{}{}{}", format!("{}", { let __v = (*depth_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", { let __v = (*s_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "again".to_string()))))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *s_defer_captured.lock().unwrap() = __moved_val; };;
            if { let __tmp_x = { let __v = (*depth_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __rhs = ({ let __s = nested(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*depth_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })))); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }); (*s_defer_captured.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    };
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*depth.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        {
        { let new_val = "no".to_string(); *s.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return s.clone();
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
            s.clone()
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    { let (__tmp_0, __tmp_1) = syscall::mmap(-1, 0 as i64, { let __tmp_x = 2; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y }, 3, 34); let __moved_tmp_0 = (*__tmp_0.lock().unwrap()).clone(); *data_1.lock().unwrap() = __moved_tmp_0; };
    for __range_index in 0..(({ let __range_holder = data_1.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*Arc::new(GoCell::new(Some(i as u8))).lock().unwrap().as_ref().unwrap()).clone(); (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    syscall::mprotect(Arc::new(GoCell::new(Some({
        let __seq_holder = data_1.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = ((*size.lock().unwrap().as_ref().unwrap())) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))), syscall::P_R_O_T__N_O_N_E);
    { let __range_holder = crashes.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        if {
            let __go_cond_0 = { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = {
                    let __tmp_x = { let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
                    let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
                    __tmp_x == __tmp_y
                };
                __go_cond_1
            } else {
                false
            }
        } {
        println!("{}", format!("{}", "printed before the crash".to_string()));
        { let __f_holder = c.run.clone(); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        return;
    }
    } }
    println!("{} {}", format!("{}", debug::set_panic_on_fault(true)), format!("{}", debug::set_panic_on_fault(true)));
    fault(
        Arc::new(GoCell::new(Some("write".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ((*size.lock().unwrap().as_ref().unwrap())) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(
        Arc::new(GoCell::new(Some("read".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __seq = { let __seq_holder = data_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 7; __tmp_x + __tmp_y }) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(
        Arc::new(GoCell::new(Some("copy".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let _src = { let __copy_src_holder = data_1.clone(); let __copy_src_guard = __copy_src_holder.lock().unwrap(); __copy_src_guard.as_ref().map(|__s| __s.to_vec()).unwrap_or_default() };
            let _n = std::cmp::min((*Arc::new(GoCell::new(Some(vec![0u8; ({ let __tmp_x = 2; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y }) as usize]))).lock().unwrap().as_ref().unwrap()).len(), _src.len());
            for _i in 0.._n {
                (*Arc::new(GoCell::new(Some(vec![0u8; ({ let __tmp_x = 2; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y }) as usize]))).lock().unwrap().as_mut().unwrap())[_i] = _src[_i].clone();
            }
            Arc::new(GoCell::new(Some(_n as i64)))
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(
        Arc::new(GoCell::new(Some("string".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __s = &((*Arc::new(GoCell::new(Some({ let __bytes_holder = data_1.clone(); let __bytes_guard = __bytes_holder.lock().unwrap(); let __bytes = __bytes_guard.as_ref().unwrap(); let __start = ((*size.lock().unwrap().as_ref().unwrap())) as usize; let __len = (5) as usize; let __end = __start + __len; String::from_utf8(__bytes[__start..__end].to_vec()).unwrap() }))).lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[(2) as usize] }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(
        Arc::new(GoCell::new(Some("word".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __v = (*Arc::new(GoCell::new({ let __ptr = Arc::new(GoCell::new(Some({ let __seq_holder = data_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); &__seq_guard.as_ref().unwrap()[((*size.lock().unwrap().as_ref().unwrap())) as usize] as *const _ as usize }))).clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<u64>(unimplemented!("unsafe.Pointer conversion to u64")) } })).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(
        Arc::new(GoCell::new(Some("low".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __v = (*Arc::new(GoCell::new({ let __ptr = Arc::new(GoCell::new(Some(16 as usize))).clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } })).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    fault(Arc::new(GoCell::new(Some("nil".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut p: Arc<GoCell<Option<big>>> = Arc::new(GoCell::new(None));
        { let new_val = 1; *(*p.lock().unwrap().as_ref().unwrap()).last.lock().unwrap() = Some(new_val); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    println!("{}", format!("{}", {
        let __tmp_x =
            partial(
                Arc::new(GoCell::new(Some({ let __arg_value = vec![0u8; ({ let __tmp_x = 2; let __tmp_y = (*size.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y }) as usize]; __arg_value }))),
                data_1.clone()
            );
        let __tmp_y = (*size.lock().unwrap().as_ref().unwrap());
        __tmp_x == __tmp_y
    }));
    let (mut sum, mut n) = counted(Arc::new(GoCell::new(Some({
        let __seq_holder = data_1.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x - __tmp_y }) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))));
    println!("{} {}", format!("{}", { let __tmp_x = sum; let __tmp_y = 0; __tmp_x > __tmp_y }), format!("{}", n));
    println!("{}", format!("{}", (*nested(Arc::new(GoCell::new(Some(3)))).lock().unwrap().as_ref().unwrap())));
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        println!("{} {}", format!("{}", "another goroutine".to_string()), format!("{}", debug::set_panic_on_fault(true)));;
        fault(
            Arc::new(GoCell::new(Some("other".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __rhs = 1 as u8; (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );;
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        println!("{} {}", format!("{}", "a third".to_string()), format!("{}", debug::set_panic_on_fault(false)));;
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    for i in 0..((2000) as i64) {
        let i_closure_clone = i.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let __idx = ({ let __tmp_x = (*size.lock().unwrap().as_ref().unwrap()); let __tmp_y = i_closure_clone; __tmp_x + __tmp_y }) as usize; let __rhs = (*Arc::new(GoCell::new(Some(({ let __len = (*Arc::new(GoCell::new(Some(vec![0u8; (100) as usize]))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as u8))).lock().unwrap().as_ref().unwrap()).clone(); (*data_1.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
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
    println!("{} {}", format!("{}", "done".to_string()), format!("{}", debug::set_panic_on_fault(false)));
    { let __range_holder = crashes.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        let mut out: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));let mut errs: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
        let mut cmd = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ({ let __go_arg = { let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg },));
        {
            let __tmp_0 = out.clone();
            let __tmp_1 = errs.clone();
            *(*cmd.lock().unwrap().as_ref().unwrap()).stdout.lock().unwrap() = __tmp_0.lock().unwrap().take();
            *(*cmd.lock().unwrap().as_ref().unwrap()).stderr.lock().unwrap() = __tmp_1.lock().unwrap().take();
        };
        let mut code = Arc::new(GoCell::new(Some(0i64)));
        {
        let (mut exit, mut ok) = errors::as_type::<exec_ExitError>({ let __recv = cmd.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.run(); __result });;
        if ok {
            { let new_val = { let __recv = exit.clone(); let __recv_ptr: *mut exec_ExitError = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_ExitError }; let __result = unsafe { &mut *__recv_ptr }.exit_code(); __result }; *code.lock().unwrap() = Some(new_val); };;
        }
    }
        print!("{}: exit {}\n{}{}\n", format!("{}", (*c.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*code.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*report({ let __recv = errs.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }).lock().unwrap().as_ref().unwrap())));
    } }
}

pub fn compares(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<String>>>) -> bool {
    return { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y };
}

pub fn copies(to: Arc<GoCell<Option<Vec<u8>>>>, from: Arc<GoCell<Option<Vec<u8>>>>) -> i64 {
    let mut to = Arc::new(GoCell::new((*to.lock().unwrap()).clone()));
    let mut from = Arc::new(GoCell::new((*from.lock().unwrap()).clone()));
    return (*{
        let _src = { let __copy_src_holder = from.clone(); let __copy_src_guard = __copy_src_holder.lock().unwrap(); __copy_src_guard.as_ref().map(|__s| __s.to_vec()).unwrap_or_default() };
        let _n = std::cmp::min((*to.lock().unwrap().as_ref().unwrap()).len(), _src.len());
        for _i in 0.._n {
            (*to.lock().unwrap().as_mut().unwrap())[_i] = _src[_i].clone();
        }
        Arc::new(GoCell::new(Some(_n as i64)))
    }.lock().unwrap().as_ref().unwrap());
}

pub fn report(mut text: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let mut first = { let __recv = { let __global_ptr = (*frame.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.find_string_submatch(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    let mut first = { let __slice_header = GoSliceHeader::go_slice_header(&first); Arc::new(GoCell::new(__slice_header)) };
    { let (__tmp_0, __tmp_1, __tmp_2) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("\n\ngoroutine ".to_string())))); let __moved_tmp_0 = { let mut __guard = __tmp_0.lock().unwrap(); __guard.take() }; *text.lock().unwrap() = __moved_tmp_0; };
    { let new_val = { let __recv = { let __global_ptr = (*address_1.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(
        { let __recv = { let __global_ptr = (*signal.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("[the signal]".to_string())))); __result },
        Arc::new(GoCell::new(Some("address".to_string()))),
    ); __result }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *text.lock().unwrap() = __moved_val; };
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "\nin ".to_string()));
        __s.push_str(&format!("{}", (*strings::join(Arc::new(GoCell::new(Some({
            let __seq_holder = first.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = (1) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))), Arc::new(GoCell::new(Some(" at line ".to_string())))).lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub run: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.run.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            run: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            run: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for big {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
