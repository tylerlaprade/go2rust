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

// A readers-writer lock: any number of readers, or one writer. A clone is
// the same lock, as a *sync.RWMutex is. As in Go, a writer waiting for the
// lock holds off readers that come after it, and the readers that were
// waiting when a writer unlocks are admitted before the next writer.
#[derive(Clone, Debug, Default)]
pub struct GoRWMutex {
    inner: std::sync::Arc<(std::sync::Mutex<GoRWMutexState>, std::sync::Condvar)>,
}

#[derive(Debug, Default)]
pub struct GoRWMutexState {
    writer: bool,
    readers: usize,
    waiting_writers: usize,
    // A reader that has to wait takes a ticket. A writer's unlock admits
    // every ticket issued so far, and the next writer waits until the
    // admitted readers have taken the lock.
    waiting_readers: usize,
    next_ticket: u64,
    admit_below: u64,
    admitted_waiting: usize,
}

impl GoRWMutex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        held.waiting_writers += 1;
        while held.writer || held.readers > 0 || held.admitted_waiting > 0 {
            held = ready.wait(held).unwrap();
        }
        held.waiting_writers -= 1;
        held.writer = true;
    }

    pub fn unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer {
            panic!("sync: Unlock of unlocked RWMutex");
        }
        held.writer = false;
        held.admit_below = held.next_ticket;
        held.admitted_waiting = held.waiting_readers;
        ready.notify_all();
    }

    pub fn r_lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer && held.waiting_writers == 0 {
            held.readers += 1;
            return;
        }
        let ticket = held.next_ticket;
        held.next_ticket += 1;
        held.waiting_readers += 1;
        while held.writer || (held.waiting_writers > 0 && ticket >= held.admit_below) {
            held = ready.wait(held).unwrap();
        }
        held.waiting_readers -= 1;
        if ticket < held.admit_below {
            held.admitted_waiting -= 1;
        }
        held.readers += 1;
    }

    pub fn r_unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if held.readers == 0 {
            panic!("sync: RUnlock of unlocked RWMutex");
        }
        held.readers -= 1;
        if held.readers == 0 {
            ready.notify_all();
        }
    }
}

impl std::fmt::Display for GoRWMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RWMutex")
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

#[derive(Clone)]
pub struct Account {
    pub mu: GoMutex,
    pub i_d: Arc<GoCell<Option<i64>>>,
    pub owner: Arc<GoCell<Option<String>>>,
    pub balance: Arc<GoCell<Option<i64>>>,
    pub history: Arc<GoCell<Option<Vec<String>>>>,
}

impl Account {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mu.clone();
        let __go_clone_1_0 = { let __guard = self.i_d.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.owner.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.balance.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = { let __guard = self.history.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            mu: __go_clone_0_0,
            i_d: __go_clone_1_0,
            owner: __go_clone_2_0,
            balance: __go_clone_3_0,
            history: __go_clone_4_0,
        }
    }
}


impl Default for Account {
    fn default() -> Self {
        let __go_default_0_0 = GoMutex::new();
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_4_0 = Arc::new(GoCell::new(None));
        Self {
            mu: __go_default_0_0,
            i_d: __go_default_1_0,
            owner: __go_default_2_0,
            balance: __go_default_3_0,
            history: __go_default_4_0,
        }
    }
}

impl std::fmt::Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.i_d.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.owner.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.balance.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", format_slice(&self.history));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


#[derive(Clone)]
pub struct Bank {
    pub mu: GoRWMutex,
    pub accounts: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Account>>>>>>>,
    pub next_i_d: Arc<GoCell<Option<i64>>>,
}

impl Bank {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mu.clone();
        let __go_clone_1_0 = self.accounts.clone();
        let __go_clone_2_0 = { let __guard = self.next_i_d.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            mu: __go_clone_0_0,
            accounts: __go_clone_1_0,
            next_i_d: __go_clone_2_0,
        }
    }
}


impl Default for Bank {
    fn default() -> Self {
        let __go_default_0_0 = GoRWMutex::new();
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            mu: __go_default_0_0,
            accounts: __go_default_1_0,
            next_i_d: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Bank {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.accounts));
        let __go_fmt_1 = format!("{}", (*self.next_i_d.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub static ErrInsufficient: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *ErrInsufficient.lock().unwrap() = None;
    { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("insufficient funds".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *ErrInsufficient.lock().unwrap() = new_val; }
}


impl Bank {
    pub fn open(&mut self, owner: Arc<GoCell<Option<String>>>, deposit: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Account>>> {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.mu.lock();
            let mut b_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        b_defer_captured.mu.unlock();
    }));
            { let __target = self.next_i_d.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
            let mut a = Arc::new(GoCell::new(Some(Account { i_d: Arc::new(GoCell::new(Some({ let __selector_holder = self.next_i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), owner: Arc::new(GoCell::new(Some({ let __arg_holder = owner.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), balance: Arc::new(GoCell::new(Some({ let __arg_holder = deposit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })));
            if { let __nil_target = self.accounts.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result } {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Account>>>>::new()))); self.accounts = new_val; };
    }
            { let __map_key = (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).i_d.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __map_value = a.clone(); (*self.accounts.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
            {
        let __return_value = a.clone();
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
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
                Arc::new(GoCell::new(None))
            }
        }
    }

    pub fn transfer(&self, from: Arc<GoCell<Option<i64>>>, to: Arc<GoCell<Option<i64>>>, amt: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        self.mu.r_lock();
        let (mut src, mut dst) = ({ let __tuple_value = { let __map = { let __map_holder = self.accounts.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*from.lock().unwrap().as_ref().unwrap()).clone(); __v })).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone(); __tuple_value }, { let __tuple_value = { let __map = { let __map_holder = self.accounts.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*to.lock().unwrap().as_ref().unwrap()).clone(); __v })).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone(); __tuple_value });
        self.mu.r_unlock();
        if { let __nil_result = (*src.lock().unwrap()).is_none(); __nil_result } || { let __nil_result = (*dst.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("transfer {}->{}: no such account", format!("{}", { let __v = (*from.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*to.lock().unwrap().as_ref().unwrap()).clone(); __v })))))));
    }
        let (mut first, mut second) = (src.clone(), dst.clone());
        if { let __tmp_x = (*{ let __field = (*first.lock().unwrap().as_ref().unwrap()).i_d.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*second.lock().unwrap().as_ref().unwrap()).i_d.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x > __tmp_y } {
        {
            let __tmp_0 = second.clone();
            let __tmp_1 = first.clone();
            first = __tmp_0.clone();
            second = __tmp_1.clone();
        };
    }
        let __mutex_guard_source_268 = (*first.lock().unwrap().as_ref().unwrap()).mu.clone(); let __mutex_guard_268 = __mutex_guard_source_268.guard();
        // mu.Unlock() handled by RAII guard
        let __mutex_guard_source_310 = (*second.lock().unwrap().as_ref().unwrap()).mu.clone(); let __mutex_guard_310 = __mutex_guard_source_310.guard();
        // mu.Unlock() handled by RAII guard
        if { let __tmp_x = (*{ let __field = (*src.lock().unwrap().as_ref().unwrap()).balance.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*amt.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        return Arc::new(GoCell::new(Some(go_error_wrap(format!("transfer {}->{} of {}: {}", format!("{}", { let __v = (*from.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*to.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*amt.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", match { let __err_handle = { let __err_source = ErrInsufficient.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() })), vec![{ let __err_handle = { let __err_source = ErrInsufficient.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }]))));
    }
        { let __target = (*src.lock().unwrap().as_ref().unwrap()).balance.clone(); let __rhs = (*amt.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - __rhs); };
        { let __target = (*dst.lock().unwrap().as_ref().unwrap()).balance.clone(); let __rhs = (*amt.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*src.lock().unwrap().as_ref().unwrap()).history.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("-{}", { let __v = (*amt.lock().unwrap().as_ref().unwrap()).clone(); __v })))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*src.lock().unwrap().as_ref().unwrap()).history.lock().unwrap() = __slice_header; };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*dst.lock().unwrap().as_ref().unwrap()).history.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("+{}", { let __v = (*amt.lock().unwrap().as_ref().unwrap()).clone(); __v })))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*dst.lock().unwrap().as_ref().unwrap()).history.lock().unwrap() = __slice_header; };
        return Arc::new(GoCell::new(None));
    }

    pub fn total(&self) -> i64 {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.mu.r_lock();
            let mut b_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        b_defer_captured.mu.r_unlock();
    }));
            let mut t: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            for (_, a) in { let __range_holder = self.accounts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __mutex = (*a.lock().unwrap().as_ref().unwrap()).mu.clone(); __mutex.lock(); }
        { let __rhs = (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).balance.clone(); __field }.lock().unwrap().as_ref().unwrap()); let mut guard = t.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        (*a.lock().unwrap().as_ref().unwrap()).mu.unlock();
    }
            {
        let __return_value = { let __v = (*t.lock().unwrap().as_ref().unwrap()).clone(); __v };
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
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
                0 as i64
            }
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    __go_init_all();
    let mut bank = Arc::new(GoCell::new(Some(Bank { mu: GoRWMutex::new(), accounts: Default::default(), next_i_d: Arc::new(GoCell::new(Some(0))) })));
    let mut alice = { let __recv = bank.clone(); let __recv_ptr: *mut Bank = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Bank }; let __result = unsafe { &mut *__recv_ptr }.open(Arc::new(GoCell::new(Some("alice".to_string()))), Arc::new(GoCell::new(Some(1000 as i64)))); __result };
    let mut bob = { let __recv = bank.clone(); let __recv_ptr: *mut Bank = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Bank }; let __result = unsafe { &mut *__recv_ptr }.open(Arc::new(GoCell::new(Some("bob".to_string()))), Arc::new(GoCell::new(Some(500 as i64)))); __result };
    let mut carol = { let __recv = bank.clone(); let __recv_ptr: *mut Bank = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Bank }; let __result = unsafe { &mut *__recv_ptr }.open(Arc::new(GoCell::new(Some("carol".to_string()))), Arc::new(GoCell::new(Some(0 as i64)))); __result };
    let mut wg = WaitGroup::new();
    let mut mu = GoMutex::new();
    let mut failures = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x < __tmp_y } {
        wg.add(1);
        let alice_thread = alice.clone(); let bank_thread = bank.clone(); let bob_thread = bob.clone(); let carol_thread = carol.clone(); let failures_thread = failures.clone(); let mu_thread = mu.clone(); let wg_thread = wg.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let mut __closure = move |i: Arc<GoCell<Option<i64>>>| {
            let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
            let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));;
            { let _switch_val = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x % __tmp_y };
    if _switch_val == (0) {
            { let __rhs_holder = { let __recv = bank_thread.clone(); let __recv_ptr: *const Bank = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Bank }; let __result = unsafe { &*__recv_ptr }.transfer(Arc::new(GoCell::new(Some({ let __selector_holder = (*alice_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some({ let __selector_holder = (*bob_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some(10 as i64)))); __result }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
        } else if _switch_val == (1) {
            { let __rhs_holder = { let __recv = bank_thread.clone(); let __recv_ptr: *const Bank = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Bank }; let __result = unsafe { &*__recv_ptr }.transfer(Arc::new(GoCell::new(Some({ let __selector_holder = (*bob_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some({ let __selector_holder = (*carol_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some(5 as i64)))); __result }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
        } else {
            { let __rhs_holder = { let __recv = bank_thread.clone(); let __recv_ptr: *const Bank = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Bank }; let __result = unsafe { &*__recv_ptr }.transfer(Arc::new(GoCell::new(Some({ let __selector_holder = (*carol_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some({ let __selector_holder = (*alice_thread.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some(1000 as i64)))); __result }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
        }
    };
            if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        let __mutex_guard_source_503 = mu_thread.clone(); let __mutex_guard_503 = __mutex_guard_source_503.guard();
        if (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = ErrInsufficient.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap()) {
        { let __map_holder = failures_thread.clone(); let __key = "insufficient".to_string(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    } else {
        { let __map_holder = failures_thread.clone(); let __key = "other".to_string(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    }
        std::mem::drop(__mutex_guard_503);
    };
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

        };
        __closure(__go_arg_0);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    wg.wait();
    let mut err = { let __recv = bank.clone(); let __recv_ptr: *const Bank = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Bank }; let __result = unsafe { &*__recv_ptr }.transfer(Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(99))), Arc::new(GoCell::new(Some(1 as i64)))); __result };
    println!("{} {} {} {}", format!("{}", { let __recv = bank.clone(); let __recv_ptr: *const Bank = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Bank }; let __result = unsafe { &*__recv_ptr }.total(); __result }), format!("{}", { let __map = { let __map_holder = failures.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"insufficient".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = failures.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"other".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    println!("{} {} {}", format!("{}", (*{ let __field = (*alice.lock().unwrap().as_ref().unwrap()).balance.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*bob.lock().unwrap().as_ref().unwrap()).balance.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*carol.lock().unwrap().as_ref().unwrap()).balance.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut ids = Arc::new(GoCell::new(Some(Vec::<i64>::with_capacity(0))));
    for (id, _) in { let __range_holder = (*bank.lock().unwrap().as_ref().unwrap()).accounts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = ids.clone(); let __append_value = id; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *ids.lock().unwrap() = __slice_header; };
    }
    sort::ints(ids.clone());
    { let __range_holder = ids.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for id in __range_values.iter().copied() {
        let mut a = { let __map = { let __map_holder = (*bank.lock().unwrap().as_ref().unwrap()).accounts.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&id)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) };
        println!("{} {} {}", format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).i_d.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).owner.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*a.lock().unwrap().as_ref().unwrap()).history.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })));
    } }
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Account {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Bank {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
