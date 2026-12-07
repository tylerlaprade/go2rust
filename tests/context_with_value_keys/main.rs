#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<headerKey>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<requestIDKey>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<scopedKey>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<user>() {
        format!("{}", v)
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<headerKey>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<requestIDKey>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<scopedKey>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<user>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    __value.to_string()
}

#[derive(Debug, Clone, Default)]
pub struct requestIDKey {
}

impl requestIDKey {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for requestIDKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for requestIDKey {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}


#[derive(Debug)]
pub struct headerKey(pub Arc<GoCell<Option<String>>>);

impl Clone for headerKey {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        headerKey(Arc::new(GoCell::new(__value)))
    }
}

impl Default for headerKey {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for headerKey {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for headerKey {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for headerKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for headerKey {}

impl Ord for headerKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for headerKey {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for headerKey {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for headerKey {
    type Output = headerKey;
    fn add(self, other: Self) -> headerKey {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        headerKey(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for headerKey {
    type Output = headerKey;
    fn add(self, other: String) -> headerKey {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        headerKey(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for headerKey {
    type Output = headerKey;
    fn add(self, other: &str) -> headerKey {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        headerKey(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone)]
pub struct scopedKey {
    pub scope: Arc<GoCell<Option<String>>>,
    pub id: Arc<GoCell<Option<i64>>>,
}

impl scopedKey {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.scope.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.id.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            scope: __go_clone_0_0,
            id: __go_clone_1_0,
        }
    }
}


impl Default for scopedKey {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            scope: __go_default_0_0,
            id: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for scopedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.scope.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for scopedKey {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.scope.lock().unwrap().as_ref().cloned() }; let __right = { other.scope.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.id.lock().unwrap().as_ref().cloned() }; let __right = { other.id.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct contextKey {
    pub name: Arc<GoCell<Option<String>>>,
}

impl contextKey {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for contextKey {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for contextKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for contextKey {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct user {
    pub name: Arc<GoCell<Option<String>>>,
    pub admin: Arc<GoCell<Option<bool>>>,
}

impl user {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.admin.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            admin: __go_clone_1_0,
        }
    }
}


impl Default for user {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(false)));
        Self {
            name: __go_default_0_0,
            admin: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for user {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.admin.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for user {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.admin.lock().unwrap().as_ref().cloned() }; let __right = { other.admin.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub(crate) static userKey: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<contextKey>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *userKey.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *userKey.lock().unwrap() = Some(Arc::new(GoCell::new(Some(contextKey { name: Arc::new(GoCell::new(Some("user".to_string()))), ..Default::default() }))));
}


pub fn request_i_d(ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
        let (mut id, mut ok) = ({
        let val = { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<requestIDKey>("main.requestIDKey", |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<requestIDKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<requestIDKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(requestIDKey {  }) as Box<dyn Any + Send + Sync> })))); __result }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<std::string::String>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(std::string::String::new()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(std::string::String::new()))), false)
        }
    });;
        if ok {
            return { let __owned = id.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };;
        }
    }
    Arc::new(GoCell::new(Some("none".to_string())))
}

pub fn current_user(ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>) -> (Arc<GoCell<Option<user>>>, bool) {
    let (mut u, mut ok) = ({
        let val = { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<contextKey>>>>("*main.contextKey", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new({ let __global_ptr = (*userKey.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync> })))); __result }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<user>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
    return ({ let __owned = u.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) }, ok);
}

pub fn handle(ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, path: Arc<GoCell<Option<String>>>) {
    let (mut u, mut ok) = current_user(ctx.clone());
    print!("{} request={} user={}/{} lang={}\n", format!("{}", { let __v = (*path.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*request_i_d(ctx.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*u.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", ok), format!("{}", { let __text = match ({ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<headerKey>("main.headerKey", |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<headerKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<headerKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(headerKey(Arc::new(GoCell::new(Some("Accept-Language".to_string()))))) as Box<dyn Any + Send + Sync> })))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
}

fn main() {
    go_install_panic_exit();
    ::context::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    __go_init_all();
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut ctx = context::background();
        handle(ctx.clone(), Arc::new(GoCell::new(Some("/health".to_string()))));
        { let __iface_handle = context::with_value(ctx.clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<requestIDKey>("main.requestIDKey", |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<requestIDKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<requestIDKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(requestIDKey {  }) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new("req-42".to_string()) as Box<dyn Any + Send + Sync>)))).clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *ctx.lock().unwrap() = __iface_value; };
        { let __iface_handle = context::with_value(ctx.clone(), Arc::new(GoCell::new(Some({ let __arg_value = { go_register_any_runtime_type::<Arc<GoCell<Option<contextKey>>>>("*main.contextKey", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new({ let __global_ptr = (*userKey.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync> }; __arg_value }))), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<user>("main.user", |__value| { let __typed = __value.downcast_ref::<user>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<user>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<user>().expect("registered interface equality type mismatch"); __right.downcast_ref::<user>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(user { name: Arc::new(GoCell::new(Some("ada".to_string()))), admin: Arc::new(GoCell::new(Some(true))), ..Default::default() }) as Box<dyn Any + Send + Sync> })))).clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *ctx.lock().unwrap() = __iface_value; };
        { let __iface_handle = context::with_value(ctx.clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<headerKey>("main.headerKey", |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<headerKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<headerKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(headerKey(Arc::new(GoCell::new(Some("Accept-Language".to_string()))))) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new("en-GB".to_string()) as Box<dyn Any + Send + Sync>)))).clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *ctx.lock().unwrap() = __iface_value; };
        handle(ctx.clone(), Arc::new(GoCell::new(Some("/admin".to_string()))));
        println!("{} {}", format!("{}", { let __nil_result = (*{ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some(Box::new("Accept-Language".to_string()) as Box<dyn Any + Send + Sync>)))); __result }.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __text = match ({ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<headerKey>("main.headerKey", |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<headerKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<headerKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(headerKey(Arc::new(GoCell::new(Some("Accept-Language".to_string()))))) as Box<dyn Any + Send + Sync> })))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
        { let __iface_handle = context::with_value(ctx.clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<scopedKey>("main.scopedKey", |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<scopedKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<scopedKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(scopedKey { scope: Arc::new(GoCell::new(Some("tenant".to_string()))), id: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new("north".to_string()) as Box<dyn Any + Send + Sync>)))).clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *ctx.lock().unwrap() = __iface_value; };
        let mut inner = context::with_value(ctx.clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<scopedKey>("main.scopedKey", |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<scopedKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<scopedKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(scopedKey { scope: Arc::new(GoCell::new(Some("tenant".to_string()))), id: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new("south".to_string()) as Box<dyn Any + Send + Sync>))));
        println!("{} {} {}", format!("{}", { let __text = match ({ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<scopedKey>("main.scopedKey", |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<scopedKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<scopedKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(scopedKey { scope: Arc::new(GoCell::new(Some("tenant".to_string()))), id: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync> })))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __recv = (*inner.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<scopedKey>("main.scopedKey", |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<scopedKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<scopedKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(scopedKey { scope: Arc::new(GoCell::new(Some("tenant".to_string()))), id: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync> })))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __recv = (*inner.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<scopedKey>("main.scopedKey", |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<scopedKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<scopedKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<scopedKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(scopedKey { scope: Arc::new(GoCell::new(Some("tenant".to_string()))), id: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Box<dyn Any + Send + Sync> })))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
        println!("{}", format!("{}", { let __nil_result = (*{ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<contextKey>>>>("*main.contextKey", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<contextKey>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(contextKey { name: Arc::new(GoCell::new(Some("user".to_string()))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync> })))); __result }.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }));
        let (mut child, mut cancel) = context::with_timeout(inner.clone(), Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64))))))));
        let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
        let cancel_defer_captured = Arc::new(GoCell::new((*cancel.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: GoCancelFunc = cancel_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        handle(child.clone(), Arc::new(GoCell::new(Some("/child".to_string()))));
        {
            let __f: GoCancelFunc = cancel.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", { let __text = match { let __recv = (*child.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*request_i_d(child.clone()).lock().unwrap().as_ref().unwrap())));
        println!("{}", format!("{}", (*(context::with_value(context::background().clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<requestIDKey>("main.requestIDKey", |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<requestIDKey>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<requestIDKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<requestIDKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(requestIDKey {  }) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new("req-7".to_string()) as Box<dyn Any + Send + Sync>))))).lock().unwrap().as_ref().unwrap()).__go_print(false)));
        println!("{}", format!("{}", (*(context::with_value(context::t_o_d_o().clone(), Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<headerKey>("main.headerKey", |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<headerKey>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<headerKey>().expect("registered interface equality type mismatch"); __right.downcast_ref::<headerKey>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(headerKey(Arc::new(GoCell::new(Some("X-Trace".to_string()))))) as Box<dyn Any + Send + Sync> }))), Arc::new(GoCell::new(Some(Box::new(99i64) as Box<dyn Any + Send + Sync>))))).lock().unwrap().as_ref().unwrap()).__go_print(false)));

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

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for requestIDKey {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for scopedKey {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for contextKey {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for user {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
