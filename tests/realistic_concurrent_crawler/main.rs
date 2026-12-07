#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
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

/// Runs an append, __store, for elements whose Go copy is not their Clone,
/// such as a struct of cells. When the append moves the slice to a new
/// backing array, the elements it carried over are replaced with __copy of
/// them, so the old array and the new one share nothing.
trait GoSliceAppendCopying<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T);
}

impl<T: Clone> GoSliceAppendCopying<T> for GoSlice<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T) {
        let __before = self.clone();
        let __len = self.len();
        __store(self);
        if !self.shares_backing_with(&__before) {
            for __i in 0..__len.min(self.len()) {
                let __value = __copy(&self.as_slice()[__i]);
                self.as_mut_slice()[__i] = __value;
            }
        }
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

// An error that wraps others: fmt.Errorf with %w, or errors.Join. many is
// true when it wraps more than one, and then errors.Unwrap does not see it.
#[derive(Debug)]
struct GoWrapError {
    msg: String,
    wrapped: Vec<Arc<dyn StdError + Send + Sync>>,
    many: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}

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
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target)),
        _ => false,
    }
}

#[derive(Debug, Clone)]
pub struct page {
    pub body: Arc<GoCell<Option<String>>>,
    pub links: Arc<GoCell<Option<Vec<String>>>>,
}

impl page {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.body.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.links.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            body: __go_clone_0_0,
            links: __go_clone_1_0,
        }
    }
}


impl Default for page {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            body: __go_default_0_0,
            links: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for page {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.body.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.links));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct result {
    pub url: Arc<GoCell<Option<String>>>,
    pub words: Arc<GoCell<Option<i64>>>,
    pub err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
    pub depth: Arc<GoCell<Option<i64>>>,
}

impl result {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.url.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.words.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.err.clone();
        let __go_clone_3_0 = { let __guard = self.depth.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            url: __go_clone_0_0,
            words: __go_clone_1_0,
            err: __go_clone_2_0,
            depth: __go_clone_3_0,
        }
    }
}


impl Default for result {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            url: __go_default_0_0,
            words: __go_default_1_0,
            err: __go_default_2_0,
            depth: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for result {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.url.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.words.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", match self.err.lock().unwrap().as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() });
        let __go_fmt_3 = format!("{}", (*self.depth.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}
impl PartialEq for result {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.url.lock().unwrap().as_ref().cloned() }; let __right = { other.url.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.words.lock().unwrap().as_ref().cloned() }; let __right = { other.words.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.err.lock().unwrap().as_ref().cloned() }; let __right = { other.err.lock().unwrap().as_ref().cloned() }; match (__left.as_ref(), __right.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r), (None, None) => true, _ => false } }
                && { let __left = { self.depth.lock().unwrap().as_ref().cloned() }; let __right = { other.depth.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone)]
pub struct crawler {
    pub mu: GoMutex,
    pub seen: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<bool>>>>>>>,
    pub fetches: Arc<GoCell<Option<atomic_Int64>>>,
    pub limit: Arc<GoCell<Option<i64>>>,
    pub sem: GoChannel<AnonymousStruct1>,
    pub wg: WaitGroup,
    pub results: GoChannel<result>,
}

impl crawler {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mu.clone();
        let __go_clone_1_0 = self.seen.clone();
        let __go_clone_2_0 = { let __guard = self.fetches.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.limit.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = self.sem.clone();
        let __go_clone_5_0 = self.wg.clone();
        let __go_clone_6_0 = self.results.clone();
        Self {
            mu: __go_clone_0_0,
            seen: __go_clone_1_0,
            fetches: __go_clone_2_0,
            limit: __go_clone_3_0,
            sem: __go_clone_4_0,
            wg: __go_clone_5_0,
            results: __go_clone_6_0,
        }
    }
}


impl Default for crawler {
    fn default() -> Self {
        let __go_default_0_0 = GoMutex::new();
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_4_0 = Default::default();
        let __go_default_5_0 = WaitGroup::new();
        let __go_default_6_0 = Default::default();
        Self {
            mu: __go_default_0_0,
            seen: __go_default_1_0,
            fetches: __go_default_2_0,
            limit: __go_default_3_0,
            sem: __go_default_4_0,
            wg: __go_default_5_0,
            results: __go_default_6_0,
        }
    }
}

impl std::fmt::Display for crawler {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.seen));
        let __go_fmt_1 = format!("{}", (*self.fetches.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.limit.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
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


pub(crate) struct GoGlobalMapSync<T> {
    slot: std::sync::Mutex<std::sync::Arc<GoCell<Option<T>>>>,
}
// A lock of the map, which keeps the map's handle while it is held.
pub(crate) struct GoGlobalMapGuard<T: 'static> {
    guard: GoCellGuard<'static, Option<T>>,
    _handle: std::sync::Arc<GoCell<Option<T>>>,
}
impl<T: 'static> std::ops::Deref for GoGlobalMapGuard<T> {
    type Target = Option<T>;
    fn deref(&self) -> &Option<T> { &self.guard }
}
impl<T: 'static> std::ops::DerefMut for GoGlobalMapGuard<T> {
    fn deref_mut(&mut self) -> &mut Option<T> { &mut self.guard }
}
impl<T: 'static> GoGlobalMapSync<T> {
    pub(crate) fn new() -> Self {
        Self { slot: std::sync::Mutex::new(std::sync::Arc::new(GoCell::new(None))) }
    }
    pub(crate) fn clone(&self) -> std::sync::Arc<GoCell<Option<T>>> {
        self.slot.lock().unwrap().clone()
    }
    // Assigning a map to the variable makes it that map's handle.
    pub(crate) fn set(&self, handle: std::sync::Arc<GoCell<Option<T>>>) {
        *self.slot.lock().unwrap() = handle;
    }
    pub(crate) fn lock(&self) -> std::sync::LockResult<GoGlobalMapGuard<T>> {
        let handle = self.clone();
        // The guard keeps the handle, and is dropped before it.
        let mutex: &'static GoCell<Option<T>> = unsafe { &*std::sync::Arc::as_ptr(&handle) };
        match mutex.lock() {
            Ok(guard) => Ok(GoGlobalMapGuard { guard, _handle: handle }),
            Err(poisoned) => Err(std::sync::PoisonError::new(GoGlobalMapGuard { guard: poisoned.into_inner(), _handle: handle })),
        }
    }
}

pub(crate) static web: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<page>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static errNotFound: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *web.lock().unwrap() = None;
    *errNotFound.lock().unwrap() = None;
    {
        let mut __go_map = BTreeMap::<String, Arc<GoCell<Option<page>>>>::new();
        __go_map.insert("/".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("home".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/about".to_string(), "/blog".to_string(), "/missing".to_string()]))), ..Default::default() }))));
        __go_map.insert("/about".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("about us".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/".to_string(), "/team".to_string()]))), ..Default::default() }))));
        __go_map.insert("/blog".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("blog index".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/blog/1".to_string(), "/blog/2".to_string(), "/about".to_string()]))), ..Default::default() }))));
        __go_map.insert("/blog/1".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("first post".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/blog".to_string(), "/blog/2".to_string()]))), ..Default::default() }))));
        __go_map.insert("/blog/2".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("second post".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/blog/1".to_string(), "/secret".to_string()]))), ..Default::default() }))));
        __go_map.insert("/team".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("the team".to_string()))), links: Arc::new(GoCell::new(None)), ..Default::default() }))));
        __go_map.insert("/secret".to_string(), Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some("secret".to_string()))), links: Arc::new(GoCell::new(Some(vec!["/".to_string()]))), ..Default::default() }))));
        *web.lock().unwrap() = Some(__go_map);
    }
    { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("not found".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *errNotFound.lock().unwrap() = new_val; }
}


impl crawler {
    pub fn fetch(&self, ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, url: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<page>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (*self.fetches.lock().unwrap().as_mut().unwrap()).add(1 as i64);
        {
    let __go_select_channel_0 = { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.done(); __result }.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            return (
                Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some(String::new()))), links: Default::default() }))),
                { let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }
            );
        }
        break;
    }
    }
        let (mut p, mut ok) = { let __map = { let __map_holder = web.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().__go_value_clone()))), true), None => (Arc::new(GoCell::new(Some(Default::default()))), false) } };
        if !ok {
        return (
            Arc::new(GoCell::new(Some(page { body: Arc::new(GoCell::new(Some(String::new()))), links: Default::default() }))),
            { let __arg_value = Arc::new(GoCell::new(Some(go_error_wrap(format!("fetch {}: {}", format!("{}", { let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", match { let __err_handle = { let __err_source = errNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() })), vec![{ let __err_handle = { let __err_source = errNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }])))); __arg_value }
        );
    }
        return ({ let __owned = p.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) }, Arc::new(GoCell::new(None)));
    }

    pub fn visit(&mut self, ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, url: Arc<GoCell<Option<String>>>, depth: Arc<GoCell<Option<i64>>>) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut c) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let c_defer_captured = c.clone(); __defer_stack.push(Box::new(move || {
        { let __sync_value = (*c_defer_captured.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.done();
    }));
            let __mutex_guard_source_22 = (*c.lock().unwrap().as_ref().unwrap()).mu.clone(); let __mutex_guard_22 = __mutex_guard_source_22.guard();
            if {
                let __go_cond_0 = { let __map = { let __map_holder = (*c.lock().unwrap().as_ref().unwrap()).seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) };
                if __go_cond_0 {
                    true
                } else {
                    let __go_cond_1 = {
                        let __tmp_x = (({ let __len = ({ let __len_target = { let __field = (*c.lock().unwrap().as_ref().unwrap()).seen.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
                        let __tmp_y = ((*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).limit.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64);
                        __tmp_x >= __tmp_y
                    };
                    __go_cond_1
                }
            } {
        std::mem::drop(__mutex_guard_22);
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
            { let __map_key = ({ let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(true))); (*(*c.lock().unwrap().as_ref().unwrap()).seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
            std::mem::drop(__mutex_guard_22);
            { let __send_chan = &{ let __channel = (*c.lock().unwrap().as_ref().unwrap()).sem.clone(); __channel }; let __send_value = AnonymousStruct1 {  }; __send_chan.send(__send_value); }
            let (mut p, mut err) = { let __recv = c.clone(); let __recv_ptr = go_receiver_ptr(&__recv); let __result = unsafe { &*__recv_ptr }.fetch(ctx.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = url.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
            { let __channel = (*c.lock().unwrap().as_ref().unwrap()).sem.clone(); __channel }.recv().unwrap_or_default();
            { let __send_chan = &{ let __channel = (*c.lock().unwrap().as_ref().unwrap()).results.clone(); __channel }; let __send_value = result {
                url: Arc::new(GoCell::new(Some({ let __arg_holder = url.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                words: Arc::new(GoCell::new(Some(({ let __len = (*strings::fields(Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).body.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))),
                err: { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) },
                depth: Arc::new(GoCell::new(Some({ let __arg_holder = depth.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                ..Default::default()
            }; __send_chan.send(__send_value); }
            if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
            { let __range_holder = (*p.lock().unwrap().as_ref().unwrap()).links.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for l in __range_values.iter() {
        { let __sync_value = (*c.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.add(1);
        let mut __go_call_arg_1 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*depth.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    let __go_call_arg_1_thread = Arc::new(GoCell::new(Some((*__go_call_arg_1.lock().unwrap().as_ref().unwrap()).clone()))); let c_thread = c.clone(); let ctx_thread = Arc::new(GoCell::new(Some((*ctx.lock().unwrap().as_ref().unwrap()).clone()))); let l_thread = l.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = c_thread.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(ctx_thread.clone(), Arc::new(GoCell::new(Some(l_thread.clone()))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_1_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    } }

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
            let mut c_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        c_defer_captured.wg.done();
    }));
            let __mutex_guard_source_22 = self.mu.clone(); let __mutex_guard_22 = __mutex_guard_source_22.guard();
            if {
                let __go_cond_0 = { let __map = { let __map_holder = self.seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) };
                if __go_cond_0 {
                    true
                } else {
                    let __go_cond_1 = {
                        let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.seen.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
                        let __tmp_y = ((*self.limit.clone().lock().unwrap().as_ref().unwrap()) as i64);
                        __tmp_x >= __tmp_y
                    };
                    __go_cond_1
                }
            } {
        std::mem::drop(__mutex_guard_22);
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
            { let __map_key = ({ let __v = (*url.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(true))); (*self.seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
            std::mem::drop(__mutex_guard_22);
            { let __send_chan = &self.sem; let __send_value = AnonymousStruct1 {  }; __send_chan.send(__send_value); }
            let (mut p, mut err) = self.fetch(ctx.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = url.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
            self.sem.recv().unwrap_or_default();
            { let __send_chan = &self.results; let __send_value = result {
                url: Arc::new(GoCell::new(Some({ let __arg_holder = url.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                words: Arc::new(GoCell::new(Some(({ let __len = (*strings::fields(Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).body.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))),
                err: { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) },
                depth: Arc::new(GoCell::new(Some({ let __arg_holder = depth.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                ..Default::default()
            }; __send_chan.send(__send_value); }
            if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
            { let __range_holder = (*p.lock().unwrap().as_ref().unwrap()).links.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for l in __range_values.iter() {
        self.wg.add(1);
        let mut __go_call_arg_2 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*depth.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    let __go_call_arg_2_thread = Arc::new(GoCell::new(Some((*__go_call_arg_2.lock().unwrap().as_ref().unwrap()).clone()))); let mut c_thread = self.clone(); let ctx_thread = Arc::new(GoCell::new(Some((*ctx.lock().unwrap().as_ref().unwrap()).clone()))); let l_thread = l.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        c_thread.visit(ctx_thread.clone(), Arc::new(GoCell::new(Some(l_thread.clone()))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_2_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    } }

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
}

pub fn crawl(limit: Arc<GoCell<Option<i64>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut ctx, mut cancel) = context::with_cancel(context::background().clone());
        let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
        let cancel_defer_captured = Arc::new(GoCell::new((*cancel.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: GoCancelFunc = cancel_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut c = Arc::new(GoCell::new(Some(crawler {
            seen: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<bool>>>>::from([])))),
            limit: Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            sem: GoChannel::<AnonymousStruct1>::new_buffered(2 as usize),
            results: GoChannel::<result>::new(),
            ..Default::default()
        })));
        { let __sync_value = (*c.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.add(1);
        let c_thread = c.clone(); let ctx_thread = Arc::new(GoCell::new(Some((*ctx.lock().unwrap().as_ref().unwrap()).clone()))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = c_thread.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(ctx_thread.clone(), Arc::new(GoCell::new(Some("/".to_string()))), Arc::new(GoCell::new(Some(0)))); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        let c_thread = c.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __sync_value = (*c_thread.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.wait();;
        { let __channel = (*c_thread.lock().unwrap().as_ref().unwrap()).results.clone(); __channel }.close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        let mut got: Arc<GoCell<Option<Vec<result>>>> = Arc::new(GoCell::new(None));
        for r in { let __channel = (*c.lock().unwrap().as_ref().unwrap()).results.clone(); __channel } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = got.clone(); let __append_value = r.clone(); let mut __appended: Vec<result> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *got.lock().unwrap() = __slice_header; };
    }
        let got_closure_clone = got.clone(); { let __sort_target = got_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let got_closure_clone_closure_clone = got_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __tmp_x = { let __selector_holder = { let __seq = { let __seq_holder = got_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.url.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = { let __seq = { let __seq_holder = got_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.url.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
        let (mut words, mut failed) = (Arc::new(GoCell::new(Some(0i64))), Arc::new(GoCell::new(Some(0i64))));
        { let __range_holder = got.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for r in __range_values.iter() {
        let r = &r.__go_value_clone();
        if (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = { let __field = r.err.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = errNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap()) {
        { let mut guard = failed.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        print!("  {} error: {}\n", format!("{:<9}", (*r.url.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __text = match r.err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        continue
    }
        { let __rhs = (*r.words.lock().unwrap().as_ref().unwrap()); let mut guard = words.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        print!("  {} {} words\n", format!("{:<9}", (*r.url.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*r.words.lock().unwrap().as_ref().unwrap())));
    } }
        print!("limit {}: {} pages, {} failed, {} words, {} fetches\n", format!("{}", { let __v = (*limit.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __v = (*failed.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*words.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*c.lock().unwrap().as_ref().unwrap()).fetches.lock().unwrap().as_mut().unwrap()).load()));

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
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    crawl(Arc::new(GoCell::new(Some(100))));
    let mut once = GoOnce::new();
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x < __tmp_y } {
        { let __once = once.clone(); __once.r#do(|| {
        println!("{}", format!("{}", "init once".to_string()));
    }); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let (mut ctx, mut cancel) = context::with_cancel(context::background().clone());
    let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
    {
        let __f: GoCancelFunc = cancel.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let mut c = Arc::new(GoCell::new(Some(crawler { mu: GoMutex::new(), seen: Default::default(), fetches: Arc::new(GoCell::new(Some(Default::default()))), limit: Arc::new(GoCell::new(Some(0))), sem: Default::default(), wg: WaitGroup::new(), results: Default::default() })));
    let (_, mut err) = { let __recv = c.clone(); let __recv_ptr: *const crawler = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const crawler }; let __result = unsafe { &*__recv_ptr }.fetch(ctx.clone(), Arc::new(GoCell::new(Some("/".to_string())))); __result };
    println!("{} {}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = context::Canceled.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for page {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for result {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for crawler {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
