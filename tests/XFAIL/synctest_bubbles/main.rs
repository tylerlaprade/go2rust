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
use std::fmt::{Display};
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
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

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

struct GoMutex {
    inner: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
    is_nil: bool,
}

struct GoMutexGuard {
    mutex: GoMutex,
    active: bool,
}

impl GoMutex {
    fn new() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    fn nil() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: true,
        }
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn lock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        go_cell_check_none_held("a sync.Mutex");
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        while *locked {
            locked = ready.wait(locked).unwrap();
        }
        *locked = true;
    }

    fn unlock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        if !*locked {
            panic!("sync.Mutex: unlock of unlocked mutex");
        }
        *locked = false;
        ready.notify_one();
    }

    fn guard(&self) -> GoMutexGuard {
        self.lock();
        GoMutexGuard {
            mutex: self.clone(),
            active: true,
        }
    }
}

impl Drop for GoMutexGuard {
    fn drop(&mut self) {
        if self.active {
            self.mutex.unlock();
            self.active = false;
        }
    }
}

impl Default for GoMutex {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for GoMutex {
    fn clone(&self) -> Self {
        GoMutex {
            inner: self.inner.clone(),
            is_nil: self.is_nil,
        }
    }
}

impl std::fmt::Debug for GoMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Mutex")
    }
}

// A Locker a sync.Cond waits with.
trait GoCondLocker: Send + Sync {
    fn go_lock(&self);
    fn go_unlock(&self);
}

#[derive(Clone)]
struct GoCondLockerHandle(std::sync::Arc<dyn GoCondLocker>);

impl GoCondLockerHandle {
    fn lock(&self) {
        self.0.go_lock();
    }

    fn unlock(&self) {
        self.0.go_unlock();
    }
}

#[derive(Clone)]
struct GoCond {
    pub l: GoCondLockerHandle,
    // Tickets issued and tickets admitted.
    inner: std::sync::Arc<(std::sync::Mutex<(u64, u64)>, std::sync::Condvar)>,
    is_nil: bool,
}

impl GoCond {
    // A zero sync.Cond, which has no Locker yet.
    fn new() -> Self {
        GoCond::with_locker(GoCondNoLocker)
    }

    fn with_locker<L: GoCondLocker + 'static>(__locker: L) -> Self {
        GoCond {
            l: GoCondLockerHandle(std::sync::Arc::new(__locker)),
            inner: std::sync::Arc::new((std::sync::Mutex::new((0, 0)), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    // A nil *sync.Cond.
    fn nil() -> Self {
        GoCond { is_nil: true, ..GoCond::new() }
    }

    fn go_is_nil(&self) -> bool {
        self.is_nil
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn go_ptr_key(&self) -> usize {
        if self.is_nil { 0 } else { std::sync::Arc::as_ptr(&self.inner) as *const () as usize }
    }

    fn check_nil(&self) {
        if self.is_nil {
            panic!("runtime error: invalid memory address or nil pointer dereference");
        }
    }

    fn wait(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let __ticket = {
            let mut __tickets = __state.lock().unwrap();
            __tickets.0 += 1;
            __tickets.0 - 1
        };
        self.l.unlock();
        go_cell_check_none_held("a sync.Cond");
        {
            let mut __tickets = __state.lock().unwrap();
            while __tickets.1 <= __ticket {
                __tickets = __ready.wait(__tickets).unwrap();
            }
        }
        self.l.lock();
    }

    fn signal(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        if __tickets.1 < __tickets.0 {
            __tickets.1 += 1;
        }
        __ready.notify_all();
    }

    fn broadcast(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        __tickets.1 = __tickets.0;
        __ready.notify_all();
    }
}

// A zero sync.Cond has no Locker: Wait on it panics, as on Go's nil L.
struct GoCondNoLocker;

impl GoCondLocker for GoCondNoLocker {
    fn go_lock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }

    fn go_unlock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }
}

impl Default for GoCond {
    fn default() -> Self {
        GoCond::new()
    }
}

impl std::fmt::Debug for GoCond {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Cond")
    }
}

impl GoCondLocker for GoMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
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
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<context::r#mod::deadlineExceededError>(), target.downcast_ref::<context::r#mod::deadlineExceededError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<time::zoneinfo_read::fileSizeError>(), target.downcast_ref::<time::zoneinfo_read::fileSizeError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<time::format::ParseError>(), target.downcast_ref::<time::format::ParseError>()) { return Arc::ptr_eq(&__a.layout, &__b.layout); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<time::format::ParseError>>(), target.downcast_ref::<GoPointerError<time::format::ParseError>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<time::format::ParseError>>(), target.downcast_ref::<time::format::ParseError>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.layout, &__b.layout)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<time::format::ParseError>(), target.downcast_ref::<GoPointerError<time::format::ParseError>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.layout, &__b.layout)); }
    false
}

#[derive(Clone)]
pub struct GoSliceElemPtr<T> {
    slice: Arc<GoCell<Option<Vec<T>>>>,
    index: usize,
    /// The element's identity when the pointer was made with the slice
    /// free to borrow; otherwise identity reads it from the slice.
    id: Option<(usize, usize)>,
}

pub struct GoSliceElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoSliceElemMutRef<T: Clone> {
    slice: Arc<GoCell<Option<Vec<T>>>>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

/// Held for one step on a slice element: an element guard's write-back, or
/// a sync/atomic read-modify-write. Two slices can share a backing array
/// under two header locks, as a slice passed to a goroutine's function and
/// the caller's slice do, and with only the header's lock two such steps on
/// one element could overlap. It is taken after the header's lock, and
/// nothing else is locked or run while it is held.
fn go_elem_step_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|__poisoned| __poisoned.into_inner())
}

pub trait GoArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize>: Send + Sync {
    fn borrow_at(&self, index: usize) -> Option<T>;
    fn assign_at(&self, index: usize, value: Option<T>);
    /// Changes the element in place under the lock of the array that holds
    /// it, so a write to one element of a row leaves the row's others as
    /// they are now.
    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T));
    fn identity_at(&self, index: usize) -> (*const (), usize);
}

#[derive(Clone)]
pub struct GoDirectArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize> {
    array: Arc<GoCell<Option<[T; N]>>>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemBacking<T, N> for GoDirectArrayElemBacking<T, N> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.array.lock().unwrap();
        guard.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.array.lock().unwrap().as_mut() {
                values[index] = value;
            }
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        if let Some(values) = self.array.lock().unwrap().as_mut() {
            f(&mut values[index]);
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Arc::as_ptr(&self.array) as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoNestedArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> {
    outer: Arc<GoCell<Option<[[T; N]; OUT]>>>,
    outer_index: usize,
}

impl<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoNestedArrayElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.outer.lock().unwrap();
        guard.as_ref().and_then(|values| values.get(self.outer_index)).and_then(|inner| inner.get(index)).cloned()
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.outer.lock().unwrap().as_mut() {
                values[self.outer_index][index] = value;
            }
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        if let Some(values) = self.outer.lock().unwrap().as_mut() {
            f(&mut values[self.outer_index][index]);
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Arc::as_ptr(&self.outer) as *const (), self.outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromElemBacking<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> {
    parent: GoArrayElemPtr<[T; N], OUT>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoArrayElemFromElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let inner = self.parent.borrow();
        inner.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        // Only this element of the row is written: a copy of the whole row
        // written back would undo a write to another of its elements.
        let mut value = value;
        self.update_at(index, &mut |slot| {
            if let Some(value) = value.take() {
                *slot = value;
            }
        });
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        self.parent.backing.update_at(self.parent.index, &mut |row: &mut [T; N]| f(&mut row[index]));
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        let (base, outer_index) = self.parent.identity();
        (base, outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromGoPtrBacking<T: Clone + Send + Sync + 'static, const N: usize> {
    parent: GoPtr<[T; N]>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemBacking<T, N> for GoArrayElemFromGoPtrBacking<T, N> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let inner = self.parent.borrow();
        inner.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            self.parent.with_mut(|values| {
                values[index] = value;
            });
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        self.parent.atomic_update(|values| f(&mut values[index]));
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (self.parent.addr() as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoArrayElemPtr<T: Clone + Send + Sync + 'static, const N: usize> {
    backing: Arc<dyn GoArrayElemBacking<T, N> + Send + Sync>,
    index: usize,
}

pub struct GoArrayElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoArrayElemMutRef<T: Clone + Send + Sync + 'static, const N: usize> {
    backing: Arc<dyn GoArrayElemBacking<T, N> + Send + Sync>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

impl<T> GoSliceElemPtr<T> {
    pub fn new(slice: Arc<GoCell<Option<Vec<T>>>>, index: usize) -> Self {
        // &s[i] panics, as indexing does, when i is not below len(s). A
        // slice already borrowed for the expression is not checked.
        if let Ok(__guard) = slice.try_lock() {
            let __len = __guard.as_ref().map_or(0, |__values| __values.len());
            if index >= __len {
                drop(__guard);
                panic!("index out of bounds: the len is {} but the index is {}", __len, index);
            }
            // Hold the backing array the slice has now, not the variable.
            let __header = (*__guard).clone();
            drop(__guard);
            // The element's address, taken now: nothing else can lock
            // the copy, and == need not wait for it.
            let __id = __header.as_ref().map(|__slice| ((__slice.as_slice().as_ptr() as usize).wrapping_add(index.wrapping_mul(std::mem::size_of::<T>())), 0));
            return GoSliceElemPtr { slice: std::sync::Arc::new(GoCell::new(__header)), index, id: __id };
        }
        GoSliceElemPtr { slice, index, id: None }
    }

    /// The array and element the pointer names, for == between pointers.
    pub fn identity(&self) -> (usize, usize) {
        if let Some(__id) = self.id {
            return __id;
        }
        if let Ok(__guard) = self.slice.try_lock() {
            if let Some(__slice) = __guard.as_ref() {
                let __base = __slice.as_slice().as_ptr() as usize;
                return (__base.wrapping_add(self.index.wrapping_mul(std::mem::size_of::<T>())), 0);
            }
        }
        (Arc::as_ptr(&self.slice) as *const () as usize, self.index)
    }

    pub fn slice_handle(&self) -> Arc<GoCell<Option<Vec<T>>>> {
        self.slice.clone()
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

impl<T: Clone> GoSliceElemPtr<T> {
    pub fn borrow(&self) -> GoSliceElemRef<T> {
        let guard = self.slice.lock().unwrap();
        GoSliceElemRef {
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
        }
    }

    pub fn borrow_mut(&self) -> GoSliceElemMutRef<T> {
        let guard = self.slice.lock().unwrap();
        GoSliceElemMutRef {
            slice: self.slice.clone(),
            index: self.index,
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
            dirty: false,
        }
    }

    /// The element as the guard of a cell, for code written against a
    /// Mutex-held value: *p and *p += v in a goroutine's function (#504).
    #[allow(dead_code)]
    pub fn lock(&self) -> Result<GoSliceElemMutRef<T>, std::convert::Infallible> {
        Ok(self.borrow_mut())
    }

    /// A sync/atomic read-modify-write of the element: f runs under the
    /// slice's lock and the element step lock, so two goroutines'
    /// operations on the element do not both start from its old value,
    /// even through two slices over one backing array. The locks are held
    /// for f only.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.slice.lock().unwrap();
        let _step = go_elem_step_lock();
        let values = guard.as_mut().expect("nil pointer dereference");
        f(values.get_mut(self.index).expect("nil pointer dereference"))
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemPtr<T, N> {
    pub fn new(array: Arc<GoCell<Option<[T; N]>>>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoDirectArrayElemBacking { array }),
            index,
        }
    }

    pub fn nested<const OUT: usize>(outer: Arc<GoCell<Option<[[T; N]; OUT]>>>, outer_index: usize, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoNestedArrayElemBacking { outer, outer_index }),
            index,
        }
    }

    pub fn from_array_elem<const OUT: usize>(parent: GoArrayElemPtr<[T; N], OUT>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoArrayElemFromElemBacking { parent }),
            index,
        }
    }

    pub fn from_go_ptr(parent: GoPtr<[T; N]>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoArrayElemFromGoPtrBacking { parent }),
            index,
        }
    }

    pub fn borrow(&self) -> GoArrayElemRef<T> {
        GoArrayElemRef {
            value: self.backing.borrow_at(self.index),
        }
    }

    pub fn borrow_mut(&self) -> GoArrayElemMutRef<T, N> {
        GoArrayElemMutRef {
            backing: self.backing.clone(),
            index: self.index,
            value: self.backing.borrow_at(self.index),
            dirty: false,
        }
    }

    /// The element as the guard of a cell, for code written against a
    /// Mutex-held value: sync/atomic's Load and Store on &a[i].
    #[allow(dead_code)]
    pub fn lock(&self) -> Result<GoArrayElemMutRef<T, N>, std::convert::Infallible> {
        Ok(self.borrow_mut())
    }

    /// A sync/atomic read-modify-write of the element, under the lock of
    /// the array that holds it, as a slice element's is.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut result = None;
        let mut callback = Some(f);
        self.backing.update_at(self.index, &mut |value| {
            let f = callback.take().expect("array element atomic update called twice");
            result = Some(f(value));
        });
        result.expect("nil pointer dereference")
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut value = self.backing.borrow_at(self.index).expect("nil pointer dereference");
        let result = f(&mut value);
        self.backing.assign_at(self.index, Some(value));
        result
    }

    pub fn identity(&self) -> (*const (), usize) {
        self.backing.identity_at(self.index)
    }
}

impl<T: Clone> std::ops::Deref for GoSliceElemRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone> std::ops::Deref for GoSliceElemMutRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone> std::ops::DerefMut for GoSliceElemMutRef<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: Clone> Drop for GoSliceElemMutRef<T> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        if let Some(value) = self.value.clone() {
            let mut slice = self.slice.lock().unwrap();
            let _step = go_elem_step_lock();
            if let Some(values) = slice.as_mut() {
                values[self.index] = value;
            }
        }
    }
}

impl<T: Clone> std::ops::Deref for GoArrayElemRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> std::ops::Deref for GoArrayElemMutRef<T, N> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> std::ops::DerefMut for GoArrayElemMutRef<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> Drop for GoArrayElemMutRef<T, N> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        self.backing.assign_at(self.index, self.value.clone());
    }
}

pub trait GoArrayElemPtrDyn<T: Send + Sync + 'static>: Send + Sync {
    fn borrow_dyn(&self) -> Option<T>;
    fn assign_dyn(&self, value: Option<T>);
    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T));
    /// Changes the element in place under the lock of what holds it.
    fn update_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.with_mut_dyn(f)
    }
    fn identity_dyn(&self) -> (*const (), usize);
}

pub struct GoForeignArrayElemPtrDyn<T: Send + Sync + 'static> {
    borrow: Arc<dyn Fn() -> Option<T> + Send + Sync>,
    assign: Arc<dyn Fn(Option<T>) + Send + Sync>,
    with_mut: Arc<dyn Fn(&mut dyn FnMut(&mut T)) + Send + Sync>,
    identity: Arc<dyn Fn() -> (*const (), usize) + Send + Sync>,
}

impl<T: Send + Sync + 'static> GoArrayElemPtrDyn<T> for GoForeignArrayElemPtrDyn<T> {
    fn borrow_dyn(&self) -> Option<T> {
        (self.borrow)()
    }

    fn assign_dyn(&self, value: Option<T>) {
        (self.assign)(value)
    }

    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        (self.with_mut)(f)
    }

    fn identity_dyn(&self) -> (*const (), usize) {
        (self.identity)()
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemPtrDyn<T> for GoArrayElemPtr<T, N> {
    fn borrow_dyn(&self) -> Option<T> {
        (*self.borrow()).clone()
    }

    fn assign_dyn(&self, value: Option<T>) {
        *self.borrow_mut() = value;
    }

    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.with_mut(|value| f(value));
    }

    fn update_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.backing.update_at(self.index, f);
    }

    fn identity_dyn(&self) -> (*const (), usize) {
        self.identity()
    }
}

pub enum GoPtr<T: Send + Sync + 'static> {
    Nil,
    Raw(usize),
    Local(Arc<GoCell<Option<T>>>),
    SliceElem(GoSliceElemPtr<T>),
    ArrayElem(Arc<dyn GoArrayElemPtrDyn<T> + Send + Sync>),
}

impl<T: Send + Sync + 'static> Clone for GoPtr<T> {
    fn clone(&self) -> Self {
        match self {
            GoPtr::Nil => GoPtr::Nil,
            GoPtr::Raw(addr) => GoPtr::Raw(*addr),
            GoPtr::Local(value) => GoPtr::Local(value.clone()),
            GoPtr::SliceElem(value) => GoPtr::SliceElem(GoSliceElemPtr { slice: value.slice.clone(), index: value.index, id: value.id }),
            GoPtr::ArrayElem(value) => GoPtr::ArrayElem(value.clone()),
        }
    }
}

impl<T: Send + Sync + 'static> GoPtr<T> {
    pub fn nil() -> Self {
        GoPtr::Nil
    }

    pub fn raw(addr: usize) -> Self {
        if addr == 0 {
            GoPtr::Nil
        } else {
            GoPtr::Raw(addr)
        }
    }

    pub fn local(value: Arc<GoCell<Option<T>>>) -> Self {
        if value.lock().unwrap().is_none() {
            GoPtr::Nil
        } else {
            GoPtr::Local(value)
        }
    }

    pub fn slice_elem(value: GoSliceElemPtr<T>) -> Self {
        GoPtr::SliceElem(value)
    }

    pub fn slice_elem_opt(value: Option<GoSliceElemPtr<T>>) -> Self {
        match value {
            Some(value) => GoPtr::SliceElem(value),
            None => GoPtr::Nil,
        }
    }

    pub fn array_elem<const N: usize>(value: GoArrayElemPtr<T, N>) -> Self
    where
        T: Clone,
    {
        GoPtr::ArrayElem(Arc::new(value))
    }

    pub fn array_elem_opt<const N: usize>(value: Option<GoArrayElemPtr<T, N>>) -> Self
    where
        T: Clone,
    {
        match value {
            Some(value) => GoPtr::ArrayElem(Arc::new(value)),
            None => GoPtr::Nil,
        }
    }

    pub fn array_elem_foreign(
        borrow: Arc<dyn Fn() -> Option<T> + Send + Sync>,
        assign: Arc<dyn Fn(Option<T>) + Send + Sync>,
        with_mut: Arc<dyn Fn(&mut dyn FnMut(&mut T)) + Send + Sync>,
        identity: Arc<dyn Fn() -> (*const (), usize) + Send + Sync>,
    ) -> Self {
        GoPtr::ArrayElem(Arc::new(GoForeignArrayElemPtrDyn {
            borrow,
            assign,
            with_mut,
            identity,
        }))
    }

    pub fn is_nil(&self) -> bool {
        match self {
            GoPtr::Nil => true,
            GoPtr::Raw(addr) => *addr == 0,
            GoPtr::Local(value) => value.lock().unwrap().is_none(),
            GoPtr::SliceElem(value) => {
                let guard = value.slice.lock().unwrap();
                guard.as_ref().and_then(|values| values.get(value.index)).is_none()
            }
            GoPtr::ArrayElem(value) => value.identity_dyn().0.is_null(),
        }
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        match self {
            GoPtr::Nil => panic!("nil pointer dereference"),
            GoPtr::Raw(_) => panic!("raw unsafe pointer mutable borrow requires unsafe pointee support"),
            GoPtr::Local(slot) => {
                let mut guard = slot.lock().unwrap();
                f(guard.as_mut().unwrap())
            }
            GoPtr::SliceElem(slot) => {
                let mut guard = slot.slice.lock().unwrap();
                let values = guard.as_mut().expect("nil pointer dereference");
                f(values.get_mut(slot.index).expect("nil pointer dereference"))
            }
            GoPtr::ArrayElem(slot) => {
                let mut result = None;
                let mut callback = Some(f);
                slot.with_mut_dyn(&mut |value| {
                    let f = callback.take().expect("array element pointer mutable borrow called twice");
                    result = Some(f(value));
                });
                result.expect("nil pointer dereference")
            }
        }
    }

    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        match (left, right) {
            (GoPtr::Nil, GoPtr::Nil) => true,
            (GoPtr::Raw(_), _) | (_, GoPtr::Raw(_)) => left.addr() == right.addr(),
            (GoPtr::Local(left), GoPtr::Local(right)) => Arc::ptr_eq(left, right),
            (GoPtr::SliceElem(left), GoPtr::SliceElem(right)) => {
                left.identity() == right.identity()
            }
            (GoPtr::ArrayElem(left), GoPtr::ArrayElem(right)) => left.identity_dyn() == right.identity_dyn(),
            _ => false,
        }
    }

    pub fn addr(&self) -> usize {
        match self {
            GoPtr::Nil => 0,
            GoPtr::Raw(addr) => *addr,
            GoPtr::Local(value) => Arc::as_ptr(value) as usize,
            GoPtr::SliceElem(value) => {
                let (base, index) = value.identity();
                base.wrapping_add(index)
            }
            GoPtr::ArrayElem(value) => {
                let (base, index) = value.identity_dyn();
                (base as usize).wrapping_add(index)
            }
        }
    }
}

impl<T: Clone + Send + Sync + 'static> GoPtr<T> {
    /// The pointee, read the way the generated code reads a cell in a
    /// program with goroutines, ptr.lock().unwrap(), as borrow() is in one
    /// without: a []*T or map[K]*T element read through the cell path.
    pub fn lock(&self) -> Result<Option<T>, std::convert::Infallible> {
        Ok(self.borrow())
    }

    /// A sync/atomic read-modify-write of the pointee, under the lock of
    /// what holds it.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        match self {
            GoPtr::SliceElem(slot) => slot.atomic_update(f),
            GoPtr::ArrayElem(slot) => {
                let mut result = None;
                let mut callback = Some(f);
                slot.update_dyn(&mut |value| {
                    let f = callback.take().expect("array element atomic update called twice");
                    result = Some(f(value));
                });
                result.expect("nil pointer dereference")
            }
            // with_mut holds the variable's lock while f runs.
            _ => self.with_mut(f),
        }
    }

    pub fn borrow(&self) -> Option<T> {
        match self {
            GoPtr::Nil => None,
            GoPtr::Raw(_) => panic!("raw unsafe pointer dereference requires unsafe pointee support"),
            GoPtr::Local(value) => (*value.lock().unwrap()).clone(),
            GoPtr::SliceElem(value) => (*value.borrow()).clone(),
            GoPtr::ArrayElem(value) => value.borrow_dyn(),
        }
    }

    pub fn assign(&self, value: Option<T>) {
        match self {
            GoPtr::Nil => panic!("nil pointer dereference"),
            GoPtr::Raw(_) => panic!("raw unsafe pointer assignment requires unsafe pointee support"),
            GoPtr::Local(slot) => *slot.lock().unwrap() = value,
            GoPtr::SliceElem(slot) => *slot.borrow_mut() = value,
            GoPtr::ArrayElem(slot) => slot.assign_dyn(value),
        }
    }
}

impl<T: Send + Sync + 'static> Default for GoPtr<T> {
    fn default() -> Self {
        GoPtr::Nil
    }
}

impl<T: Send + Sync + 'static> std::fmt::Debug for GoPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_nil() {
            write!(f, "<nil>")
        } else {
            write!(f, "<ptr>")
        }
    }
}

pub(crate) static shared_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<WaitGroup>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *shared_1.lock().unwrap() = Some(Default::default());
}


pub fn run(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>>>>) {
    println!("{} {}", format!("{}", "---".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    synctest::test({
        let __owner = Arc::new(GoCell::new(Some(testing_T { ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().common.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    }, f.clone());
}

pub fn panics(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut r = go_recover();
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
        print!("{}: {} {} {}\n", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __type_name = match r.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", isRuntime));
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
    ::context::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_race::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::iter::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    __go_init_all();
    run(
        Arc::new(GoCell::new(Some("clock".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut start = time::now();
        println!("{}", format!("{}", (*{ let __recv = start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.u_t_c(); __result }.lock().unwrap().as_ref().unwrap())));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((36 as i64 * time::HOUR) as i64))))))));
        println!("{} {}", format!("{}", (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*{
            let __recv = time::now();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).u_t_c();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("order".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut start = time::now();
        let mut mu = GoMutex::new();
        let mut log: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
        let mut log_closure_clone = log.clone(); let mu_closure_clone = mu.clone(); let start_closure_clone = start.clone(); let mut note = Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| {
        let mut log_closure_clone = log_closure_clone.clone();
        let __mutex_guard_source_297 = mu_closure_clone.clone(); let __mutex_guard_297 = __mutex_guard_source_297.guard();
        // mu.Unlock() handled by RAII guard
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = log_closure_clone.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}{}{}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "@".to_string()), format!("{}", (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *log_closure_clone.lock().unwrap() = __slice_header; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync>)));
        for i in 0..((5) as i64) {
        let i_thread = i.clone(); let note_thread = note.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some({ let __tmp_x = time::r#mod::Duration_(Arc::new(GoCell::new(Some(({ let __tmp_x = 5; let __tmp_y = i_thread; __tmp_x - __tmp_y }) as i64)))); let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64)))); __tmp_x * __tmp_y }))));;
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> = note_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "g".to_string()), format!("{}", i_thread)))))
            )
        };;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
        let note_closure_clone = note.clone(); time::after_func(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2500 as i64 * time::MILLISECOND) as i64))))))), Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> = note_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some("after".to_string())))
            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        let note_closure_clone = note.clone(); let mut stopped = time::after_func(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((time::SECOND / 2 as i64) as i64))))))), Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> = note_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some("never".to_string())))
            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        println!("{}", format!("{}", { let __recv = stopped.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.stop(); __result }));
        synctest::wait();
        println!("{}", format!("{}", ({ let __len = (*log.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((3 as i64 * time::SECOND) as i64))))))));
        synctest::wait();
        println!("{}", format!("{}", ({ let __len = (*log.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))))))));
        println!("{}", format!("{}", format_slice(&log)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("channels".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let (mut jobs, mut results) = (GoChannel::<i64>::new(), GoChannel::<i64>::new_buffered(3 as usize));
        let mut wg = WaitGroup::new();
        for _ in 0..((3) as i64) {
        let jobs_closure_clone = jobs.clone(); let results_closure_clone = results.clone(); wg.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for j in jobs_closure_clone.clone() {
        time::sleep(Arc::new(GoCell::new(Some({ let __tmp_x = time::r#mod::Duration_(Arc::new(GoCell::new(Some(j as i64)))); let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MILLISECOND as i64)))); __tmp_x * __tmp_y }))));
        { let __send_chan = &results_closure_clone; let __send_value = { let __tmp_x = j; let __tmp_y = j; __tmp_x * __tmp_y }; __send_chan.send(__send_value); }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        let jobs_thread = jobs.clone(); let results_thread = results.clone(); let wg_thread = wg.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        for i in 0..((9) as i64) {
        { let __send_chan = &jobs_thread; let __send_value = i; __send_chan.send(__send_value); }
    };
        jobs_thread.close();;
        wg_thread.wait();;
        results_thread.close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        let mut sum = Arc::new(GoCell::new(Some(0i64)));
        for r in results.clone() {
        { let __rhs = r; let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
        println!("{}", format!("{}", { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("context".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        const timeout: i64 = 5 as i64 * time::SECOND;

        let (mut ctx, mut cancel) = context::with_timeout({ let __recv = t.clone(); let __recv_ptr: *mut testing_T = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut testing_T }; let __result = unsafe { &mut *__recv_ptr }.context(); __result }.clone(), Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(timeout as i64))))))));
let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
        let cancel_defer_captured = Arc::new(GoCell::new((*cancel.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: GoCancelFunc = cancel_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((timeout as i64 - time::NANOSECOND) as i64))))))));
        synctest::wait();
        println!("{}", format!("{}", { let __text = match { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::NANOSECOND as i64))))))));
        synctest::wait();
        println!("{} {}", format!("{}", { let __text = match { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = context::DeadlineExceeded.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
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
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("ticker".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut tick: GoPtr<time::tick::Ticker> = {
            let __go_ptr = time::new_ticker(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64)))))))).clone();
            match __go_ptr {
                time::GoPtr::Nil => GoPtr::nil(),
                time::GoPtr::Local(__value) => GoPtr::local(__value.clone()),
                time::GoPtr::Raw(__addr) => GoPtr::raw(__addr),
                time::GoPtr::SliceElem(__value) => GoPtr::slice_elem(GoSliceElemPtr::new(__value.slice_handle(), __value.index())),
                time::GoPtr::ArrayElem(__value) => GoPtr::array_elem_foreign(std::sync::Arc::new({ let __value = __value.clone(); move || __value.borrow_dyn() }), std::sync::Arc::new({ let __value = __value.clone(); move |__assigned| __value.assign_dyn(__assigned) }), std::sync::Arc::new({ let __value = __value.clone(); move |__callback| __value.with_mut_dyn(__callback) }), std::sync::Arc::new({ let __value = __value.clone(); move || __value.identity_dyn() })),
            }
        };
        let mut done = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((3500 as i64 * time::MILLISECOND) as i64))))))));
        let mut start = time::now();
        let mut n = Arc::new(GoCell::new(Some(0i64)));
    '__go_loop_1: loop {
        {
    let __go_select_channel_0 = { let __ptr_value = tick.with_mut(|__ptr_value| __ptr_value.c.clone()); __ptr_value }.clone();
    let __go_select_channel_1 = done.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let at = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut at = Arc::new(GoCell::new(Some(at)));
            println!("{} {}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __recv = at.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.sub(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }.lock().unwrap().as_ref().unwrap())));
            { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }; continue '__go_loop_1;
            break;
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
        break;
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let __result = tick.with_mut(|__recv_value| __recv_value.reset(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))))))))); __result };
        println!("{}", format!("{}", (*({ let __ptr_value = tick.with_mut(|__ptr_value| __ptr_value.c.clone()); __ptr_value }.recv().unwrap_or_default()).sub(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap())));
        { let __result = tick.with_mut(|__recv_value| __recv_value.stop()); __result };
        let mut now = time::new_timer(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0 as i64))))))));
        println!("{} {} {}", format!("{}", (*({ let __channel = (*now.lock().unwrap().as_ref().unwrap()).c.clone(); __channel }.recv().unwrap_or_default()).sub(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = now.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.reset(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64)))))))); __result }), format!("{}", { let __recv = now.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.stop(); __result }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("cond".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut mu = GoMutex::new();
        let mut c = GoCond::with_locker(mu.clone());
        let (mut ready, mut seen) = (Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some(0i64))));
        for _ in 0..((3) as i64) {
        let c_thread = c.clone(); let mu_thread = mu.clone(); let ready_thread = ready.clone(); let mut seen_thread = seen.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let __mutex_guard_source_2252 = mu_thread.clone(); let __mutex_guard_2252 = __mutex_guard_source_2252.guard();;
        // mu.Unlock() handled by RAII guard;
        while !{ let __v = (*ready_thread.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        c_thread.wait();
    };
        { let mut guard = seen_thread.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
        synctest::wait();
        println!("{}", format!("{}", { let __v = (*seen.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        let __mutex_guard_source_2383 = mu.clone(); let __mutex_guard_2383 = __mutex_guard_source_2383.guard();
        { let new_val = true; *ready.lock().unwrap() = Some(new_val); };
        std::mem::drop(__mutex_guard_2383);
        c.broadcast();
        synctest::wait();
        println!("{}", format!("{}", { let __v = (*seen.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("pull".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let (mut next, mut stop) = iter::pull::<time::r#mod::Duration_>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<time::r#mod::Duration_>>>) -> bool + Send + Sync>>>>| {
        let mut start = time::now();
        while {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<time::r#mod::Duration_>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
            )
        } {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))))));
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<time::r#mod::Duration_>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = Arc::new(GoCell::new(__results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()))); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (Arc<GoCell<Option<time::r#mod::Duration_>>>, bool) + Send + Sync>))) };
let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
        for _ in 0..((3) as i64) {
        let (mut __go_mv_1_0, mut __go_mv_1_1) = {
            let __f: Arc<dyn Fn() -> (Arc<GoCell<Option<time::r#mod::Duration_>>>, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", { let __v = (*__go_mv_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_1_1));
    }
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        let (mut __go_mv_2_0, mut __go_mv_2_1) = {
            let __f: Arc<dyn Fn() -> (Arc<GoCell<Option<time::r#mod::Duration_>>>, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
println!("{} {}", format!("{}", { let __v = (*__go_mv_2_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_2_1));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("goexit".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut wg = WaitGroup::new();
        wg.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))))));
        runtime::goexit();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
        wg.wait();
        println!("{}", format!("{}", "waited".to_string()));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("cleanup".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut start = time::now();
        let start_closure_clone = start.clone(); { let __recv = t.clone(); let __recv_ptr: *mut testing_T = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut testing_T }; let __result = unsafe { &mut *__recv_ptr }.cleanup(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "cleanup after".to_string()), format!("{}", (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        ); __result };
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    run(
        Arc::new(GoCell::new(Some("package variable".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        { let __sync_value = (*shared_1.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.add(1);
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))))));;
        { let __sync_value = (*shared_1.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.done();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64))))))));
        { let __sync_value = (*shared_1.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.wait();
        println!("{}", format!("{}", "done".to_string()));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    let mut before = time::now();
    run(
        Arc::new(GoCell::new(Some("long".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10000 as i64 * time::HOUR) as i64))))))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>)))
    );
    println!("{}", format!("{}", {
        let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = before.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64))));
        __tmp_x < __tmp_y
    }));
    panics(Arc::new(GoCell::new(Some("wait outside".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || { synctest::wait() }) as Arc<dyn Fn() -> () + Send + Sync>))));
    panics(
        Arc::new(GoCell::new(Some("main exits".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        synctest::test({
            let __owner = Arc::new(GoCell::new(Some(testing_T { ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().common.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }, Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<testing_T>>>| {
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    panics(
        Arc::new(GoCell::new(Some("all blocked".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        synctest::test({
            let __owner = Arc::new(GoCell::new(Some(testing_T { ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().common.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }, Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<testing_T>>>| {
        GoChannel::<i64>::new().recv().unwrap_or_default();
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    panics(
        Arc::new(GoCell::new(Some("nested".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        synctest::test({
            let __owner = Arc::new(GoCell::new(Some(testing_T { ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().common.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }, Arc::new(GoCell::new(Some(Arc::new(move |t: Arc<GoCell<Option<testing_T>>>| {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "inner".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        synctest::test(t.clone(), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<testing_T>>>| {
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>))));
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
    }) as Arc<dyn Fn(Arc<GoCell<Option<testing_T>>>) -> () + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
