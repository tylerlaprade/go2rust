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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<pair__string__int>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<point>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<named>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<number>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<pair__string__int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<point>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<words>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn format_any_slice_values(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>, format_value: fn(&(dyn Any + Send + Sync)) -> String) -> String {
    let __header = { let guard = slice.lock().unwrap(); (*guard).clone() };
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.iter().map(|v| format_value(v.as_ref())).collect();
        formatted.join(" ")
    } else {
        String::new()
    }
}

fn format_any_slice(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format!("[{}]", format_any_slice_values(slice, format_any_nested))
}

fn format_any_variadic(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format_any_slice_values(slice, format_any)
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<pair__string__int>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<point>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<named>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<number>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__string__int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<point>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<words>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<Arc<GoCell<Option<pair__string__int>>>>() { return "*main.pair[string,int]" }
    if val.is::<Arc<GoCell<Option<point>>>>() { return "*main.point" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<named>() { return "main.named" }
    if val.is::<number>() { return "main.number" }
    if val.is::<pair__string__int>() { return "main.pair[string,int]" }
    if val.is::<point>() { return "main.point" }
    if val.is::<words>() { return "main.words" }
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

#[derive(Debug, Clone)]
pub struct point {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct named {
    pub point: Arc<GoCell<Option<point>>>,
    pub builder: Arc<GoCell<Option<strings::builder::Builder>>>,
    pub name: Arc<GoCell<Option<String>>>,
}

impl named {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.point.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.builder.clone();
        let __go_clone_2_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            point: __go_clone_0_0,
            builder: __go_clone_1_0,
            name: __go_clone_2_0,
        }
    }
}


impl Default for named {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(point::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            point: __go_default_0_0,
            builder: __go_default_1_0,
            name: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for named {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone)]
pub struct pair__string__int {
    pub key: Arc<GoCell<Option<String>>>,
    pub val: Arc<GoCell<Option<i64>>>,
}

impl pair__string__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.key.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.val.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            key: __go_clone_0_0,
            val: __go_clone_1_0,
        }
    }
}


impl Default for pair__string__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            key: __go_default_0_0,
            val: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__string__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.key.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.val.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug)]
pub struct number(pub Arc<GoCell<Option<f64>>>);

impl Clone for number {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        number(Arc::new(GoCell::new(__value)))
    }
}

impl Default for number {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for number {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for number {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for number {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for number {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for number {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<number> for f64 {
    fn eq(&self, other: &number) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<number> for f64 {
    fn partial_cmp(&self, other: &number) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for number {
    type Output = number;
    fn add(self, other: Self) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for number {
    type Output = number;
    fn add(self, other: f64) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<number> for f64 {
    type Output = number;
    fn add(self, other: number) -> number {
        number(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for number {
    type Output = number;
    fn sub(self, other: Self) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for number {
    type Output = number;
    fn sub(self, other: f64) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<number> for f64 {
    type Output = number;
    fn sub(self, other: number) -> number {
        number(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for number {
    type Output = number;
    fn mul(self, other: Self) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for number {
    type Output = number;
    fn mul(self, other: f64) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<number> for f64 {
    type Output = number;
    fn mul(self, other: number) -> number {
        number(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for number {
    type Output = number;
    fn div(self, other: Self) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for number {
    type Output = number;
    fn div(self, other: f64) -> number {
        number(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<number> for f64 {
    type Output = number;
    fn div(self, other: number) -> number {
        number(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for number {
    type Output = number;
    fn neg(self) -> number {
        number(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug, Clone, Default)]
pub struct words(pub Arc<GoCell<Option<Vec<String>>>>);

impl Display for words {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub type adder = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>;


#[derive(Clone, Default)]
pub struct holder {
    pub add: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>,
    pub named: adder,
    pub r#move: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>,
    pub any: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.add.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.named.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.r#move.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = self.any.clone();
        Self {
            add: __go_clone_0_0,
            named: __go_clone_1_0,
            r#move: __go_clone_2_0,
            any: __go_clone_3_0,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        let __go_fmt_2 = format!("{}", "<func>");
        let __go_fmt_3 = format!("{}", match self.any.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


impl point {
    pub fn add(&self, q: Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> {
        Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.x.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))), y: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.y.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))), ..Default::default() })))
    }

    pub fn join(&self, sep: Arc<GoCell<Option<String>>>, more: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<String>>> {
        let mut more = Arc::new(GoCell::new((*more.lock().unwrap()).clone()));
        return Arc::new(GoCell::new(Some(format!("{}{}{} {} {}", format!("{}", (*self.x.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*sep.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*self.y.lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = (*more.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", format_any_slice(&more))))));
    }

    pub fn split(&self) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut x: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut y: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));

        if { let __tmp_x = (*self.x.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x < __tmp_y } {
        return (
            0,
            0,
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("negative".to_string())))))
        );
    }
        return ({ let __arg_value = (*self.x.lock().unwrap().as_ref().unwrap()); __arg_value }, { let __arg_value = (*self.y.lock().unwrap().as_ref().unwrap()); __arg_value }, Arc::new(GoCell::new(None)));
    }

    pub fn r#move(&mut self, dx: Arc<GoCell<Option<i64>>>) {
        { let __target = self.x.clone(); let __rhs = (*dx.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }

    pub fn recovers(&self) {
        println!("{} {} {}", format!("{}", "recovered".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", (*self.x.lock().unwrap().as_ref().unwrap())));
    }

    pub fn panics(&self, s: Arc<GoCell<Option<String>>>) {
        std::panic::panic_any(Box::new(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", self))))).lock().unwrap().as_ref().unwrap()))) as Box<dyn Any + Send + Sync>);
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<point>>> {
        Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some({
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __selector_holder = self.x.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))
            )
        }))), y: Arc::new(GoCell::new(Some({
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __selector_holder = self.y.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))
            )
        }))), ..Default::default() })))
    }

    pub fn any(&self, v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        let (_, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<point>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
        (go_any_handle_copy(&v), ok)
    }
}

impl pair__string__int {
    pub fn swap(&self, v: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<pair__string__int>>>) {
        return (
            { let __arg_value = (*self.val.lock().unwrap().as_ref().unwrap()); __arg_value },
            { let __arg_value = Arc::new(GoCell::new(Some(pair__string__int { key: Arc::new(GoCell::new(Some({ let __selector_holder = self.key.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), val: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))); __arg_value }
        );
    }

    pub fn set(&mut self, k: Arc<GoCell<Option<String>>>, v: Arc<GoCell<Option<i64>>>) {
        {
            let __tmp_0 = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v });
            *self.key.lock().unwrap() = Some(__tmp_0);
            *self.val.lock().unwrap() = Some(__tmp_1);
        };
    }
}

impl number {
    pub fn twice(&self) -> Arc<GoCell<Option<number>>> {
        return {
            let __tmp_x = ({ let __v = (*self.0.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_y = number(Arc::new(GoCell::new(Some(2.0))));
            Arc::new(GoCell::new(Some(__tmp_x * __tmp_y)))
        };
    }
}

impl words {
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
}

impl named {
    pub fn add(&self, q: Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.add(q)
    }

    pub fn any(&self, v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.any(v)
    }

    pub fn join(&self, sep: Arc<GoCell<Option<String>>>, more: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.join(sep, more)
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<point>>> {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.map(f)
    }

    pub fn r#move(&mut self, dx: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.r#move(dx)
    }

    pub fn panics(&self, s: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.panics(s)
    }

    pub fn recovers(&self) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.recovers()
    }

    pub fn split(&self) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.split()
    }

    pub fn cap(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cap()
    }

    pub fn grow(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.grow(_arg0)
    }

    pub fn len(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.len()
    }

    pub fn reset(&self) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.reset()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }
}

pub fn method(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, name: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<reflect_Value>>> {
    let (mut m, mut ok) = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
            Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        );
        __result
    };
    if !ok {
        std::panic::panic_any(Box::new(format!("{}{}", "no method ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);
    }
    return Arc::new(GoCell::new(Some({ let __selector_holder = (*m.lock().unwrap().as_ref().unwrap()).func.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
}

pub fn caught(what: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let what_defer_captured = what.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {} {}", format!("{}", { let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "panics:".to_string()), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
        }
    }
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

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut p = Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() })));
    let mut add = ({ let val = {
        let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string()))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut add = Arc::new(GoCell::new(GoFuncValue::go_func_value(&add)));
    println!("{} {}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
            Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(10))), y: Arc::new(GoCell::new(Some(20))), ..Default::default() })))
        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            {
                let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
                (__f)(
                    Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
                    Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))
                )
            },
            Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))
        )
    }.lock().unwrap().as_ref().unwrap())));
    let mut h: Arc<GoCell<Option<holder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut hv = {
        let __recv = { let __reflect_target = h.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.holder".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Add".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Named".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Move".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Any".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("func(main.point, main.point) main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.adder".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("func(*main.point, int)".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    {
        let __recv = (*hv.lock().unwrap().as_ref().unwrap()).field(0);
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
            method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string())))),
        );
        __result
    };
    {
        let __recv = (*hv.lock().unwrap().as_ref().unwrap()).field(1);
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
            {
                let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string()))));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).convert(
                    Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.adder".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))),
                );
                __result
            },
        );
        __result
    };
    {
        let __recv = (*hv.lock().unwrap().as_ref().unwrap()).field(2);
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
            method(Arc::new(GoCell::new(Some(Box::new(p.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Move".to_string())))),
        );
        __result
    };
    {
        let __recv = (*hv.lock().unwrap().as_ref().unwrap()).field(3);
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
            method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Split".to_string())))),
        );
        __result
    };
    { let __f_holder = (*h.lock().unwrap().as_ref().unwrap()).r#move.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(p.clone(), Arc::new(GoCell::new(Some(5)))) };
    println!("{} {} {}", format!("{}", (*{ let __f_holder = (*h.lock().unwrap().as_ref().unwrap()).add.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))) }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __f_holder = (*h.lock().unwrap().as_ref().unwrap()).named.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))) }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }));
    let (mut x, mut y, mut err) = ({
        let __f_holder = { let val = (*h.lock().unwrap().as_ref().unwrap()).any.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    });
    println!("{} {} {}", format!("{}", x), format!("{}", y), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let (__tmp_0, __tmp_1, __tmp_2) = ({
        let __f_holder = { let val = (*h.lock().unwrap().as_ref().unwrap()).any.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(-1))), y: Arc::new(GoCell::new(Some(0))), ..Default::default() }))))
    }); x = __tmp_0; y = __tmp_1; let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_2; };
    println!("{} {} {}", format!("{}", x), format!("{}", y), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut join = ({ let val = {
        let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Join".to_string()))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut join = Arc::new(GoCell::new(GoFuncValue::go_func_value(&join)));
    println!("{} {}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = join.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some("-".to_string()))), Arc::new(GoCell::new(None)))
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = join.lock().unwrap().as_ref().unwrap().clone();
        (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some("+".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("two".to_string()) as Box<dyn Any + Send + Sync>, Box::new(GoNilAny) as Box<dyn Any + Send + Sync>]))))
    }.lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", format!("{}", (*({
    let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Join".to_string()))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
    __result
}).lock().unwrap().as_ref().unwrap()))), format!("{}", {
    let __recv = {
        let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Join".to_string()))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).is_variadic();
    __result
}));
    println!("{}", format!("{}", (*({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Map".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(
            Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
            Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> i64 {
        return { let __bin_n = ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_n * __bin_n };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)))
        )
    }).lock().unwrap().as_ref().unwrap())));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Any".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))))
    });
    println!("{} {}", format!("{}", { let __text = match __go_mv_1_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", __go_mv_1_1));
    let (mut __go_mv_2_0, mut __go_mv_2_1) = ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Any".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)))
    });
    println!("{} {}", format!("{}", { let __text = match __go_mv_2_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", __go_mv_2_1));
    let mut n = Arc::new(GoCell::new(Some(named {
        point: Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(3))), y: Arc::new(GoCell::new(Some(4))), ..Default::default() }))),
        builder: Arc::new(GoCell::new(Some(strings::builder::Builder { ..Default::default() }))).clone(),
        name: Arc::new(GoCell::new(Some("n".to_string()))),
        ..Default::default()
    })));
    println!("{}", format!("{}", (*({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<named>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<named>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    }).lock().unwrap().as_ref().unwrap())));
    {
        let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("WriteString".to_string()))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    println!("{} {}", format!("{}", (*{ let __recv = n.clone(); let __recv_ptr: *const named = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const named }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("String".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<named>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<named>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    }).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", format!("{}", (*({
    let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Len".to_string()))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
    __result
}).lock().unwrap().as_ref().unwrap()))), format!("{}", format!("{}", (*({
    let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Grow".to_string()))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
    __result
}).lock().unwrap().as_ref().unwrap()))));
    let mut q = Arc::new(GoCell::new(Some(pair__string__int { key: Arc::new(GoCell::new(Some("k".to_string()))), val: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    let (mut old, mut next) = ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Swap".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<pair__string__int>>>, Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<pair__string__int>>>) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<pair__string__int>>>, Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<pair__string__int>>>) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some(9))))
    });
    println!("{} {}", format!("{}", old), format!("{}", { let __v = (*next.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }));
    ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some(Box::new(q.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Set".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<pair__string__int>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1, __f_arg2| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<pair__string__int>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1, __f_arg2);
            __f_result
        })(q.clone(), Arc::new(GoCell::new(Some("z".to_string()))), Arc::new(GoCell::new(Some(26))))
    });
    { let __go_print_arg_1 = ({
        let __f_holder = { let val = {
            let __recv = method(
                Arc::new(GoCell::new(Some(Box::new(number(Arc::new(GoCell::new(Some(2.0 as f64))))) as Box<dyn Any + Send + Sync>))),
                Arc::new(GoCell::new(Some("Twice".to_string())))
            );
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<number>>>) -> Arc<GoCell<Option<number>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<number>>>) -> Arc<GoCell<Option<number>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some(number(Arc::new(GoCell::new(Some(21.0))))))))
    }); let __go_print_value = println!("{} {}", format!("{}", { let __v = (*q.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut w = Arc::new(GoCell::new(Some(words(Arc::new(GoCell::new(Some(vec!["c".to_string(), "a".to_string(), "b".to_string()])))))));
    let mut less = ({ let val = {
        let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new((*w.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Less".to_string()))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<words>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut less = Arc::new(GoCell::new(GoFuncValue::go_func_value(&less)));
    let less_closure_clone = less.clone(); let w_closure_clone = w.clone(); { let __sort_target = { let __named_slice = w_closure_clone.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __sort_less = Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone = w_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<words>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = less_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                w_closure_clone_closure_clone.clone(),
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                Arc::new(GoCell::new(Some({ let __arg_holder = j.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    println!("{}", format!("{}", format_slice(&{ let __named_slice = w.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })));
    let p_closure_clone = p.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let p_defer_captured = p_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some(Box::new(p_defer_captured.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Recovers".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> () + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(p_defer_captured.clone())
    });
    }));
        std::panic::panic_any(Box::new("for the method".to_string()) as Box<dyn Any + Send + Sync>);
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
    let h_closure_clone = h.clone(); let p_closure_clone = p.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "outer".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let h_defer_captured = h_closure_clone.clone(); let p_defer_captured = { let __captured_value = (*p_closure_clone.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__captured_value)) }; __defer_stack.push(Box::new(move || {
        ({
        let __f_holder = { let val = (*h_defer_captured.lock().unwrap().as_ref().unwrap()).any.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> (i64, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = p_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    });
    }));
        ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Panics".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<String>>>) -> () + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<String>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = p_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Arc::new(GoCell::new(Some("boom".to_string()))))
    });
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
    let p_closure_clone = p.clone(); caught(
        Arc::new(GoCell::new(Some("nil receiver".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        ({
        let __f_holder = { let val = {
            let __recv = method(Arc::new(GoCell::new(Some(Box::new(p_closure_clone.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Add".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some({ let __arg_holder = p_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); caught(
        Arc::new(GoCell::new(Some("nil receiver called".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __recv = method(Arc::new(GoCell::new(Some(Box::new(p_closure_clone.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Add".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                Arc::new(GoCell::new(Some(vec![{ let __v = { let __reflect_target = Arc::new(GoCell::new(None::<point>)); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("X".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Y".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) }; let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
            );
            __result
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); caught(
        Arc::new(GoCell::new(Some("another type".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = {
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "func(main.point) main.point")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "func(main.point) main.point")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut made = ({ let val = {
        let __recv = reflect::make_func({
            let __recv = method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Add".to_string()))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }, Arc::new(GoCell::new(Some(Arc::new(move |r#in: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        let mut r#in = Arc::new(GoCell::new((*r#in.lock().unwrap()).clone()));
        return Arc::new(GoCell::new(Some(vec![{ let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }])));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut made = Arc::new(GoCell::new(GoFuncValue::go_func_value(&made)));
    println!("{}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>, Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<point>>> + Send + Sync> = made.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
            Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(7))), y: Arc::new(GoCell::new(Some(8))), ..Default::default() })))
        )
    }.lock().unwrap().as_ref().unwrap())));
    { let __range_values = vec![
    Box::new({ let __element = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new(p.clone().clone()) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*q.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new(q.clone().clone()) as Box<dyn Any + Send + Sync>,
    Box::new(number(Arc::new(GoCell::new(Some(1.0 as f64))))) as Box<dyn Any + Send + Sync>,
    Box::new((*w.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>,
]; for v in __range_values.into_iter() {
        let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{} {} {} {}\n", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __type_name = match ((*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface()).lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", (*(*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap())));
    }
    } }
}

impl GoValueClone for point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for named {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair__string__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
