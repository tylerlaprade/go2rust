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

struct WaitGroup {
    count: std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>,
}

impl WaitGroup {
    fn new() -> Self {
        WaitGroup {
            count: std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new())),
        }
    }

    fn add(&self, n: i64) {
        let (lock, _) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count += n;
    }

    fn done(&self) {
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count -= 1;
        if *count <= 0 {
            cvar.notify_all();
        }
    }

    fn wait(&self) {
        go_cell_check_none_held("a sync.WaitGroup");
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        while *count > 0 {
            count = cvar.wait(count).unwrap();
        }
    }
}

impl Clone for WaitGroup {
    fn clone(&self) -> Self {
        WaitGroup {
            count: self.count.clone(),
        }
    }
}

impl Default for WaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WaitGroup")
    }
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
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
pub struct T {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl T {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for T {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for T {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Default)]
pub struct r#box<P: Any + Send + Sync + 'static> {
    pub p: Arc<GoCell<Option<P>>>,
}

impl<P: Any + GoTypeParamFieldClone + Send + Sync + 'static> r#box<P> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <P as GoTypeParamFieldClone>::go_type_param_field_clone(&self.p);
        Self {
            p: __go_clone_0_0,
        }
    }
}

impl<P: Any + Send + Sync + 'static> Clone for r#box<P> {
    fn clone(&self) -> Self {
        Self {
            p: self.p.clone(),
        }
    }
}

impl<P: Any + Send + Sync + 'static> std::fmt::Display for r#box<P> where P: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.p.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct starter {
    pub done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}

impl starter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.done.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            done: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for starter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) static offsets: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static arguments: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static inlined: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static numbers: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *offsets.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *arguments.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *inlined.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *numbers.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *offsets.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some(" \\+0x[0-9a-f]+$".to_string())))));
    *arguments.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("\\((0x[0-9a-f]+|\\{|\\.\\.\\.|_).*\\)$".to_string())))));
    *inlined.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("(sync\\.Once(Func|Values?)(\\[\\.\\.\\.\\])?)\\.[.0-9a-z]+(\\(.*\\))?".to_string())))));
    *numbers.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("goroutine [0-9]+".to_string())))));
}


impl T {
    pub fn value(&self) {
        show(Arc::new(GoCell::new(Some("value method".to_string()))));
    }

    pub fn pointer(&self, n: Arc<GoCell<Option<i64>>>) {
        show(Arc::new(GoCell::new(Some("pointer method".to_string()))));
    }

    pub fn method(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        callers(Arc::new(GoCell::new(Some("reflect method".to_string()))));
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        callers(Arc::new(GoCell::new(Some("Stringer".to_string()))));
        Arc::new(GoCell::new(Some("".to_string())))
    }

    pub fn unnamed(&self) {
        show(Arc::new(GoCell::new(Some("unnamed receiver".to_string()))));
    }
}

impl context::r#mod::stringer for T {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        callers(Arc::new(GoCell::new(Some("Stringer".to_string()))));
        Arc::new(GoCell::new(Some("".to_string())))
    }
    fn __go_clone_box_stringer(&self) -> Box<dyn context::r#mod::stringer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn context::r#mod::stringer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringer(&self, other: &(dyn context::r#mod::stringer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<T>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct TPtr(pub Arc<GoCell<Option<T>>>);

impl std::fmt::Display for TPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", format!("{}", __v)), None => write!(f, "<nil>") }
    }
}

impl context::r#mod::stringer for TPtr {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const T = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T };
        let __recv = unsafe { &*__recv_ptr };
        T::string(__recv)
    }
    fn __go_clone_box_stringer(&self) -> Box<dyn context::r#mod::stringer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn context::r#mod::stringer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_stringer(&self, other: &(dyn context::r#mod::stringer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<TPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl<P: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> r#box<P> {
    pub fn closures(&self) {
        call_one::<P>(
            Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<P>>>| {
        show(Arc::new(GoCell::new(Some("one argument, in a generic type's method".to_string()))));
        println!("{}", format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> () + Send + Sync>))),
            self.p.clone()
        );
        call_two::<P>(
            Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<P>>>, _: Arc<GoCell<Option<i64>>>| {
        show(Arc::new(GoCell::new(Some("two arguments, in a generic type's method".to_string()))));
        println!("{}", format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))),
            self.p.clone()
        );
    }
}

impl starter {
    pub fn run(&self, n: Arc<GoCell<Option<i64>>>) {
        show(Arc::new(GoCell::new(Some("go on a method".to_string()))));
        { let __f_holder = self.done.clone(); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
}

///go:noinline
pub fn none() {
    show(Arc::new(GoCell::new(Some("no arguments".to_string()))));
}

pub fn one(n: Arc<GoCell<Option<i64>>>) {
    show(Arc::new(GoCell::new(Some("one argument".to_string()))));
}

pub fn blank(_: Arc<GoCell<Option<i64>>>) {
    show(Arc::new(GoCell::new(Some("blank argument".to_string()))));
}

pub fn variadic(n: Arc<GoCell<Option<Vec<i64>>>>) {
    let mut n = Arc::new(GoCell::new((*n.lock().unwrap()).clone()));
    show(Arc::new(GoCell::new(Some("variadic".to_string()))));
}

///go:noinline
pub fn generic<P: Any + Send + Sync + 'static>() {
    show(Arc::new(GoCell::new(Some("generic".to_string()))));
}

pub fn generic_one<P: Any + GoValueClone + Send + Sync + 'static>(p: Arc<GoCell<Option<P>>>) {
    show(Arc::new(GoCell::new(Some("generic with one".to_string()))));
}

///go:noinline
pub fn call(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

///go:noinline
pub fn call_one<P: Any + GoValueClone + Send + Sync + 'static>(f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> () + Send + Sync>>>>, p: Arc<GoCell<Option<P>>>) {
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            p.clone()
        )
    };
}

///go:noinline
pub fn call_two<P: Any + GoValueClone + Send + Sync + 'static>(f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>, p: Arc<GoCell<Option<P>>>) {
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            p.clone(),
            Arc::new(GoCell::new(Some(2)))
        )
    };
}

///go:noinline
pub fn each<P: Any + GoValueClone + Send + Sync + 'static>(p: Arc<GoCell<Option<P>>>) -> iter::r#mod::Seq<P> {
    let p_closure_clone = p.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                p_closure_clone.clone()
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

///go:noinline
pub fn pair<P: Any + GoValueClone + Send + Sync + 'static>(p: Arc<GoCell<Option<P>>>) -> iter::r#mod::Seq2<i64, P> {
    let p_closure_clone = p.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<P>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1))),
                p_closure_clone.clone()
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>)));
}

pub fn generic_closures<P: Any + GoValueClone + Send + Sync + 'static>(p: Arc<GoCell<Option<P>>>) {
    let p_closure_clone = p.clone(); call(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("no arguments, in a generic function".to_string()))));
        println!("{}", format!("{}", { let __text = match p_closure_clone.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    call_one::<P>(
        Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<P>>>| {
        show(Arc::new(GoCell::new(Some("one argument, in a generic function".to_string()))));
        println!("{}", format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> () + Send + Sync>))),
        p.clone()
    );
    call_two::<P>(
        Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<P>>>, _: Arc<GoCell<Option<i64>>>| {
        show(Arc::new(GoCell::new(Some("two arguments, in a generic function".to_string()))));
        println!("{}", format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))),
        p.clone()
    );
    let mut __rf_done_22: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = each::<P>(p.clone()); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_22_0: Arc<GoCell<Option<P>>>| -> bool {
        let mut v = __rf_param_22_0.clone();
        show(Arc::new(GoCell::new(Some("range body of one value, in a generic function".to_string()))));
        println!("{}", format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_22.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    let mut __rf_done_23: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = pair::<P>(p.clone()); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<P>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<i64>>>, __rf_param_23_1: Arc<GoCell<Option<P>>>| -> bool {
        let mut v = __rf_param_23_1.clone();
        show(Arc::new(GoCell::new(Some("range body of two values, in a generic function".to_string()))));
        println!("{}", format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<P>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_23.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
}

pub fn empty(__arg0: Arc<GoCell<Option<AnonymousStruct1>>>, __arg1: Arc<GoCell<Option<[i64; 0]>>>) {
    show(Arc::new(GoCell::new(Some("empty arguments".to_string()))));
}

///go:noinline
pub fn results() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut n: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));

    show(Arc::new(GoCell::new(Some("results".to_string()))));
    return ((*n.lock().unwrap().as_ref().unwrap()), err.clone());
}

pub fn clean(text: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let mut lines = strings::split(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("\n".to_string()))));
    let mut lines = { let __slice_header = GoSliceHeader::go_slice_header(&lines); Arc::new(GoCell::new(__slice_header)) };
    { let __range_holder = lines.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, mut l) in __range_values.iter().cloned().enumerate() {
        let i = __range_index as i64;
        { let new_val = (*{ let __recv = { let __global_ptr = (*offsets.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("".to_string())))); __result }.lock().unwrap().as_ref().unwrap()).clone(); l = new_val; };
        if !strings::has_prefix(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("\t".to_string())))) {
        { let new_val = (*{ let __recv = { let __global_ptr = (*arguments.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("(...)".to_string())))); __result }.lock().unwrap().as_ref().unwrap()).clone(); l = new_val; };
    }
        {
        let mut at = strings::last_index(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("/".to_string()))));;
        if { let __tmp_x = at; let __tmp_y = 0; __tmp_x >= __tmp_y } && strings::has_prefix(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("\t".to_string())))) {
            { let new_val = format!("{}{}", "\t".to_string(), (*Arc::new(GoCell::new(Some({ let __s = &(l); let __low = ({ let __tmp_x = at; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())); l = new_val; };;
        }
    }
        { let new_val = (*{ let __recv = { let __global_ptr = (*inlined.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("$1.closure".to_string())))); __result }.lock().unwrap().as_ref().unwrap()).clone(); l = new_val; };
        { let __idx = (i) as usize; let __rhs = (*{ let __recv = { let __global_ptr = (*numbers.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some(l.clone()))), Arc::new(GoCell::new(Some("goroutine N".to_string())))); __result }.lock().unwrap().as_ref().unwrap()).clone(); (*lines.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } }
    return strings::join(lines.clone(), Arc::new(GoCell::new(Some("\n".to_string()))));
}

pub fn show(what: Arc<GoCell<Option<String>>>) {
    print!("== {}\n{}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*clean(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((debug::stack().lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))).lock().unwrap().as_ref().unwrap())));
}

pub fn callers(what: Arc<GoCell<Option<String>>>) {
    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (60) as usize])));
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
    println!("{} {}", format!("{}", "==".to_string()), format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    loop {
        let (mut f, mut more) = { let __recv = frames.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result };
        let mut file = Arc::new(GoCell::new(Some({ let __s = &((*(*f.lock().unwrap().as_ref().unwrap()).file.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __tmp_x = strings::last_index(Arc::new(GoCell::new(Some({ let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).file.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("/".to_string())))); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; __s[__low..].to_string() })));
        if strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = file.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(".s".to_string())))) {
        println!("{}", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    } else {
        println!("{} {} {}", format!("{}", (*{ let __recv = { let __global_ptr = (*inlined.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some({ let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("$1.closure".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*file.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }
        if !more || { let __tmp_x = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "main.main".to_string(); __tmp_x == __tmp_y } {
        break
    }
    }
}

pub fn panics() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
        show(Arc::new(GoCell::new(Some("in a deferred call".to_string()))));
        callers(Arc::new(GoCell::new(Some("callers in a deferred call".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any(Box::new("recovered".to_string()) as Box<dyn Any + Send + Sync>);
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

pub fn again() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "outer".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
        show(Arc::new(GoCell::new(Some("two panics".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any(Box::new("second".to_string()) as Box<dyn Any + Send + Sync>);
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
        std::panic::panic_any({ let __err_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("first")))))).clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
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

///go:noinline
pub fn wait(start: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>>>>) {
    let mut done = GoChannel::<bool>::new();
    let done_closure_clone = done.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        done_closure_clone.close();
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        )
    };
    done.recv().unwrap_or_default();
}

pub fn deep(n: Arc<GoCell<Option<i64>>>) {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        show(Arc::new(GoCell::new(Some("deep".to_string()))));
        return;
    }
    deep(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))));
}

pub fn named(done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    show(Arc::new(GoCell::new(Some("go on a function".to_string()))));
    callers(Arc::new(GoCell::new(Some("callers in a goroutine".to_string()))));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = done.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

pub fn caught(what: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let what_defer_captured = what.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        callers(Arc::new(GoCell::new(Some({ let __arg_holder = what_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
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

pub fn ordinary() {
    {
        let __recv = T { n: Arc::new(GoCell::new(Some(1))), ..Default::default() };
        let __result = __recv.value();
        __result
    };
    __go_nil_recv_t_pointer((Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })))), Arc::new(GoCell::new(Some(3))));
    {
        let __recv = T { n: Arc::new(GoCell::new(Some(0))) };
        let __result = __recv.unnamed();
        __result
    };
    none();
    one(Arc::new(GoCell::new(Some(1))));
    blank(Arc::new(GoCell::new(Some(1))));
    variadic(Arc::new(GoCell::new(Some(vec![1, 2]))));
    generic::<i64>();
    generic_one::<String>(Arc::new(GoCell::new(Some("a".to_string()))));
    generic_closures::<String>(Arc::new(GoCell::new(Some("a".to_string()))));
    {
        let __recv = r#box::<i64> { p: Arc::new(GoCell::new(Some(1))), ..Default::default() };
        let __result = __recv.closures();
        __result
    };
    empty(
        Arc::new(GoCell::new(Some(AnonymousStruct1 {  }))),
        Arc::new(GoCell::new(Some([])))
    );
    results();
    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |n: Arc<GoCell<Option<i64>>>| {
        show(Arc::new(GoCell::new(Some("literal with one".to_string()))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(1)))) };
    panics();
    again();
    deep(Arc::new(GoCell::new(Some(60))));
    deep(Arc::new(GoCell::new(Some(120))));
    wait(Arc::new(GoCell::new(Some(Arc::new(move |done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| {
        let done_thread = Arc::new(GoCell::new((*done.lock().unwrap()).clone())); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        named(Arc::new(GoCell::new({ let __func_value = (*done_thread.lock().unwrap()).clone(); __func_value })));
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>))));
    wait(Arc::new(GoCell::new(Some(Arc::new(move |done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| {
        let mut __go_call_arg_1 = Arc::new(GoCell::new(Some(starter {
            done: Arc::new(GoCell::new({ let __func_value = (*done.lock().unwrap()).clone(); __func_value })),
            ..Default::default()
        })));
    let __go_call_arg_1_thread = { let __defer_receiver = (*__go_call_arg_1.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = __go_call_arg_1_thread.clone(); let __recv_ptr: *const starter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const starter }; let __result = unsafe { &*__recv_ptr }.run(Arc::new(GoCell::new(Some(1)))); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>))));
    wait(Arc::new(GoCell::new(Some(Arc::new(move |done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| {
        let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        show(Arc::new(GoCell::new(Some("go on a literal".to_string()))));;
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = done_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>))));
    wait(Arc::new(GoCell::new(Some(Arc::new(move |done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| {
        let done_thread = done.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some(1))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __closure = move |n: Arc<GoCell<Option<i64>>>| {
            let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        show(Arc::new(GoCell::new(Some("go in a goroutine".to_string()))));;
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = done_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });;
        };
        __closure(__go_arg_0);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>))));
    wait(Arc::new(GoCell::new(Some(Arc::new(move |done: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| {
        let done_closure_clone = done.clone(); time::after_func(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(1 as i64))))))), Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("a timer".to_string()))));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = done_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut wg = WaitGroup::new();
    wg.go(
        Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("wg.Go".to_string()))));
        callers(Arc::new(GoCell::new(Some("callers in wg.Go".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
    );
    wg.wait();
    wg.go(
        none,
    );
    wg.wait();
    { let __once = GoOnce::new().clone(); __once.r#do({ let __once_func = Arc::new(move || { none() }) as Arc<dyn Fn() -> () + Send + Sync>; move || __once_func() }) };
    let mut f = Arc::new(GoCell::new(Some(Arc::new(move || { none() }) as Arc<dyn Fn() -> () + Send + Sync>)));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let mut g = Arc::new(GoCell::new(Some({ let mut __recv = T { n: Arc::new(GoCell::new(Some(0))) }; Arc::new(move || { let mut __recv = __recv.clone(); __recv.value() }) as Arc<dyn Fn() -> () + Send + Sync> })));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = g.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
}

pub fn library() {
    { let __once = GoOnce::new().clone(); __once.r#do(|| {
        callers(Arc::new(GoCell::new(Some("once".to_string()))));
    }); };
    { let __f_holder = sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || {
        callers(Arc::new(GoCell::new(Some("OnceFunc".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    { let __f_holder = sync::once_value(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        callers(Arc::new(GoCell::new(Some("OnceValue".to_string()))));
        1
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)))); let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    let mut pool = sync_Pool {
        new: Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        callers(Arc::new(GoCell::new(Some("pool".to_string()))));
        Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>))),
        ..Default::default()
    };
    pool.get();
    let mut m: Arc<GoCell<Option<sync_Map>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __sync_value = (*m.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.store((1 as i64), (2 as i64));
    { let __sync_value = (*m.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.range(
        Arc::new(GoCell::new(Some(Arc::new(move |k: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| -> bool {
        callers(Arc::new(GoCell::new(Some("Map.Range".to_string()))));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool + Send + Sync>))),
    );
    {
        let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                0,
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    let mut f = ({ let val = {
        let __recv = reflect::make_func(Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("func()".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        callers(Arc::new(GoCell::new(Some("MakeFunc".to_string()))));
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    { let __sort_target = Arc::new(GoCell::new(Some(vec![2i64, 1i64]))).clone(); let __sort_less = Arc::new(GoCell::new(Some(Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        callers(Arc::new(GoCell::new(Some("sort.Slice".to_string()))));
        false
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    { let __cmp_holder = Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>| -> i64 {
        callers(Arc::new(GoCell::new(Some("slices.SortFunc".to_string()))));
        0
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))); let mut __sort_guard = Arc::new(GoCell::new(Some(vec![2i64, 1i64]))).lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = { let mut __cmp_guard = __cmp_holder.lock().unwrap(); let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(Arc::new(GoCell::new(Some(__a.clone()))), Arc::new(GoCell::new(Some(__b.clone())))) }; let __ord = __cmp.cmp(&0); __ord }); } };
    let (mut next, mut stop) = iter::pull::<i64>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        callers(Arc::new(GoCell::new(Some("iter.Pull".to_string()))));
        show(Arc::new(GoCell::new(Some("a coroutine".to_string()))));
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
    let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
    {
        let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let (mut next2, mut stop2) = iter::pull2::<i64, String>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>| {
        show(Arc::new(GoCell::new(Some("a coroutine of pairs".to_string()))));
        let (mut inner, mut stop) = iter::pull::<i64>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        show(Arc::new(GoCell::new(Some("a coroutine of a coroutine".to_string()))));
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
let mut inner = { let __generic_fn = (*inner.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
        {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = inner.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1))),
                Arc::new(GoCell::new(Some("".to_string())))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut next2 = { let __generic_fn = (*next2.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = Arc::new(GoCell::new(__results.1.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()))); let __r2 = __results.2; (__r0, __r1, __r2) }) as Arc<dyn Fn() -> (i64, Arc<GoCell<Option<String>>>, bool) + Send + Sync>))) };
    let mut stop2 = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop2)));
    {
        let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<String>>>, bool) + Send + Sync> = next2.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = stop2.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let _ = Arc::new(GoCell::new(Some(format!("{}", format!("{}", T { n: Arc::new(GoCell::new(Some(0))) })))));
    strings::map(Arc::new(GoCell::new(Some(Arc::new(move |r: Arc<GoCell<Option<i32>>>| -> i32 {
        callers(Arc::new(GoCell::new(Some("strings.Map".to_string()))));
        return { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i32>>>) -> i32 + Send + Sync>))), Arc::new(GoCell::new(Some("a".to_string()))));
    strings::fields_func(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move |r: Arc<GoCell<Option<i32>>>| -> bool {
        callers(Arc::new(GoCell::new(Some("FieldsFunc".to_string()))));
        false
    }) as Arc<dyn Fn(Arc<GoCell<Option<i32>>>) -> bool + Send + Sync>))));
    pprof::r#do(context::background(), pprof::labels(("a".to_string(), "b".to_string())), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>| {
        callers(Arc::new(GoCell::new(Some("pprof.Do".to_string()))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut done = GoChannel::<bool>::new();
    let done_closure_clone = done.clone(); time::after_func(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(1 as i64))))))), Arc::new(GoCell::new(Some(Arc::new(move || {
        callers(Arc::new(GoCell::new(Some("AfterFunc".to_string()))));
        { let __send_chan = &done_closure_clone; let __send_value = true; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    done.recv().unwrap_or_default();
    let (mut ctx, mut cancel) = context::with_cancel(context::background().clone());
    let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
    let done_closure_clone = done.clone(); context::after_func(ctx.clone(), Arc::new(GoCell::new(Some(Arc::new(move || {
        callers(Arc::new(GoCell::new(Some("context.AfterFunc".to_string()))));
        { let __send_chan = &done_closure_clone; let __send_value = true; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    {
        let __f: GoCancelFunc = cancel.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    done.recv().unwrap_or_default();
    let mut __rf_done_24: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = maps::keys(Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(1i64, Arc::new(GoCell::new(Some(1i64))))]))))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<i64>>>| -> bool {
        callers(Arc::new(GoCell::new(Some("range over maps.Keys".to_string()))));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_24.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
}

pub fn once() {
    let mut f = sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new("func".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    caught(Arc::new(GoCell::new(Some("OnceFunc panics".to_string()))), Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })));
    caught(Arc::new(GoCell::new(Some("OnceFunc again".to_string()))), Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })));
    let mut v = sync::once_value(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        std::panic::panic_any(Box::new("value".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))));
    let mut v = Arc::new(GoCell::new(GoFuncValue::go_func_value(&v)));
    let v_closure_clone = v.clone(); caught(
        Arc::new(GoCell::new(Some("OnceValue panics".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = v_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let v_closure_clone = v.clone(); caught(
        Arc::new(GoCell::new(Some("OnceValue again".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = v_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut vs = sync::once_values(Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, i64) {
        std::panic::panic_any(Box::new("values".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> (i64, i64) + Send + Sync>))));
    let mut vs = Arc::new(GoCell::new(GoFuncValue::go_func_value(&vs)));
    let vs_closure_clone = vs.clone(); caught(
        Arc::new(GoCell::new(Some("OnceValues panics".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn() -> (i64, i64) + Send + Sync> = vs_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let vs_closure_clone = vs.clone(); caught(
        Arc::new(GoCell::new(Some("OnceValues again".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn() -> (i64, i64) + Send + Sync> = vs_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    { let __f_holder = sync::once_values(Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, i64) {
        callers(Arc::new(GoCell::new(Some("OnceValues".to_string()))));
        (1, 2)
    }) as Arc<dyn Fn() -> (i64, i64) + Send + Sync>)))); let __f: Arc<dyn Fn() -> (i64, i64) + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    caught(
        Arc::new(GoCell::new(Some("Once panics".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __once = GoOnce::new().clone(); __once.r#do(|| {
        std::panic::panic_any(Box::new("once".to_string()) as Box<dyn Any + Send + Sync>);
    }); };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn crash(how: Arc<GoCell<Option<String>>>) {
    { let _switch_val = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == ("goroutine".to_string()) {
            std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        panics();;
        one2(Arc::new(GoCell::new(Some(3))));;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
            time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))))))));
        } else if _switch_val == ("group".to_string()) {
            let mut wg = WaitGroup::new();
            wg.go(
                Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new("in a group".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            );
            wg.wait();
        } else if _switch_val == ("once".to_string()) {
            { let __f_holder = sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ let __err_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("once".to_string()))))).clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        } else if _switch_val == ("goexit".to_string()) {
            std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
__defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        callers(Arc::new(GoCell::new(Some("Goexit".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));;
        { let __f_holder = sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || { runtime::goexit() }) as Arc<dyn Fn() -> () + Send + Sync>)))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };;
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
            time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))))))));
        } else if _switch_val == ("main".to_string()) {
            one2(Arc::new(GoCell::new(Some(2))));
        }
    }
}

pub fn crashes() {
    for how in &vec!["main".to_string(), "goroutine".to_string(), "group".to_string(), "once".to_string(), "goexit".to_string()] {
        let mut stderr: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
        let mut child = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, (how.clone(),));
        { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(stderr.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*child.lock().unwrap().as_mut().unwrap()).stderr.lock().unwrap() = __iface_value.map(|__io| go2rust_stdlib_stubs::GoStubWriter::__go_from_fn({ let __io = std::sync::Mutex::new(__io); move |__data: &[u8]| { let _ = __io.lock().unwrap().write(Arc::new(GoCell::new(Some(Vec::from(__data))))); } })); };
        let mut err = { let __recv = child.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.run(); __result };
        print!("== crash: {}, {}\n{}", format!("{}", how), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*clean({ let __recv = stderr.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }).lock().unwrap().as_ref().unwrap())));
    }
}

pub fn one2(n: Arc<GoCell<Option<i64>>>) {
    std::panic::panic_any(Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>);
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::context::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_race::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::iter::__go_init_all();
    ::math_bits::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        crash(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }))));
        return;
    }
    ordinary();
    library();
    once();
    crashes();
}

pub fn __go_nil_recv_t_pointer(t: Arc<GoCell<Option<T>>>, n: Arc<GoCell<Option<i64>>>) {
    show(Arc::new(GoCell::new(Some("pointer method".to_string()))));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for T {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for T {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<P: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for r#box<P> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<P: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for r#box<P> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for starter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for starter {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}
