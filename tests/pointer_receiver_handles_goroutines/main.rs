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

// The pointer's cell, and whether it was a nil pointer, a cell that held
// nothing, when the key was made: every nil pointer is one key (#441).
pub struct GoLocalPtrKey<T>(pub Arc<GoCell<Option<T>>>, bool);

impl<T> Clone for GoLocalPtrKey<T> {
    fn clone(&self) -> Self { GoLocalPtrKey(self.0.clone(), self.1) }
}

impl<T> GoLocalPtrKey<T> {
    pub fn new(value: Arc<GoCell<Option<T>>>) -> Self { let __nil = value.lock().unwrap().is_none(); GoLocalPtrKey(value, __nil) }
    // A pointer to a variable whose zero value is a cell that holds
    // nothing (a nil slice, map, interface or func) isn't nil when the
    // variable is: its key keeps the cell's identity.
    pub fn of_cell(value: Arc<GoCell<Option<T>>>) -> Self { GoLocalPtrKey(value, false) }
    pub fn value(&self) -> Arc<GoCell<Option<T>>> { self.0.clone() }
    fn addr(&self) -> usize { if self.1 { 0 } else { Arc::as_ptr(&self.0) as usize } }
}

impl<T> PartialEq for GoLocalPtrKey<T> {
    fn eq(&self, other: &Self) -> bool { self.addr() == other.addr() }
}
impl<T> Eq for GoLocalPtrKey<T> {}
impl<T> PartialOrd for GoLocalPtrKey<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) }
}
impl<T> Ord for GoLocalPtrKey<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.addr().cmp(&other.addr()) }
}
impl<T> std::fmt::Debug for GoLocalPtrKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "0x{:x}", self.addr()) }
}
impl<T> std::fmt::Display for GoLocalPtrKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "0x{:x}", self.addr()) }
}

#[derive(Clone)]
pub struct Srv {
    pub seen: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
    pub wg: WaitGroup,
}

impl Srv {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.seen.clone();
        let __go_clone_1_0 = self.wg.clone();
        Self {
            seen: __go_clone_0_0,
            wg: __go_clone_1_0,
        }
    }
}


impl Default for Srv {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = WaitGroup::new();
        Self {
            seen: __go_default_0_0,
            wg: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Srv {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.seen));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Node {
    pub name: Arc<GoCell<Option<String>>>,
    pub next: Arc<GoCell<Option<Node>>>,
    pub tags: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
}

impl Node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        let __go_clone_2_0 = self.tags.clone();
        Self {
            name: __go_clone_0_0,
            next: __go_clone_1_0,
            tags: __go_clone_2_0,
        }
    }
}


impl Default for Node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            next: __go_default_1_0,
            tags: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_2 = format!("{}", format_map(&self.tags));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone, Default)]
pub struct Builder {
    pub parts: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
    pub next: Arc<GoCell<Option<Builder>>>,
}

impl Builder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.parts.clone();
        let __go_clone_1_0 = self.next.clone();
        Self {
            parts: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for Builder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.parts));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Dept {
    pub name: Arc<GoCell<Option<String>>>,
    pub staff: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Employee>>>>>>>,
    pub lead: Arc<GoCell<Option<Employee>>>,
}

impl Dept {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.staff.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.lead.clone();
        Self {
            name: __go_clone_0_0,
            staff: __go_clone_1_0,
            lead: __go_clone_2_0,
        }
    }
}


impl Default for Dept {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            staff: __go_default_1_0,
            lead: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Dept {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice_wrapped(&self.staff));
        let __go_fmt_2 = format!("{}", { let __guard = self.lead.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone)]
pub struct Employee {
    pub name: Arc<GoCell<Option<String>>>,
    pub dept: Arc<GoCell<Option<Dept>>>,
}

impl Employee {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.dept.clone();
        Self {
            name: __go_clone_0_0,
            dept: __go_clone_1_0,
        }
    }
}


impl Default for Employee {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            dept: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Employee {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.dept.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait Registrar: std::fmt::Display + Any {
    fn __go_clone_box_registrar(&self) -> Box<dyn Registrar + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_registrar(&self, other: &(dyn Registrar + Send + Sync)) -> bool;
    fn register(&self);
}

impl Clone for Box<dyn Registrar + Send + Sync> {
    fn clone(&self) -> Self {
        Registrar::__go_clone_box_registrar(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Team {
    pub dept: Arc<GoCell<Option<Dept>>>,
    pub size: Arc<GoCell<Option<i64>>>,
}

impl Team {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.dept.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.size.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            dept: __go_clone_0_0,
            size: __go_clone_1_0,
        }
    }
}


impl Default for Team {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Dept::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            dept: __go_default_0_0,
            size: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Team {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.dept.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.size.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct List {
    pub head: Arc<GoCell<Option<i64>>>,
    pub m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
    pub ch: GoChannel<i64>,
}

impl List {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.head.clone();
        let __go_clone_1_0 = self.m.clone();
        let __go_clone_2_0 = self.ch.clone();
        Self {
            head: __go_clone_0_0,
            m: __go_clone_1_0,
            ch: __go_clone_2_0,
        }
    }
}

impl std::fmt::Display for List {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.head.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", format_map(&self.m));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) static lastVisited: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<Node>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static registry_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Arc<GoCell<Option<Dept>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *lastVisited.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *registry_1.lock().unwrap() = Some(Vec::nil());
}


impl Srv {
    pub fn r#loop(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut s_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        s_defer_captured.wg.done();
    }));
            { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("x".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); self.seen = new_val; };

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

    pub fn reset(&mut self) {
        { let new_val = Arc::new(GoCell::new(None)); self.seen = new_val; };
    }

    pub fn start(&mut self) {
        if let Some(mut s) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.add(1);
        let s_thread = s.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = s_thread.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.r#loop(); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.wait();
        } else {
        self.wg.add(1);
        let mut s_thread = self.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        s_thread.r#loop();
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        self.wg.wait();
        }
    }

    pub fn stop(&mut self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        if let Some(mut s) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let s_defer_captured = s.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = s_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.reset(); __result };
    }));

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
            let mut s_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        s_defer_captured.reset();
    }));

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

impl Node {
    /// Last walks the list from n and tags the node it ends on.
    pub fn last(&mut self) -> Arc<GoCell<Option<Node>>> {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        while { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result } {
        { let new_val = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); n = new_val; };
    }
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("last".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); (*n.lock().unwrap().as_mut().unwrap()).tags = new_val; };
        return n.clone();
        } else {
        let mut __self = self.clone();
        while { let __nil_target = __self.next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result } {
        { let new_val = __self.next.clone(); let __moved_val = { let __guard = new_val.lock().unwrap(); __guard.as_ref().unwrap().clone() }; __self = __moved_val; };
    }
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("last".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); __self.tags = new_val; };
        Arc::new(GoCell::new(Some(__self.clone())))
        }
    }

    /// Link appends a node after n and returns n, for chaining.
    pub fn link(&mut self, name: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Node>>> {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone(); (*n.lock().unwrap().as_mut().unwrap()).next = new_val; };
        return n.clone();
        } else {
        { let new_val = Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone(); self.next = new_val; };
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    /// Bind returns Visit bound to n; the method value takes n's handle.
    pub fn bind(&self) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>>>> {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        return Arc::new(GoCell::new(Some({ let __recv = n.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| { let __recv_ptr = go_hint_receiver_mut(&__recv); unsafe { &mut *__recv_ptr }.visit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> })));
        } else {
        Arc::new(GoCell::new(Some({ let mut __recv = self.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| { let mut __recv = __recv.clone(); __recv.visit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> })))
        }
    }

    /// Visit sets a field and then runs f, which reads it through the caller's
    /// pointer.
    pub fn visit(&mut self, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("seen".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); (*n.lock().unwrap().as_mut().unwrap()).tags = new_val; };
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        { let new_val = n.clone(); *lastVisited.lock().unwrap() = Some(new_val); };
        } else {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("seen".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); self.tags = new_val; };
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        { let new_val = Arc::new(GoCell::new(Some(self.clone()))); *lastVisited.lock().unwrap() = Some(new_val); };
        }
    }
}

impl Builder {
    pub fn add(&mut self, k: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Builder>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        if { let __nil_target = (*b.lock().unwrap().as_ref().unwrap()).parts.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result } {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))); (*b.lock().unwrap().as_mut().unwrap()).parts = new_val; };
    }
        { let __map_holder = (*b.lock().unwrap().as_ref().unwrap()).parts.clone(); let __key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        return b.clone();
        } else {
        if { let __nil_target = self.parts.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result } {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))); self.parts = new_val; };
    }
        { let __map_holder = self.parts.clone(); let __key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    pub fn chain(&mut self) -> Arc<GoCell<Option<Builder>>> {
        { let new_val = Arc::new(GoCell::new(Some(Builder { parts: Default::default(), next: Default::default() }))).clone(); self.next = new_val; };
        self.next.clone()
    }
}

impl Dept {
    pub fn hire(&mut self, e: Arc<GoCell<Option<Employee>>>) {
        if let Some(mut d) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = d.clone(); (*e.lock().unwrap().as_mut().unwrap()).dept = new_val; };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*d.lock().unwrap().as_ref().unwrap()).staff.clone(); let __append_value = e.clone(); let mut __appended: Vec<Arc<GoCell<Option<Employee>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*d.lock().unwrap().as_ref().unwrap()).staff.lock().unwrap() = __slice_header; };
        } else {
        { let new_val = Arc::new(GoCell::new(Some(self.clone()))); (*e.lock().unwrap().as_mut().unwrap()).dept = new_val; };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.staff.clone(); let __append_value = e.clone(); let mut __appended: Vec<Arc<GoCell<Option<Employee>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.staff.lock().unwrap() = __slice_header; };
        }
    }

    pub fn promote(&mut self) -> Arc<GoCell<Option<Dept>>> {
        if let Some(mut d) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = { let __seq = { let __seq_holder = (*d.lock().unwrap().as_ref().unwrap()).staff.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.clone(); (*d.lock().unwrap().as_mut().unwrap()).lead = new_val; };
        return d.clone();
        } else {
        { let new_val = { let __seq = { let __seq_holder = self.staff.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.clone(); self.lead = new_val; };
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    pub fn register(&self) {
        if let Some(mut d) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = { let __collection_holder = { let __append_target = registry_1.clone(); let __append_value = d.clone(); let mut __appended: Vec<Arc<GoCell<Option<Dept>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *registry_1.lock().unwrap() = new_val; };
        } else {
        { let new_val = { let __collection_holder = { let __append_target = registry_1.clone(); let __append_value = Arc::new(GoCell::new(Some(self.clone()))); let mut __appended: Vec<Arc<GoCell<Option<Dept>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *registry_1.lock().unwrap() = new_val; };
        }
    }
}

impl Registrar for Dept {
    fn register(&self) {
        Dept::register(self)
    }
    fn __go_clone_box_registrar(&self) -> Box<dyn Registrar + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Registrar + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_registrar(&self, other: &(dyn Registrar + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Dept>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct DeptPtr(pub Arc<GoCell<Option<Dept>>>);

impl std::fmt::Display for DeptPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Registrar for DeptPtr {
    fn register(&self) {
        let __recv_ptr = go_hint_receiver(&self.0);
        let __recv = unsafe { &*__recv_ptr };
        Dept::register(__recv)
    }
    fn __go_clone_box_registrar(&self) -> Box<dyn Registrar + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Registrar + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_registrar(&self, other: &(dyn Registrar + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<DeptPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl List {
    pub fn reset(&self, v: Arc<GoCell<Option<i64>>>) {
        if let Some(mut l) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        set_head(l.clone(), v.clone());
        } else {
        set_head(Arc::new(GoCell::new(Some(self.clone()))), v.clone());
        }
    }

    pub fn init(&self) {
        if let Some(mut l) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        fill(l.clone());
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<List>>>| {
        { let __map_key = "b".to_string(); let __map_value = Arc::new(GoCell::new(Some(2))); (*(*x.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<List>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<List>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(l.clone()) };
        } else {
        fill(Arc::new(GoCell::new(Some(self.clone()))));
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |x: Arc<GoCell<Option<List>>>| {
        { let __map_key = "b".to_string(); let __map_value = Arc::new(GoCell::new(Some(2))); (*(*x.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<List>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<List>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(self.clone())))) };
        }
    }
}

impl Team {
    pub fn hire(&mut self, e: Arc<GoCell<Option<Employee>>>) {
        // Forward to embedded type's method
        let embedded = self.dept.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.hire(e)
    }

    pub fn promote(&mut self) -> Arc<GoCell<Option<Dept>>> {
        // Forward to embedded type's method
        let embedded = self.dept.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.promote()
    }

    pub fn register(&self) {
        // Forward to embedded type's method
        let embedded = self.dept.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.register()
    }
}

impl Registrar for Team {
    fn register(&self) {
        Team::register(self)
    }
    fn __go_clone_box_registrar(&self) -> Box<dyn Registrar + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Registrar + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_registrar(&self, other: &(dyn Registrar + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Team>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct TeamPtr(pub Arc<GoCell<Option<Team>>>);

impl std::fmt::Display for TeamPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Registrar for TeamPtr {
    fn register(&self) {
        let __recv_ptr: *const Team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Team };
        let __recv = unsafe { &*__recv_ptr };
        Team::register(__recv)
    }
    fn __go_clone_box_registrar(&self) -> Box<dyn Registrar + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Registrar + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_registrar(&self, other: &(dyn Registrar + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<TeamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    __go_init_all();
    let mut srv = Arc::new(GoCell::new(Some(Srv { seen: Default::default(), wg: WaitGroup::new() })));
    { let __recv = srv.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.start(); __result };
    println!("{} {}", format!("{}", ({ let __len = ({ let __len_target = { let __field = (*srv.lock().unwrap().as_ref().unwrap()).seen.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", { let __map = { let __map_holder = (*srv.lock().unwrap().as_ref().unwrap()).seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"x".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    { let __recv = srv.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.stop(); __result };
    println!("{}", format!("{}", { let __nil_target = (*srv.lock().unwrap().as_ref().unwrap()).seen.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }));
    let mut list = Arc::new(GoCell::new(Some(Node {
        name: Arc::new(GoCell::new(Some("a".to_string()))),
        next: Arc::new(GoCell::new(Some(Node {
            name: Arc::new(GoCell::new(Some("b".to_string()))),
            next: Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("c".to_string()))), ..Default::default() }))).clone(),
            ..Default::default()
        }))).clone(),
        ..Default::default()
    })));
    let mut last = { let __recv = list.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.last(); __result };
    println!("{} {} {} {}", format!("{}", (*{ let __field = (*last.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __map = { let __map_holder = (*{ let __base = (*{ let __base = (*list.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"last".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", {
        let __left = last.clone();
        let __right = (*{ let __base = (*list.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }), format!("{}", (*(*{ let __base = (*list.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
    let mut visit = Arc::new(GoCell::new(Some(Arc::new(move |
        __arg0: Arc<GoCell<Option<Node>>>,
        __arg1: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>
    | {
        {
            let __recv = __arg0.clone();
            let __recv_ptr: *mut Node = {
                let mut __recv_guard = __recv.lock().unwrap();
                __recv_guard.as_mut().unwrap() as *mut Node
            };
            go_set_receiver_handle(&__recv, __recv_ptr as *const () as usize);
            let __result = unsafe { &mut *__recv_ptr }.visit(__arg1);
            __result
        }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync>)));
    let list_closure_clone = list.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = visit.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            list_closure_clone.clone(),
            Arc::new(GoCell::new(Some({ let list_closure_clone_closure_clone = list_closure_clone.clone(); Arc::new(move || {
        println!("{}", format!("{}", { let __map = { let __map_holder = (*list_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
        )
    };
    println!("{}", format!("{}", {
        let __left = { let __global_ptr = (*lastVisited.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
        let __right = list.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    let mut nodes = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("p".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("q".to_string()))), ..Default::default() })))])));
    { let __range_holder = nodes.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for nd in __range_values.iter() {
        let nd_closure_clone = nd.clone(); { let __method_args = (
    Arc::new(GoCell::new(Some({ let nd_closure_clone_closure_clone = nd_closure_clone.clone(); Arc::new(move || {
        println!("{} {}", format!("{}", (*{ let __field = (*nd_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __map = { let __map_holder = (*nd_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),); { let __recv = nd_closure_clone.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(__method_args.0); __result } };
    } }
    for __range_index in 0..(({ let __range_holder = nodes.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        let i_closure_clone = i.clone(); let nodes_closure_clone = nodes.clone(); { let __recv = { let __seq = { let __seq_holder = nodes_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone) as usize].clone() }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(
    Arc::new(GoCell::new(Some({ let i_closure_clone_closure_clone = i_closure_clone.clone(); let nodes_closure_clone_closure_clone = nodes_closure_clone.clone(); Arc::new(move || {
        println!("{}", format!("{}", { let __map = { let __map_holder = (*{ let __seq = { let __seq_holder = nodes_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone_closure_clone) as usize].clone() }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
); __result };
    }
    println!("{}", format!("{}", {
        let __left = { let __global_ptr = (*lastVisited.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
        let __right = { let __seq = { let __seq_holder = nodes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    let mut head: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = { let __recv = head.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.link(Arc::new(GoCell::new(Some("x".to_string())))); __result }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.link(Arc::new(GoCell::new(Some("y".to_string())))); __result };
    println!("{}", format!("{}", (*(*{ let __base = (*head.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
    let mut bld: Arc<GoCell<Option<Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = { let __recv = { let __recv = bld.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some("x".to_string())))); __result }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some("y".to_string())))); __result }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some("x".to_string())))); __result };
    let mut keys = Arc::new(GoCell::new(Some(Vec::<String>::new())));
    for (k, _) in { let __range_holder = (*bld.lock().unwrap().as_ref().unwrap()).parts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = keys.clone(); let __append_value = k.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *keys.lock().unwrap() = __slice_header; };
    }
    sort::strings(keys.clone());
    println!("{} {}", format!("{}", format_slice(&keys)), format!("{}", { let __map = { let __map_holder = (*bld.lock().unwrap().as_ref().unwrap()).parts.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"x".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    { let __recv = { let __recv = bld.clone(); let __recv_ptr: *mut Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Builder }; let __result = unsafe { &mut *__recv_ptr }.chain(); __result }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some("deep".to_string())))); __result };
    println!("{}", format!("{}", {
        let __go_cond_0 = { let __nil_target = (*bld.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result };
        if __go_cond_0 {
            let __go_cond_1 = {
                let __tmp_x = { let __map = { let __map_holder = (*{ let __base = (*bld.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).parts.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"deep".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) };
                let __tmp_y = 1;
                __tmp_x == __tmp_y
            };
            __go_cond_1
        } else {
            false
        }
    }));
    let mut eng = Arc::new(GoCell::new(Some(Dept { name: Arc::new(GoCell::new(Some("eng".to_string()))), ..Default::default() })));
    for e in &vec![Arc::new(GoCell::new(Some(Employee { name: Arc::new(GoCell::new(Some("ann".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(Employee { name: Arc::new(GoCell::new(Some("bob".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(Employee { name: Arc::new(GoCell::new(Some("cat".to_string()))), ..Default::default() })))] {
        { let __recv = eng.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.hire(e.clone()); __result };
    }
    let mut byDept = Arc::new(GoCell::new(Some(BTreeMap::<GoLocalPtrKey<Dept>, Arc<GoCell<Option<Vec<String>>>>>::from([]))));
    { let __range_holder = (*eng.lock().unwrap().as_ref().unwrap()).staff.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for e in __range_values.iter() {
        { let __map_key = { let __key_cell = (*e.lock().unwrap().as_ref().unwrap()).dept.clone(); GoLocalPtrKey::new(__key_cell) }; let __map_value = { let __slice = { let __map_holder = byDept.clone(); let __lookup_key = &{ let __key_cell = (*e.lock().unwrap().as_ref().unwrap()).dept.clone(); GoLocalPtrKey::new(__key_cell) }; let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_value = { let __selector_holder = (*e.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; (*byDept.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } }
    println!("{} {}", format!("{}", format_slice(&{ let __map = { let __map_holder = byDept.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoLocalPtrKey::new(eng.clone()))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) })), format!("{}", ({ let __len = (*byDept.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    println!("{} {}", format!("{}", (*(*{ let __base = (*{ let __recv = eng.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.promote(); __result }.lock().unwrap().as_ref().unwrap()).lead.clone(); __base }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __nil_target = (*eng.lock().unwrap().as_ref().unwrap()).lead.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result }));
    let mut r: Arc<GoCell<Option<Box<dyn Registrar + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(DeptPtr(eng.clone())) as Box<dyn Registrar + Send + Sync>)));
    { let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.register(); __result };
    let mut register = Arc::new(GoCell::new(Some({ let __recv = eng.clone(); Arc::new(move || { let __recv_ptr = go_hint_receiver_mut(&__recv); unsafe { &mut *__recv_ptr }.register() }) as Arc<dyn Fn() -> () + Send + Sync> })));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = register.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {} {}", format!("{}", ({ let __len = (*registry_1.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", {
        let __left = { let __seq = { let __seq_holder = registry_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
        let __right = eng.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }), format!("{}", {
        let __left = { let __seq = { let __seq_holder = registry_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
        let __right = eng.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    let mut registered = Arc::new(GoCell::new(Some(BTreeMap::<GoLocalPtrKey<Dept>, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __range_holder = registry_1.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for d in __range_values.iter() {
        { let __map_holder = registered.clone(); let __key = GoLocalPtrKey::new(d.clone()); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    } }
    println!("{} {}", format!("{}", ({ let __len = (*registered.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = registered.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoLocalPtrKey::new(eng.clone()))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    let mut team = {
        let __owner = Arc::new(GoCell::new(Some(Team { dept: Arc::new(GoCell::new(Some(Dept { name: Arc::new(GoCell::new(Some("ops".to_string()))), ..Default::default() }))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().dept.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __recv = team.clone(); let __recv_ptr: *mut Team = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Team }; let __result = unsafe { &mut *__recv_ptr }.hire(Arc::new(GoCell::new(Some(Employee { name: Arc::new(GoCell::new(Some("dan".to_string()))), ..Default::default() })))); __result };
    println!("{} {}", format!("{}", (*(*{ let __base = (*{ let __recv = team.clone(); let __recv_ptr: *mut Team = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Team }; let __result = unsafe { &mut *__recv_ptr }.promote(); __result }.lock().unwrap().as_ref().unwrap()).lead.clone(); __base }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", {
        let __left = (*{ let __base = (*(*team.lock().unwrap().as_ref().unwrap()).dept.lock().unwrap().as_ref().unwrap()).lead.clone(); __base }.lock().unwrap().as_ref().unwrap()).dept.clone();
        let __right = { let __field_address = (*team.lock().unwrap().as_ref().unwrap()).dept.clone(); __field_address };
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    let mut values = Arc::new(GoCell::new(Some(vec![Node { name: Arc::new(GoCell::new(Some("v".to_string()))), ..Default::default() }])));
    let values_closure_clone = values.clone(); { let __elem_slice = values_closure_clone.clone(); let __elem_index = (0) as usize; let mut __elem_view = (*__elem_slice.lock().unwrap()).clone().unwrap_or_default(); let __result = __elem_view[__elem_index].visit(Arc::new(GoCell::new(Some({ let values_closure_clone_closure_clone = values_closure_clone.clone(); Arc::new(move || {
        println!("{}", format!("{}", { let __map = { let __map_holder = { let __seq = { let __seq_holder = values_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))); __result };
    let mut fixed: Arc<GoCell<Option<[Node; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Default::default()))));
    let fixed_closure_clone = fixed.clone(); { let __elem_array = fixed_closure_clone.clone(); let __elem_index = (0) as usize; let __elem_ptr = { let mut __elem_guard = __elem_array.lock().unwrap(); std::ptr::addr_of_mut!(__elem_guard.as_mut().unwrap()[__elem_index]) }; let __result = unsafe { &mut *__elem_ptr }.visit(Arc::new(GoCell::new(Some({ let fixed_closure_clone_closure_clone = fixed_closure_clone.clone(); Arc::new(move || {
        println!("{}", format!("{}", { let __map = { let __map_holder = { let __seq = { let __seq_holder = fixed_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> })))); __result };
    let mut byKey = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Node>>>>::from([("GoPtr".to_string(), Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("k".to_string()))), ..Default::default() }))).clone())]))));
    let byKey_closure_clone = byKey.clone(); { let __recv = { let __map = { let __map_holder = byKey_closure_clone.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"GoPtr".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(
    Arc::new(GoCell::new(Some({ let byKey_closure_clone_closure_clone = byKey_closure_clone.clone(); Arc::new(move || {
        println!("{}", format!("{}", { let __map = { let __map_holder = (*{ let __map = { let __map_holder = byKey_closure_clone_closure_clone.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"GoPtr".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
); __result };
    println!("{}", format!("{}", {
        let __left = { let __global_ptr = (*lastVisited.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
        let __right = { let __map = { let __map_holder = byKey.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"GoPtr".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) };
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = visit.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            list.clone(),
            Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        )
    };
    { let new_val = Node { name: Arc::new(GoCell::new(Some("z".to_string()))), ..Default::default() }; *{ let __global_ptr = (*lastVisited.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", (*{ let __field = (*list.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    let mut fresh = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("r".to_string()))), ..Default::default() }))), Arc::new(GoCell::new(Some(Node { name: Arc::new(GoCell::new(Some("s".to_string()))), ..Default::default() })))])));
    for __range_index in 0..(({ let __range_holder = fresh.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        let fresh_closure_clone = fresh.clone(); let i_closure_clone = i.clone(); { let __recv = { let __seq = { let __seq_holder = fresh_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone) as usize].clone() }; let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.visit(
    Arc::new(GoCell::new(Some({ let fresh_closure_clone_closure_clone = fresh_closure_clone.clone(); let i_closure_clone_closure_clone = i_closure_clone.clone(); Arc::new(move || {
        println!("{} {}", format!("{}", (*(*{ let __seq = { let __seq_holder = fresh_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone_closure_clone) as usize].clone() }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __map = { let __map_holder = (*{ let __seq = { let __seq_holder = fresh_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone_closure_clone) as usize].clone() }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
); __result };
    }
    { let new_val = Node { name: Arc::new(GoCell::new(Some("swapped".to_string()))), ..Default::default() }; *{ let __global_ptr = (*lastVisited.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", (*(*{ let __seq = { let __seq_holder = fresh.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*{ let __seq = { let __seq_holder = fresh.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
    let mut leadDept = (*{ let __base = (*(*team.lock().unwrap().as_ref().unwrap()).dept.lock().unwrap().as_ref().unwrap()).lead.clone(); __base }.lock().unwrap().as_ref().unwrap()).dept.clone();
    { let new_val = Dept { name: Arc::new(GoCell::new(Some("ops2".to_string()))), ..Default::default() }; *leadDept.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", (*(*(*team.lock().unwrap().as_ref().unwrap()).dept.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
    let mut bound = { let __recv = { let __seq = { let __seq_holder = fresh.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.bind(); __result };
    let mut bound = Arc::new(GoCell::new(GoFuncValue::go_func_value(&bound)));
    let fresh_closure_clone = fresh.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = bound.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "bound".to_string()), format!("{}", { let __map = { let __map_holder = (*{ let __seq = { let __seq_holder = fresh_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        )
    };
    let mut plain = Arc::new(GoCell::new(Some({ let __recv = { let __seq = { let __seq_holder = fresh.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }; Arc::new(move |__arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>| { let __recv_ptr = go_hint_receiver_mut(&__recv); unsafe { &mut *__recv_ptr }.visit(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> })));
    let fresh_closure_clone = fresh.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> () + Send + Sync> = plain.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "plain".to_string()), format!("{}", { let __map = { let __map_holder = (*{ let __seq = { let __seq_holder = fresh_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap().as_ref().unwrap()).tags.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"seen".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        )
    };
    let mut holder = Arc::new(GoCell::new(Some(List { head: Default::default(), m: Default::default(), ch: Default::default() })));
    { let __recv = holder.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.reset(Arc::new(GoCell::new(Some(5)))); __result };
    println!("{} {}", format!("{}", { let __nil_target = (*holder.lock().unwrap().as_ref().unwrap()).head.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result }), format!("{}", { let __v = (*(*holder.lock().unwrap().as_ref().unwrap()).head.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let __recv = holder.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.init(); __result };
    { let __send_chan = &{ let __channel = (*holder.lock().unwrap().as_ref().unwrap()).ch.clone(); __channel }; let __send_value = 3; __send_chan.send(__send_value); }
    println!("{} {}", format!("{}", ({ let __len = ({ let __len_target = { let __field = (*holder.lock().unwrap().as_ref().unwrap()).m.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", { let __channel = (*holder.lock().unwrap().as_ref().unwrap()).ch.clone(); __channel }.recv().unwrap_or_default()));
}

pub fn set_head(l: Arc<GoCell<Option<List>>>, p: Arc<GoCell<Option<i64>>>) {
    { let new_val = p.clone(); (*l.lock().unwrap().as_mut().unwrap()).head = new_val; };
}

pub fn fill(l: Arc<GoCell<Option<List>>>) {
    { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))])))); (*l.lock().unwrap().as_mut().unwrap()).m = new_val; };
    (*l.lock().unwrap().as_mut().unwrap()).ch = GoChannel::<i64>::new_buffered(1 as usize);
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Srv {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Builder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Dept {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Employee {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Team {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for List {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
