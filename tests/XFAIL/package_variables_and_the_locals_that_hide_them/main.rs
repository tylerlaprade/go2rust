#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use package_variables_and_the_locals_that_hide_them_store::*;

use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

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
fn format_nested_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
fn format_nested_slice_values<T, Inner>(slice: &[Inner]) -> String
where
    Inner: AsRef<[T]>,
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|inner| format_slice_values(inner.as_ref())).collect();
    format!("[{}]", formatted.join(" "))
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
    } else if let Some(v) = value.downcast_ref::<length>() {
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
    if let Some(v) = value.downcast_ref::<length>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

#[derive(Debug, Clone)]
pub struct tree {
    pub left: Arc<GoCell<Option<tree>>>,
    pub right: Arc<GoCell<Option<tree>>>,
    pub keys: Arc<GoCell<Option<[i64; 4]>>>,
    pub next: Arc<GoCell<Option<Vec<tree>>>>,
}

impl tree {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.left.clone();
        let __go_clone_0_1 = self.right.clone();
        let __go_clone_1_0 = { let __guard = self.keys.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.next.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            left: __go_clone_0_0,
            right: __go_clone_0_1,
            keys: __go_clone_1_0,
            next: __go_clone_2_0,
        }
    }
}


impl Default for tree {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_0_1 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 4, _>(|_| 0))));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            left: __go_default_0_0,
            right: __go_default_0_1,
            keys: __go_default_1_0,
            next: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for tree {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.left.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", { let __guard = self.right.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_2 = format!("{}", format_slice(&self.keys));
        let __go_fmt_3 = format!("{}", format_slice(&self.next));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


#[derive(Debug)]
pub struct length(pub Arc<GoCell<Option<i64>>>);

impl Clone for length {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        length(Arc::new(GoCell::new(__value)))
    }
}

impl Default for length {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for length {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for length {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for length {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for length {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for length {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<length> for i64 {
    fn eq(&self, other: &length) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<length> for i64 {
    fn partial_cmp(&self, other: &length) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for length {
    type Output = length;
    fn add(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for length {
    type Output = length;
    fn add(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<length> for i64 {
    type Output = length;
    fn add(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for length {
    type Output = length;
    fn sub(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for length {
    type Output = length;
    fn sub(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<length> for i64 {
    type Output = length;
    fn sub(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for length {
    type Output = length;
    fn mul(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for length {
    type Output = length;
    fn mul(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<length> for i64 {
    type Output = length;
    fn mul(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for length {
    type Output = length;
    fn div(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for length {
    type Output = length;
    fn div(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<length> for i64 {
    type Output = length;
    fn div(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for length {
    type Output = length;
    fn neg(self) -> length {
        length(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for length {
    type Output = length;
    fn rem(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for length {
    type Output = length;
    fn rem(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<length> for i64 {
    type Output = length;
    fn rem(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for length {
    type Output = length;
    fn bitand(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for length {
    type Output = length;
    fn bitand(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<length> for i64 {
    type Output = length;
    fn bitand(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for length {
    type Output = length;
    fn bitor(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for length {
    type Output = length;
    fn bitor(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<length> for i64 {
    type Output = length;
    fn bitor(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for length {
    type Output = length;
    fn bitxor(self, other: Self) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for length {
    type Output = length;
    fn bitxor(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<length> for i64 {
    type Output = length;
    fn bitxor(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for length {
    type Output = length;
    fn not(self) -> length {
        length(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for length {
    type Output = length;
    fn shl(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for length {
    type Output = length;
    fn shl(self, other: i32) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for length {
    type Output = length;
    fn shl(self, other: i8) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for length {
    type Output = length;
    fn shl(self, other: i16) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for length {
    type Output = length;
    fn shl(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for length {
    type Output = length;
    fn shl(self, other: u32) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for length {
    type Output = length;
    fn shl(self, other: u8) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for length {
    type Output = length;
    fn shl(self, other: u16) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for length {
    type Output = length;
    fn shl(self, other: u64) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for length {
    type Output = length;
    fn shl(self, other: usize) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for length {
    type Output = length;
    fn shr(self, other: length) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for length {
    type Output = length;
    fn shr(self, other: i32) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for length {
    type Output = length;
    fn shr(self, other: i8) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for length {
    type Output = length;
    fn shr(self, other: i16) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for length {
    type Output = length;
    fn shr(self, other: i64) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for length {
    type Output = length;
    fn shr(self, other: u32) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for length {
    type Output = length;
    fn shr(self, other: u8) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for length {
    type Output = length;
    fn shr(self, other: u16) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for length {
    type Output = length;
    fn shr(self, other: u64) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for length {
    type Output = length;
    fn shr(self, other: usize) -> length {
        length(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for length {}

impl Ord for length {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct Global {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl Global {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for Global {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Global {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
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

pub(crate) static names: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static other_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static table_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[i64; 4]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static root: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<tree>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static value_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<tree>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static text_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static size: std::sync::LazyLock<std::sync::Arc<GoCell<Option<length>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static mu: std::sync::LazyLock<std::sync::Arc<GoCell<Option<GoMutex>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ages: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v2: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static r_: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static place_: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static next_: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static defers: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static r#match: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static global: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Global>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static p_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static i_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static x: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static err_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ok_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static f_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static any0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *names.lock().unwrap() = Some(Vec::nil());
    *other_1.lock().unwrap() = Some(Vec::nil());
    *table_1.lock().unwrap() = Some(std::array::from_fn::<_, 4, _>(|_| 0));
    *root.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *value_1.lock().unwrap() = Some(Default::default());
    *text_1.lock().unwrap() = Some(String::new());
    *size.lock().unwrap() = Some(length(Arc::new(GoCell::new(Some(0)))));
    *mu.lock().unwrap() = Some(Default::default());
    *ages.lock().unwrap() = None;
    *v1.lock().unwrap() = Some(0);
    *v2.lock().unwrap() = Some(String::new());
    *r_.lock().unwrap() = Some(0);
    *place_.lock().unwrap() = Some(0);
    *next_.lock().unwrap() = Some(0);
    *defers.lock().unwrap() = Some(0);
    *r#match.lock().unwrap() = Some(0);
    *global.lock().unwrap() = Some(Default::default());
    *p_1.lock().unwrap() = Some(0);
    *i_1.lock().unwrap() = Some(0);
    *x.lock().unwrap() = Some(0);
    *err_1.lock().unwrap() = None;
    *ok_1.lock().unwrap() = Some(false);
    *any0.lock().unwrap() = None;
    {
        let mut __go_slice = Vec::<String>::with_capacity(3);
        __go_slice.push("zero".to_string());
        __go_slice.push("one".to_string());
        __go_slice.push("two".to_string());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *names.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<String>::with_capacity(3);
        __go_slice.push("nil".to_string());
        __go_slice.push("uno".to_string());
        __go_slice.push("dos".to_string());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *other_1.lock().unwrap() = Some(__go_slice);
    }
    *root.lock().unwrap() = Some(Arc::new(GoCell::new(Some(tree { keys: Arc::new(GoCell::new(Some([1i64, 2i64, 3i64, 4i64]))), ..Default::default() }))));
    *value_1.lock().unwrap() = Some(tree { next: Arc::new(GoCell::new(Some((0..(2) as usize).map(|_| Default::default()).collect::<Vec<tree>>()))), ..Default::default() });
    *text_1.lock().unwrap() = Some("text".to_string());
    *size.lock().unwrap() = Some(length(Arc::new(GoCell::new(Some(3 as i64)))));
    {
        let mut __go_map = BTreeMap::<String, Arc<GoCell<Option<i64>>>>::new();
        __go_map.insert("ann".to_string(), Arc::new(GoCell::new(Some(30))));
        *ages.lock().unwrap() = Some(__go_map);
    }
    let (__go_pkg_init_0, __go_pkg_init_1) = pair();
    *v1.lock().unwrap() = Some(__go_pkg_init_0);
    *v2.lock().unwrap() = Some((*__go_pkg_init_1.lock().unwrap().as_ref().unwrap()).clone());
    *r_.lock().unwrap() = Some(5);
    *place_.lock().unwrap() = Some(6);
    *next_.lock().unwrap() = Some(7);
    *defers.lock().unwrap() = Some(8);
    *r#match.lock().unwrap() = Some(9);
    *global.lock().unwrap() = Some(Global { n: Arc::new(GoCell::new(Some(10))), ..Default::default() });
    *p_1.lock().unwrap() = Some(1);
    *i_1.lock().unwrap() = Some(2);
    *x.lock().unwrap() = Some(3);
    *ok_1.lock().unwrap() = Some(true);
    *f_1.lock().unwrap() = Some(Arc::new(move || -> i64 {
        (*x.lock().unwrap().as_ref().unwrap())
    }) as Arc<dyn Fn() -> i64 + Send + Sync>);
    let _ = note(Arc::new(GoCell::new(Some("blank".to_string()))));
    *any0.lock().unwrap() = Some({ go_register_any_runtime_type::<length>("main.length", |__value| { let __typed = __value.downcast_ref::<length>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<length>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<length>().expect("registered interface equality type mismatch"); __right.downcast_ref::<length>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(({ let __v = (*size.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync> });
}


impl length {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}m", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())))))
    }

    pub fn grow(&mut self, n: Arc<GoCell<Option<i64>>>) {
        { let __rhs = (*(length(Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as i64))))).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + __rhs); };
    }
}

impl tree {
    pub fn count(&self) -> i64 {
        if false {
        return 0;
    }
        return {
            let __tmp_x = { let __tmp_x = 1; let __tmp_y = __go_nil_recv_tree_count({ let __field = self.left.clone(); __field }); __tmp_x + __tmp_y };
            let __tmp_y = __go_nil_recv_tree_count({ let __field = self.right.clone(); __field });
            __tmp_x + __tmp_y
        };
    }
}

pub fn pair() -> (i64, Arc<GoCell<Option<String>>>) {
    (11, Arc::new(GoCell::new(Some("pair".to_string()))))
}

pub fn note(s: Arc<GoCell<Option<String>>>) -> i64 {
    println!("{} {}", format!("{}", "note".to_string()), format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    0
}

pub fn swap_names() -> i64 {
    {
        let __tmp_0 = Arc::new(GoCell::new({ let __source = other_1.clone(); let __value = __source.lock().unwrap().clone(); __value }));
        let __tmp_1 = Arc::new(GoCell::new({ let __source = names.clone(); let __value = __source.lock().unwrap().clone(); __value }));
        *names.lock().unwrap() = __tmp_0.lock().unwrap().take();
        *other_1.lock().unwrap() = __tmp_1.lock().unwrap().take();
    };
    1
}

pub fn hides(names_local: Arc<GoCell<Option<Vec<String>>>>, size_local: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, i64) {
    let mut names_local = Arc::new(GoCell::new((*names_local.lock().unwrap()).clone()));
    let mut err_local: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
    let mut x_local: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    { let __range_holder = names_local.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, v1_local) in __range_values.iter().enumerate() {
        let i_local = __range_index as i64;
        { let __rhs = { let __tmp_x = i_local; let __tmp_y = { let __v = (*size_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }; let mut guard = x_local.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let __rhs = (v1_local).to_string(); (*err_local.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    } }
    {
        let mut ok_local = Arc::new(GoCell::new(Some({ let __tmp_x = (({ let __len = (*err_local.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 3; __tmp_x > __tmp_y })));;
        if { let __v = (*ok_local.lock().unwrap().as_ref().unwrap()).clone(); __v } {
            { let __rhs = ("!".to_string()); (*err_local.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
        }
    }
    {
    let _ts_subject = Arc::new(GoCell::new(Some(Box::new((*size_local.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let p_local = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let __rhs = (*p_local.lock().unwrap().as_ref().unwrap()); let mut guard = x_local.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let p_local = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let __rhs = ({ let __v = (*p_local.lock().unwrap().as_ref().unwrap()).clone(); __v }).to_string(); (*err_local.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
    }
    }
    let mut f_local = Arc::new(GoCell::new(Some(Arc::new(move |text_local: Arc<GoCell<Option<String>>>, i_local: Arc<GoCell<Option<i64>>>| -> (Arc<GoCell<Option<String>>>) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
    let mut table_local: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut table_defer_captured = table.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut table_defer_captured = table_defer_captured.clone();
        { let __rhs = (".".to_string()); (*table_defer_captured.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
        { let new_val = strings::repeat(Arc::new(GoCell::new(Some({ let __arg_holder = text_local.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = i_local.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *table_local.lock().unwrap() = __moved_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return table_local.clone();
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
                table_local.clone()
            }
        }
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>) + Send + Sync>)));
    return (
        { let __arg_value = Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*err_local.lock().unwrap().as_ref().unwrap()).clone(); __v }, (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>) + Send + Sync> = f_local.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some("ab".to_string()))),
                Arc::new(GoCell::new(Some(2)))
            )
        }.lock().unwrap().as_ref().unwrap()))))); __arg_value },
        { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }
    );
}

pub fn hides_twice() -> i64 {
    let mut x_local = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    {
        let mut x_local = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x * __tmp_y })));
        { let mut guard = x_local.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        {
        let mut x_local = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));;
        if { let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
            return { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v };;
        }
    }
    }
    return { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn hides_around_goto(n: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut total: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut x_local = { let __owned = n.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    'again: loop {
        { let __rhs = (*x_local.lock().unwrap().as_ref().unwrap()); let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        if { let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        let mut x_local = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })));
        println!("{} {}", format!("{}", "inner".to_string()), format!("{}", { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
        {
            let mut p_local = { let __owned = total.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut x_local = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*p_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y })));
            if { let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 20; __tmp_x < __tmp_y } {
        { let __rhs = 5; let mut guard = p_local.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        unimplemented!("goto inner out of a block the translation doesn't lower")
    }
            { let new_val = x_local.lock().unwrap().as_ref().unwrap().clone(); *total.lock().unwrap() = Some(new_val); };
        }
        { let mut guard = x_local.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
        if { let __tmp_x = { let __v = (*x_local.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        continue 'again;
    }
        return { let __tmp_x = { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*p_1.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
    };
    unreachable!()
}

pub fn generic__length(size_local: Arc<GoCell<Option<length>>>, names_local: Arc<GoCell<Option<Vec<length>>>>) -> Arc<GoCell<Option<String>>> {
    let mut names_local = Arc::new(GoCell::new((*names_local.lock().unwrap()).clone()));
    let mut text_local = length::string(&{ let __recv_value = (*size_local.lock().unwrap().as_ref().unwrap()).clone(); __recv_value });
    { let __range_holder = names_local.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x_local in __range_values.iter().cloned() {
        { let __rhs = ({ let __s = length::string(&(x_local)); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }); (*text_local.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    } }
    return { let __owned = text_local.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn caught(what: Arc<GoCell<Option<String>>>, f_local: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let what_defer_captured = what.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut err_local = go_recover();;
        if !{ let __nil_result = (*err_local.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {}", format!("{}", { let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err_local.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f_local.lock().unwrap().as_ref().unwrap().clone();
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
    ::package_variables_and_the_locals_that_hide_them_store::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    println!("{} {} {}", format!("{}", { let __seq = { let __seq_holder = names.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(swap_names()) as usize].clone() }), format!("{}", format_slice(&names.clone())), format!("{}", format_slice(&other_1.clone())));
    {
        let __go_lhs_index_0 = (0) as usize;
        let __go_lhs_index_1 = (swap_names()) as usize;
        let __tmp_0 = "swapped".to_string();
        let __tmp_1 = "in the old one".to_string();
        (*names.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*names.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    println!("{} {}", format!("{}", format_slice(&names.clone())), format!("{}", format_slice(&other_1.clone())));
    { let __idx = (2) as usize; let __rhs = 5; let mut __seq_guard = table_1.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    { let __idx = (swap_names()) as usize; let mut __seq_guard = table_1.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    let mut p1: Option<GoArrayElemPtr<i64, 4>> = Some(GoArrayElemPtr::new(table_1.clone(), (2) as usize));
    { let __rhs = 2; let mut guard = p1.as_ref().unwrap().borrow_mut(); *guard = Some(guard.as_ref().unwrap() * __rhs); };
    println!("{} {} {}", format!("{}", format_slice(&table_1.clone())), format!("{}", ({ let __len = (*table_1.lock().unwrap().as_ref().unwrap()).len(); __len })), format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = names.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))));
    { let new_val = Arc::new(GoCell::new(Some(tree { keys: Arc::new(GoCell::new(Some([9i64, 0, 0, 0]))), ..Default::default() }))).clone(); (*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_mut().unwrap()).left = new_val; };
    { let new_val = (*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).left.clone(); (*(*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).left.lock().unwrap().as_mut().unwrap()).right = new_val; };
    { let new_val = Arc::new(GoCell::new(None)); (*(*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).left.lock().unwrap().as_mut().unwrap()).right = new_val; };
    { let __idx = (1) as usize; let __rhs = 3; let __seq_holder = (*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).keys.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] << __rhs; };
    println!("{} {} {} {}", format!("{}", __go_nil_recv_tree_count({ let __arg_holder = root.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })), format!("{}", format_slice_values(&(*{ let __field = (*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).keys.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", { let __seq = { let __seq_holder = (*{ let __base = (*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).left.clone(); __base }.lock().unwrap().as_ref().unwrap()).keys.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", { let __v = (*GoArrayElemPtr::new((*(*root.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).keys.clone(), (3) as usize).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let __idx = (2) as usize; let __rhs = 40; (*{ let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.keys.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = { let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.next.clone(); let __append_value = tree { keys: Arc::new(GoCell::new(Some([0, 6i64, 0, 0]))), ..Default::default() }; let mut __appended: Vec<tree> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *{ let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.next.lock().unwrap() = __slice_header; };
    let mut inner: Option<GoSliceElemPtr<tree>> = Some(GoSliceElemPtr::new({ let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.next.clone(), (0) as usize));
    { let __idx = (1) as usize; let __seq_holder = (*inner.as_ref().unwrap().borrow().as_ref().unwrap()).keys.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    println!("{} {}", format!("{}", format_slice_values(&(*{ let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.keys.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", format_slice_values(&(*{ let __seq = { let __seq_holder = { let __seq = { let __seq_holder = (*value_1.lock().unwrap().as_ref().unwrap()).next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.next.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.keys.lock().unwrap().as_ref().unwrap()).clone())));
    caught(
        Arc::new(GoCell::new(Some("nil field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = (0) as usize; let __rhs = note(Arc::new(GoCell::new(Some("value first".to_string())))); (*(*{ let __base = (*value_1.lock().unwrap().as_ref().unwrap()).left.clone(); __base }.lock().unwrap().as_ref().unwrap()).keys.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    caught(
        Arc::new(GoCell::new(Some("out of range".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __seq = { let __seq_holder = table_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __len = (*names.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = ((*x.lock().unwrap().as_ref().unwrap()) as i64); __tmp_x + __tmp_y }) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    { let __recv = size.clone(); let __recv_ptr: *mut length = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut length }; let __result = unsafe { &mut *__recv_ptr }.grow(Arc::new(GoCell::new(Some(4)))); __result };
    let mut grow = Arc::new(GoCell::new(Some({ let __recv = size.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { (*__recv.lock().unwrap().as_mut().unwrap()).grow(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> })));
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = grow.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(1)))
        )
    };
    let mut describe = Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*size.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.string() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })));
    { let new_val = length(Arc::new(GoCell::new(Some(100 as i64)))); *size.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_1 = {
    let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = describe.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", { let __v = (*size.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match any0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*text_1.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __s = &((*text_1.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[(2) as usize] }), format!("{}", (*Arc::new(GoCell::new(Some(({ let __s = &((*text_1.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[(0) as usize] } as char).to_string()))).lock().unwrap().as_ref().unwrap()))); __go_print_value };
    let __mutex_guard_source_936 = (*mu.lock().unwrap().as_ref().unwrap()).clone(); let __mutex_guard_936 = __mutex_guard_source_936.guard();
    std::mem::drop(__mutex_guard_936);
    let mut r#where = mu.clone();
    { let __go_print_arg_2 = r#where.try_lock(); let __go_print_value = println!("{} {}", format!("{}", { let __left = r#where.clone(); let __right = mu.clone().clone(); GoMutex::go_ptr_eq(&__left, &__right) }), format!("{}", __go_print_arg_2)); __go_print_value };
    { let __key = "bob".to_string(); let mut __map_guard = ages.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    { let __key = "ann".to_string(); let __rhs = (*p_1.lock().unwrap().as_ref().unwrap()); let mut __map_guard = ages.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __map_handle = ages.clone(); let __delete_key = &"none".to_string(); let mut __map_guard = __map_handle.lock().unwrap(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
    {
        let (mut age, mut ok_local) = { let __map = { let __map_holder = ages.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&"ann".to_string())) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(0))), false) } };;
        if ok_local {
            println!("{} {} {}", format!("{}", { let __v = (*age.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*ages.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = ages.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"nobody".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));;
        }
    }
    { let __go_print_arg_3 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = f_1.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_value = println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*place_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*next_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*defers.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r#match.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*global.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*p_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*i_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __v = (*ok_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_3)); __go_print_value };
    { let mut guard = defers.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let __rhs = 2; let mut guard = r#match.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - __rhs); };
    { let __target = (*global.lock().unwrap().as_ref().unwrap()).n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let new_val = 60; let __deref_target = (place_.clone()).clone(); *__deref_target.lock().unwrap() = Some(new_val); };
    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let mut guard = place_.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let __rhs = 2; let mut guard = next_.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() * __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let (mut v1_local, mut v2_local) = ({ let __tuple_value = { let __owned = v2_local.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }; __tuple_value }, { let __tuple_value = { let __owned = v1_local.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }; __tuple_value });
        { let new_val = { let __tmp_x = ({ let __v = (*v2_local.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*v1_local.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); __tmp_x + __tmp_y }; *r_.lock().unwrap() = Some(new_val); };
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
    println!("{} {} {} {} {} {}", format!("{}", { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*place_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*next_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*defers.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r#match.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*global.lock().unwrap().as_ref().unwrap())));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = hides(
        Arc::new(GoCell::new(Some(vec!["ab".to_string(), "cd".to_string()]))),
        Arc::new(GoCell::new(Some(3)))
    );
    println!("{} {}", format!("{}", { let __v = (*__go_mv_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_1_1));
    { let __go_print_arg_4 = hides_twice(); let __go_print_arg_5 = hides_around_goto(Arc::new(GoCell::new(Some(3)))); let __go_print_value = println!("{} {} {}", format!("{}", __go_print_arg_4), format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_5)); __go_print_value };
    println!("{}", format!("{}", (*generic__length(Arc::new(GoCell::new(Some({ let __arg_holder = size.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![length(Arc::new(GoCell::new(Some(1 as i64)))), length(Arc::new(GoCell::new(Some(2 as i64))))])))).lock().unwrap().as_ref().unwrap())));
    { let __idx = (1) as usize; let __rhs = 20; (*(*package_variables_and_the_locals_that_hide_them_store::Default.lock().unwrap().as_ref().unwrap()).size.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = "z".to_string(); let __seq_holder = (*Default.lock().unwrap().as_ref().unwrap()).names.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx].clone() + &__rhs; };
    { let new_val = package_variables_and_the_locals_that_hide_them_store::Default.clone().clone(); (*Default.lock().unwrap().as_mut().unwrap()).next = new_val; };
    { let __idx = (2) as usize; let __seq_holder = (*{ let __base = (*{ let __base = (*Default.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).size.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    { let __map_key = "second".to_string(); let __map_value = Arc::new(GoCell::new(Some((*package_variables_and_the_locals_that_hide_them_store::Hook.lock().unwrap().as_ref().unwrap()).clone()(Arc::new(GoCell::new(Some(2))))))); (*Counts.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let new_val = Arc::new(move |n: Arc<GoCell<Option<i64>>>| -> i64 {
        -(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>; *package_variables_and_the_locals_that_hide_them_store::Hook.lock().unwrap() = Some(new_val); };
    { let __outer_idx = (1) as usize; let __idx = (swap_names()) as usize; let __rhs = 8; (*GRID.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    let mut Match = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*Match.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    let __mutex_guard_source_1810 = package_variables_and_the_locals_that_hide_them_store::Mu.clone(); let __mutex_guard_1810 = __mutex_guard_source_1810.guard();
    (*MU.lock().unwrap().as_ref().unwrap()).unlock();
    { let __go_print_arg_6 = {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = Hook.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some(5)))
    )
}; let __go_print_arg_7 = total(); let __go_print_value = println!("{} {} {} {} {} {} {} {}", format!("{}", { let __slice_field = (*package_variables_and_the_locals_that_hide_them_store::Default.lock().unwrap().as_ref().unwrap()).names.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*package_variables_and_the_locals_that_hide_them_store::Default.lock().unwrap().as_ref().unwrap()).names.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", format_slice_values(&(*{ let __field = (*package_variables_and_the_locals_that_hide_them_store::Default.lock().unwrap().as_ref().unwrap()).size.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", format_map(&package_variables_and_the_locals_that_hide_them_store::Counts.clone())), format!("{}", format_nested_slice(&Grid)), format!("{}", __go_print_arg_6), format!("{}", { let __v = (*Match.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*package_variables_and_the_locals_that_hide_them_store::Match.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", __go_print_arg_7)); __go_print_value };
    { let new_val = 1; *runtime::MemProfileRate().lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", runtime::MemProfileRate()));
    let mut wg = WaitGroup::new();
    for _ in 0..((8) as i64) {
        wg.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut mu_local = mu_local.clone();
        let _ = &mu_local;
        let __mutex_guard_source_2098 = package_variables_and_the_locals_that_hide_them_store::Mu.clone(); let __mutex_guard_2098 = __mutex_guard_source_2098.guard();
        // mu.Unlock() handled by RAII guard
        { let __idx = (0) as usize; let mut __seq_guard = table_1.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
    wg.wait();
    println!("{}", format!("{}", { let __seq = { let __seq_holder = table_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
}

pub fn __go_nil_recv_tree_count(tree: Arc<GoCell<Option<tree>>>) -> i64 {
    if { let __nil_result = (*tree.lock().unwrap()).is_none(); __nil_result } {
        return 0;
    }
    return {
        let __tmp_x = { let __tmp_x = 1; let __tmp_y = __go_nil_recv_tree_count({ let __field = (*tree.lock().unwrap().as_ref().unwrap()).left.clone(); __field }); __tmp_x + __tmp_y };
        let __tmp_y = __go_nil_recv_tree_count({ let __field = (*tree.lock().unwrap().as_ref().unwrap()).right.clone(); __field });
        __tmp_x + __tmp_y
    };
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for tree {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Global {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
