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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Rand>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<notFound>() {
        format!("{}", v)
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Rand>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<notFound>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

pub trait GoByteSequence: Clone {
    fn go_len(&self) -> usize;
    fn go_byte(&self, index: usize) -> u8;
    fn go_slice_to_string(&self, start: usize, end: Option<usize>) -> String;
    fn go_slice(&self, start: usize, end: Option<usize>) -> Self;
    fn go_to_bytes(&self) -> Vec<u8>;

    fn go_to_string(&self) -> String {
        self.go_slice_to_string(0, None)
    }
}

impl GoByteSequence for String {
    fn go_len(&self) -> usize {
        self.len()
    }

    fn go_byte(&self, index: usize) -> u8 {
        self.as_bytes()[index]
    }

    fn go_slice_to_string(&self, start: usize, end: Option<usize>) -> String {
        let end = end.unwrap_or_else(|| self.len());
        self[start..end].to_string()
    }

    fn go_slice(&self, start: usize, end: Option<usize>) -> Self {
        let end = end.unwrap_or_else(|| self.len());
        self[start..end].to_string()
    }

    fn go_to_bytes(&self) -> Vec<u8> {
        self.as_bytes().to_go_slice()
    }

    fn go_to_string(&self) -> String {
        self.clone()
    }
}

impl GoByteSequence for Vec<u8> {
    fn go_len(&self) -> usize {
        self.len()
    }

    fn go_byte(&self, index: usize) -> u8 {
        self[index]
    }

    fn go_slice_to_string(&self, start: usize, end: Option<usize>) -> String {
        let end = end.unwrap_or_else(|| self.len());
        String::from_utf8(self[start..end].to_vec()).unwrap()
    }

    fn go_slice(&self, start: usize, end: Option<usize>) -> Self {
        let end = end.unwrap_or_else(|| self.len());
        self.reslice3_zeroed(start, end, self.capacity())
    }

    fn go_to_bytes(&self) -> Vec<u8> {
        self.clone()
    }

    fn go_to_string(&self) -> String {
        String::from_utf8(self.to_vec()).unwrap()
    }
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
    if val.is::<Arc<GoCell<Option<Rand>>>>() { return "*main.Rand" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<notFound>() { return "main.notFound" }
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
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<notFound>(), target.downcast_ref::<notFound>()) { return __a == __b; }
    false
}

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
        || __value.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()
        || __value.is::<notFound>()
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<Rand>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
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
}
use __go_runtime_format::go_sprintf;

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

pub trait Number: std::fmt::Display + Any {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool;
}

impl Clone for Box<dyn Number + Send + Sync> {
    fn clone(&self) -> Self {
        Number::__go_clone_box_number(self.as_ref())
    }
}

impl Number for i8 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i16 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for isize {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u8 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u16 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for usize {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for f32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for f64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for String {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct Rand {
    pub state: Arc<GoCell<Option<u64>>>,
}

impl Rand {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.state.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            state: __go_clone_0_0,
        }
    }
}


impl Default for Rand {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            state: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Rand {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.state.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.state.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{state:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Rand {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.state.lock().unwrap().as_ref().cloned() }; let __right = { other.state.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Default)]
pub struct Box_<T: Any + Send + Sync + 'static> {
    pub value: Arc<GoCell<Option<T>>>,
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> Box_<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.value);
        Self {
            value: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for Box_<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for Box_<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.value.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.value.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{value:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Outer {
    pub rand: Arc<GoCell<Option<Rand>>>,
    pub r#box: Arc<GoCell<Option<Box_<String>>>>,
}

impl Outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.rand.clone();
        let __go_clone_1_0 = { let __guard = self.r#box.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            rand: __go_clone_0_0,
            r#box: __go_clone_1_0,
        }
    }
}


impl Default for Outer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            rand: __go_default_0_0,
            r#box: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.rand.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.r#box.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.r#box.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Rand:{} Box:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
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


#[derive(Debug)]
pub struct Text(pub Arc<GoCell<Option<String>>>);

impl Clone for Text {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Text(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Text {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Text {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Text {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Text {}

impl Ord for Text {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Text {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Text {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Text {
    type Output = Text;
    fn add(self, other: Self) -> Text {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Text(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Text {
    type Output = Text;
    fn add(self, other: String) -> Text {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Text(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Text {
    type Output = Text;
    fn add(self, other: &str) -> Text {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Text(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone, Default)]
pub struct Raw(pub Arc<GoCell<Option<Vec<u8>>>>);

impl Display for Raw {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct notFound {
    pub key: Arc<GoCell<Option<String>>>,
}

impl notFound {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.key.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            key: __go_clone_0_0,
        }
    }
}


impl Default for notFound {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            key: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for notFound {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for notFound {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.key.lock().unwrap().as_ref().cloned() }; let __right = { other.key.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn below(&self, __arg0: Arc<GoCell<Option<i64>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

impl Rand {
    pub fn next(&mut self) -> u64 {
        { let new_val = { let __tmp_x = { let __tmp_x = (*self.state.lock().unwrap().as_ref().unwrap()); let __tmp_y = 6364136223846793005 as u64; __tmp_x * __tmp_y }; let __tmp_y = 1442695040888963407 as u64; __tmp_x + __tmp_y }; *self.state.lock().unwrap() = Some(new_val); };
        return { let __tmp_x = (*self.state.lock().unwrap().as_ref().unwrap()); let __tmp_y = 33; __tmp_x >> __tmp_y };
    }

    pub fn below(&mut self, n: N) -> Arc<GoCell<Option<N>>> {
        if { let __tmp_x = n.clone(); let __tmp_y = 0; __tmp_x <= __tmp_y } {
        std::panic::panic_any(Box::new("Below needs a positive limit".to_string()) as Box<dyn Any + Send + Sync>);
    }
        Arc::new(GoCell::new(Some({ let __tmp_x = self.next(); let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as u64))).lock().unwrap().as_ref().unwrap()); __tmp_x % __tmp_y })))
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("rand".to_string())))
    }

    pub fn caller(&self, t: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        let mut inner = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        {
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)));
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*{
                let __recv = runtime::func_for_p_c(pc);
                let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
                __result
            }.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", " ".to_string()));
            __s.push_str(&format!("{}", (*{
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = inner.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            }.lock().unwrap().as_ref().unwrap())));
            __s
        })));
    }
}

impl AnonymousInterface1 for Rand {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Rand::name(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Rand>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct RandPtr(pub Arc<GoCell<Option<Rand>>>);

impl std::fmt::Display for RandPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for RandPtr {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Rand = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rand };
        let __recv = unsafe { &*__recv_ptr };
        Rand::name(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<RandPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> Box_<T> {
    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync>>>>) -> Arc<GoCell<Option<Box_<U>>>> {
        Arc::new(GoCell::new(Some(Box_::<U> { value: {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                self.value.clone()
            )
        }, ..Default::default() })))
    }
}

impl<T: Any + GoValueClone + Send + Sync + 'static> Box_<T> {
    pub fn fold(&self, mut start: Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>>, step: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>> + Send + Sync>>>>, times: Arc<GoCell<Option<Vec<i64>>>>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>> {
        let mut times = Arc::new(GoCell::new((*times.lock().unwrap()).clone()));
        let mut n = Arc::new(GoCell::new(Some(1i64)));
        { let __range_holder = times.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter().copied() {
        { let __rhs = t; let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
        for _ in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>> + Send + Sync> = step.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                start.clone(),
                self.value.clone()
            )
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *start.lock().unwrap() = __moved_val; };
    }
        start.clone()
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> Box_<T> {
    pub fn describe(&self, label: Arc<GoCell<Option<L>>>) -> Arc<GoCell<Option<String>>> {
        type pair = AnonymousStruct1;
        Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let _ = pair { ..Default::default() }; "main.pair" }), format!("{:#}", go_format_plus(true, || format!("{:#}", pair { label: label.clone(), value: { let __field = self.value.clone(); __field }, ..Default::default() })))))))
    }

    pub fn r#try(&self, run: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>) -> (Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, bool) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut found: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
    let mut ok: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut ok_defer_captured = ok.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut ok_defer_captured = ok_defer_captured.clone();
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {}", format!("{}", "recovered:".to_string()), go_format_plus(false, || format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));;
            { let new_val = false; *ok_defer_captured.lock().unwrap() = Some(new_val); };;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            { let new_val = Arc::new(GoCell::new(Some({ let __as_unsupported: bool = panic!("go2rust: errors.As with an interface target is not supported"); __as_unsupported }))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *ok.lock().unwrap() = __moved_val; };
            {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (found.clone(), (*ok.lock().unwrap().as_ref().unwrap()));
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
                (found.clone(), (*ok.lock().unwrap().as_ref().unwrap()))
            }
        }
    }
}

impl notFound {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", (*self.key.clone().lock().unwrap().as_ref().unwrap()), " not found".to_string()))));
    }
}

impl StdError for notFound {}


impl Celsius {
}

impl Number for Celsius {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Celsius>() {
            self == __other
        } else {
            false
        }
    }
}

impl Outer {
    pub fn below(&mut self, n: Arc<GoCell<Option<N>>>) -> Arc<GoCell<Option<N>>> {
        // Forward to embedded type's method
        let embedded = self.rand.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.below(n)
    }

    pub fn caller(&self, t: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.rand.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.caller(t)
    }

    pub fn describe(&self, label: Arc<GoCell<Option<L>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.describe(label)
    }

    pub fn fold(&self, start: Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>>, step: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>> + Send + Sync>>>>, times: Arc<GoCell<Option<Vec<i64>>>>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<A>>>>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.fold(start, step, times)
    }

    pub fn map(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<U>>> + Send + Sync>>>>) -> Arc<GoCell<Option<Box_<U>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.map(f)
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.rand.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.name()
    }

    pub fn r#try(&self, run: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>) -> (Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, bool) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#try(run)
    }

    pub fn next(&mut self) -> u64 {
        // Forward to embedded type's method
        let embedded = self.rand.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.next()
    }
}

impl AnonymousInterface1 for Outer {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Outer::name(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Outer>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct OuterPtr(pub Arc<GoCell<Option<Outer>>>);

impl std::fmt::Display for OuterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for OuterPtr {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Outer = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Outer };
        let __recv = unsafe { &*__recv_ptr };
        Outer::name(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<OuterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn shout<S: GoByteSequence + Clone + Send + Sync + 'static>(s: Arc<GoCell<Option<S>>>) -> Arc<GoCell<Option<S>>> {
    Arc::new(GoCell::new(Some(strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_value = (*s.lock().unwrap().as_ref().unwrap()).go_to_string(); __arg_value })))))))
}

pub fn tail<S: GoByteSequence + Clone + Send + Sync + 'static>(s: Arc<GoCell<Option<S>>>, n: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<S>>>, u8, i64) {
    (
        { let __arg_value = Arc::new(GoCell::new(Some((*s.lock().unwrap().as_ref().unwrap()).go_slice(({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize, None)))); __arg_value },
        { let __arg_value = (*s.lock().unwrap().as_ref().unwrap()).go_byte(({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize); __arg_value },
        { let __arg_value = (*s.lock().unwrap().as_ref().unwrap()).go_len() as i64; __arg_value }
    )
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

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut r = Arc::new(GoCell::new(Some(Rand { state: Arc::new(GoCell::new(Some(7 as u64))), ..Default::default() })));
        println!("{} {} {} {}", format!("{}", (*{ let __recv = r.clone(); let __recv_ptr: *mut Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Rand }; let __result = unsafe { &mut *__recv_ptr }.below(Arc::new(GoCell::new(Some(10)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).below.clone(); __field }.lock().unwrap().as_ref().unwrap())::<i64>(1000).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(((*{ let __recv = r.clone(); let __recv_ptr: *mut Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Rand }; let __result = unsafe { &mut *__recv_ptr }.below(Arc::new(GoCell::new(Some(2.5)))); __result }.lock().unwrap().as_ref().unwrap())) as f64, false); __text }, format!("{}", (*{ let __recv = r.clone(); let __recv_ptr: *mut Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Rand }; let __result = unsafe { &mut *__recv_ptr }.below(Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(40.0 as f64)))))))); __result }.lock().unwrap().as_ref().unwrap())));
        let mut below = { let __seq = { let __seq_holder = (*r.lock().unwrap().as_ref().unwrap()).below.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*int.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.clone();
        let mut below = Arc::new(GoCell::new(GoFuncValue::go_func_value(&below)));
        { let new_val = 7 as u64; *(*r.lock().unwrap().as_ref().unwrap()).state.lock().unwrap() = Some(new_val); };
        println!("{}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = below.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(10)))
            )
        }));
        let mut expr = { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<Rand>>>,
            __arg1: N
        | -> Arc<GoCell<Option<N>>> {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *mut Rand = {
                    let mut __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_mut().unwrap() as *mut Rand
                };
                let __result = unsafe { &mut *__recv_ptr }.below(__arg1);
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<Rand>>>, N) -> Arc<GoCell<Option<N>>> + Send + Sync>))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*int64.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.clone();
        let mut expr = Arc::new(GoCell::new(GoFuncValue::go_func_value(&expr)));
        println!("{}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Rand>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = expr.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                r.clone(),
                Arc::new(GoCell::new(Some(1000 as i64)))
            )
        }));
        let mut b = Arc::new(GoCell::new(Some(Box_::<i64> { value: Arc::new(GoCell::new(Some(21))), ..Default::default() })));
        println!("{}", go_format_plus(false, || format!("{}", (*{ let __recv = b.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.map(
            Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        strings::repeat(Arc::new(GoCell::new(Some("ab".to_string()))), Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 7; __tmp_x / __tmp_y }))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))),
        ); __result }.lock().unwrap().as_ref().unwrap()))));
        println!("{}", go_format_plus(false, || format!("{}", (*{
            let __recv = { let __recv = b.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.map(
                Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<f64>>> {
        return Arc::new(GoCell::new(Some({ let __tmp_x = (*Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as f64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = 2.0; __tmp_x / __tmp_y })));
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<f64>>> + Send + Sync>))),
            ); __result };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).map(
                Arc::new(GoCell::new(Some(Arc::new(move |f: Arc<GoCell<Option<f64>>>| -> Arc<GoCell<Option<Vec<f64>>>> {
        Arc::new(GoCell::new(Some(vec![({ let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }), -(({ let __v = (*f.lock().unwrap().as_ref().unwrap()); __v }))])))
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Vec<f64>>>> + Send + Sync>))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()))));
        println!("{}", format!("{}", format_slice(&{ let __recv = b.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.fold(Arc::new(GoCell::new(Some(vec!["start".to_string()]))), Arc::new(GoCell::new(Some(Arc::new(move |all: Arc<GoCell<Option<Vec<String>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Vec<String>>>> {
        let mut all = Arc::new(GoCell::new((*all.lock().unwrap()).clone()));
        return { let __append_target = all.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<String>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<String>>>> + Send + Sync>))), Arc::new(GoCell::new(Some(vec![1, 1])))); __result })));
        println!("{} {}", format!("{}", (*{ let __recv = b.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.describe(Arc::new(GoCell::new(Some("age".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = b.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.describe(Arc::new(GoCell::new(Some(1.5)))); __result }.lock().unwrap().as_ref().unwrap())));
        let mut o = Arc::new(GoCell::new(Some(Outer { rand: r.clone(), r#box: Arc::new(GoCell::new(Some(Box_::<String> { value: Arc::new(GoCell::new(Some("inner".to_string()))), ..Default::default() }))), ..Default::default() })));
        println!("{} {}", format!("{}", (*{ let __recv = o.clone(); let __recv_ptr: *mut Outer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Outer }; let __result = unsafe { &mut *__recv_ptr }.below(Arc::new(GoCell::new(Some(3)))); __result }.lock().unwrap().as_ref().unwrap())), go_format_plus(false, || format!("{}", (*{ let __recv = o.clone(); let __recv_ptr: *const Outer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Outer }; let __result = unsafe { &*__recv_ptr }.map(
            Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<i64>>> {
        Arc::new(GoCell::new(Some(({ let __len = (*s.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64)))
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<i64>>> + Send + Sync>))),
        ); __result }.lock().unwrap().as_ref().unwrap()))));
        let mut named: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(RandPtr(r.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)));
        println!("{}", format!("{}", (*{ let __recv = (*named.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.lock().unwrap().as_ref().unwrap())));
        let (_, mut generic) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(r.clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        }
    });
        println!("{} {}", format!("{}", "satisfies an interface:".to_string()), format!("{}", generic));
        let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*main.Rand".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("main.Rand".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("state".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        println!("{} {}", format!("{}", "method".to_string()), format!("{}", (*(*(*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i)))).lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
    }
        let (mut e, mut ok) = (*Box_::<String> { value: Arc::new(GoCell::new(Some("disk".to_string()))), ..Default::default() }.r#try.lock().unwrap().as_ref().unwrap())::<notFound>(Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(go_error_wrap(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(notFound { key: Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "opening: %w".to_string(); go_sprintf(&__go_format, &__go_format_args, true) })), vec![{ let __err_handle = Arc::new(GoCell::new(Some(Arc::new(notFound { key: Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }]))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))));
        println!("{} {}", go_format_plus(false, || format!("{}", { let __v = (*e.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })), format!("{}", ok));
        { let (__tmp_0, __tmp_1) = (*Box_::<String> { value: Arc::new(GoCell::new(Some("disk".to_string()))), ..Default::default() }.r#try.lock().unwrap().as_ref().unwrap())::<notFound>(Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        std::panic::panic_any(Box::new(format!("{}{}", "broken ".to_string(), { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)))); ok = __tmp_1; };
        println!("{}", format!("{}", ok));
        println!("{}", format!("{}", (*__go_nil_recv_rand_caller(r.clone(), Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())));
        println!("{} {} {}", format!("{}", (*shout::<Text>(Arc::new(GoCell::new(Some(Text(Arc::new(GoCell::new(Some("text".to_string())))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from({ let __bytes = { let __named_slice = shout::<Raw>(Arc::new(GoCell::new(Some(Raw(Arc::new(GoCell::new(Some(("raw".to_string()).as_bytes().to_go_slice())))))))).lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __bytes_guard = __bytes.lock().unwrap(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value })).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", (*shout::<String>(Arc::new(GoCell::new(Some("plain".to_string())))).lock().unwrap().as_ref().unwrap())));
        let (mut text, mut at, mut n) = tail::<Text>(
            Arc::new(GoCell::new(Some(Text(Arc::new(GoCell::new(Some("celsius".to_string()))))))),
            Arc::new(GoCell::new(Some(3)))
        );
        println!("{} {} {}", format!("{}", { let __v = (*text.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", at), format!("{}", n));
        let (mut raw, __tmp_1, __tmp_2) = tail::<Raw>(
            Arc::new(GoCell::new(Some(Raw(Arc::new(GoCell::new(Some(("celsius".to_string()).as_bytes().to_go_slice()))))))),
            Arc::new(GoCell::new(Some(5)))
        ); at = __tmp_1; n = __tmp_2;;
        println!("{} {} {}", format!("{}", format_slice(&{ let __named_slice = raw.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })), format!("{}", at), format!("{}", n));
        print!("{} {}\n", format!("{}", "main.Text"), format!("{}", "main.Raw"));
        let mut done = GoChannel::<String>::new();
        let b_thread = b.clone(); let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let done_defer_captured = done_thread.clone(); __defer_stack.push(Box::new(move || {
        done_defer_captured.close();
    }));;
        let b_defer_captured = { let __defer_receiver = (*b_thread.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let done_defer_captured = done_thread.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = b_defer_captured.clone(); let __recv_ptr: *const Box_<i64> = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_<i64> }; let __result = unsafe { &*__recv_ptr }.map(
            Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<bool>>> {
        { let __send_chan = &done_defer_captured; let __send_value = "deferred".to_string(); __send_chan.send(__send_value); }
        return {
            let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
            let __tmp_y = 0;
            Arc::new(GoCell::new(Some(__tmp_x > __tmp_y)))
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<bool>>> + Send + Sync>))),
        ); __result };
    }));;
        { let __send_chan = &done_thread; let __send_value = "running".to_string(); __send_chan.send(__send_value); };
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
        for s in done.clone() {
        println!("{}", format!("{}", s));
    }
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", go_format_plus(false, || format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let __recv = r.clone(); let __recv_ptr: *mut Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Rand }; let __result = unsafe { &mut *__recv_ptr }.below(Arc::new(GoCell::new(Some(-(1))))); __result };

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

pub fn __go_nil_recv_rand_caller<T: Any + GoValueClone + Send + Sync + 'static>(r: Arc<GoCell<Option<Rand>>>, t: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<String>>> {
    let (mut pc, _, _, _) = runtime::caller(0);
    let mut inner = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        {
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)));
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*{
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }.lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", " ".to_string()));
        __s.push_str(&format!("{}", (*{
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = inner.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }.lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

#[derive(Clone, Default)]
pub struct AnonymousStruct1 {
    pub label: Arc<GoCell<Option<L>>>,
    pub value: Arc<GoCell<Option<T>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <L as GoTypeParamFieldClone>::go_type_param_field_clone(&self.label);
        let __go_clone_1_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.value);
        Self {
            label: __go_clone_0_0,
            value: __go_clone_1_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.label.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.label.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.value.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.value.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{label:{} value:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl GoValueClone for Rand {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for Rand {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for Box_<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for Box_<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for Outer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for Outer {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for notFound {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for notFound {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for Celsius {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Celsius {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for Text {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Text {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for Raw {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Raw {
    const GO_COPY_KEEPS_HANDLE: bool = true;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        field.clone()
    }
}