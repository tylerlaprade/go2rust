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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// A key of a map[any]V: a copy of the value the interface holds, or None
/// for the nil interface. Keys compare and order by dynamic type and value.
/// The second field is 0, but for a NaN, which is equal to no key, not even
/// another NaN: each NaN key gets a number of its own.
struct GoAnyKey(pub Option<Box<dyn Any + Send + Sync>>, pub u64);

#[allow(dead_code)]
impl GoAnyKey {
    /// The key of the interface value cell holds.
    fn new(__map_is_empty: bool, __cell: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Self {
        let __value = match Arc::try_unwrap(__cell) {
            Ok(__owned) => __owned.into_inner().unwrap(),
            Err(__shared) => __shared.lock().unwrap().as_ref().map(|__value| go_any_clone(__value.as_ref())),
        };
        if let Some(__value) = __value.as_ref() {
            go_any_key_check(__map_is_empty, __value.as_ref());
        }
        let __nan = __value.as_ref().map_or(false, |__value| {
            __value.downcast_ref::<f64>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<f32>().map_or(false, |__f| __f.is_nan())
        });
        if !__nan {
            return GoAnyKey(__value, 0);
        }
        static __GO_ANY_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        GoAnyKey(__value, __GO_ANY_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Panics as Go does for a key whose type it cannot hash.
    fn unhashable(__map_is_empty: bool, __type: &str) -> Self {
        go_any_key_unhashable(__map_is_empty, __type)
    }

    /// The interface value the key holds, in a cell of its own, as a
    /// range over the map gives it.
    fn value(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref()))))
    }
}

impl Clone for GoAnyKey {
    fn clone(&self) -> Self {
        GoAnyKey(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref())), self.1)
    }
}

impl PartialEq for GoAnyKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for GoAnyKey {}

impl PartialOrd for GoAnyKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GoAnyKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (&self.0, &other.0) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(left), Some(right)) => go_any_key_cmp(left.as_ref(), right.as_ref()).then(self.1.cmp(&other.1)),
        }
    }
}

impl std::fmt::Display for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => write!(f, "<nil>"),
            Some(__value) => write!(f, "{}", format_any(__value.as_ref())),
        }
    }
}

impl std::fmt::Debug for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

fn go_any_key_unhashable(map_is_empty: bool, name: &str) -> ! {
    if map_is_empty {
        panic!("hash of unhashable type: {}", name)
    }
    panic!("runtime error: hash of unhashable type {}", name)
}

/// Panics as Go does for a key whose dynamic type it cannot hash.
fn go_any_key_check(map_is_empty: bool, value: &(dyn Any + Send + Sync)) {
    if value.is::<Arc<GoCell<Option<Vec<i64>>>>>() { go_any_key_unhashable(map_is_empty, "[]int"); }
    let _ = (map_is_empty, value);
}

fn go_any_key_cmp(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> std::cmp::Ordering {
    if left.type_id() != right.type_id() {
        return left.type_id().cmp(&right.type_id());
    }
    if let Some(v) = left.downcast_ref::<i32>() { return v.cmp(right.downcast_ref::<i32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i64>() { return v.cmp(right.downcast_ref::<i64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i8>() { return v.cmp(right.downcast_ref::<i8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i16>() { return v.cmp(right.downcast_ref::<i16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u32>() { return v.cmp(right.downcast_ref::<u32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u64>() { return v.cmp(right.downcast_ref::<u64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u8>() { return v.cmp(right.downcast_ref::<u8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u16>() { return v.cmp(right.downcast_ref::<u16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<usize>() { return v.cmp(right.downcast_ref::<usize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<isize>() { return v.cmp(right.downcast_ref::<isize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<String>() { return v.cmp(right.downcast_ref::<String>().unwrap()); }
    if let Some(v) = left.downcast_ref::<&'static str>() { return v.cmp(right.downcast_ref::<&'static str>().unwrap()); }
    if let Some(v) = left.downcast_ref::<bool>() { return v.cmp(right.downcast_ref::<bool>().unwrap()); }
    if let Some(v) = left.downcast_ref::<char>() { return v.cmp(right.downcast_ref::<char>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f64>() { return v.go_key_cmp(right.downcast_ref::<f64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f32>() { return v.go_key_cmp(right.downcast_ref::<f32>().unwrap()); }
    panic!("runtime error: hash of unhashable type")
}

/// The order of keys that are floats, or arrays of them. -0 and +0 are one
/// key, and a NaN orders before the numbers, as fmt sorts a map's keys to
/// print it; an array orders element by element. This is a total order, so
/// a key holding a NaN is found where the map put it.
trait GoAnyKeyFloats {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering;
    #[allow(dead_code)]
    fn go_key_has_nan(&self) -> bool;
}

impl GoAnyKeyFloats for f64 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}

impl GoAnyKeyFloats for f32 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

#[derive(Debug, Clone)]
pub struct Box_ {
    pub arr: Arc<GoCell<Option<[i64; 3]>>>,
    pub word: Arc<GoCell<Option<[String; 2]>>>,
    pub by: Arc<GoCell<Option<[u64; 2]>>>,
    pub real: Arc<GoCell<Option<[f64; 2]>>>,
}

impl Box_ {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.word.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.by.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.real.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            arr: __go_clone_0_0,
            word: __go_clone_1_0,
            by: __go_clone_2_0,
            real: __go_clone_3_0,
        }
    }
}


impl Default for Box_ {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| String::new()))));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0))));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0.0))));
        Self {
            arr: __go_default_0_0,
            word: __go_default_1_0,
            by: __go_default_2_0,
            real: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for Box_ {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.arr));
        let __go_fmt_1 = format!("{}", format_slice(&self.word));
        let __go_fmt_2 = format!("{}", format_slice(&self.by));
        let __go_fmt_3 = format!("{}", format_slice(&self.real));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}
impl PartialEq for Box_ {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.arr.lock().unwrap().as_ref().cloned() }; let __right = { other.arr.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.word.lock().unwrap().as_ref().cloned() }; let __right = { other.word.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.by.lock().unwrap().as_ref().cloned() }; let __right = { other.by.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.real.lock().unwrap().as_ref().cloned() }; let __right = { other.real.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Box_ {}

impl PartialOrd for Box_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Box_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.arr.lock().unwrap().as_ref().cloned() };
            let __right = { other.arr.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.word.lock().unwrap().as_ref().cloned() };
            let __right = { other.word.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.by.lock().unwrap().as_ref().cloned() };
            let __right = { other.by.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.real.lock().unwrap().as_ref().cloned() };
            let __right = { other.real.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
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


pub fn ints(v: Arc<GoCell<Option<Vec<i64>>>>) -> Arc<GoCell<Option<Vec<i64>>>> {
    let mut v = Arc::new(GoCell::new((*v.lock().unwrap()).clone()));
    return v.clone();
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            print!("{}: {}\n", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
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

pub fn slices(s: Arc<GoCell<Option<Vec<i64>>>>, b: Arc<GoCell<Option<Box_>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    println!("{} {}", format!("{}", "add".to_string()), format!("{}", format_slice(&s)));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![0i64, ({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }) as usize].clone() };
        let __tmp_y = 1;
        __tmp_x + __tmp_y
    }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] - __rhs; };
    println!("{} {}", format!("{}", "sub".to_string()), format!("{}", format_slice(&s)));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 3;
        __tmp_x - __tmp_y
    }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = i64::wrapping_div(__seq[__idx], __rhs); };
    println!("{} {}", format!("{}", "div".to_string()), format!("{}", format_slice(&s)));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = ints(Arc::new(GoCell::new(Some(vec![{ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 1;
        __tmp_x | __tmp_y
    }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] & ! __rhs; };
    println!("{} {}", format!("{}", "clear".to_string()), format!("{}", format_slice(&s)));
}

pub fn maps(m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, b: Arc<GoCell<Option<Box_>>>, key: Arc<GoCell<Option<String>>>, at: Arc<GoCell<Option<i64>>>) {
    { let __map_holder = m.clone(); let __key = ({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __rhs = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    println!("{} {}", format!("{}", "add".to_string()), format!("{}", format_map(&m)));
    { let __map_holder = m.clone(); let __key = ({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 3;
        __tmp_x - __tmp_y
    }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some(i64::wrapping_div((*__value.as_ref().unwrap()).clone(), __rhs)); };
    println!("{} {}", format!("{}", "div".to_string()), format!("{}", format_map(&m)));
    { let __map_holder = m.clone(); let __key = ({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __rhs = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some(i64::wrapping_rem((*__value.as_ref().unwrap()).clone(), __rhs)); };
    println!("{} {}", format!("{}", "rem".to_string()), format!("{}", format_map(&m)));
}

pub fn keyed(m: Arc<GoCell<Option<BTreeMap<GoAnyKey, Arc<GoCell<Option<i64>>>>>>>, b: Arc<GoCell<Option<Box_>>>, key: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, at: Arc<GoCell<Option<i64>>>) {
    { let __map_holder = m.clone(); let __key = GoAnyKey::new(false, go_any_handle_copy(&key)); let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 3;
        __tmp_x - __tmp_y
    }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some(i64::wrapping_div((*__value.as_ref().unwrap()).clone(), __rhs)); };
    println!("{} {} {}", format!("{}", "keyed".to_string()), format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), go_any_handle_copy(&key)))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
}

pub fn words(s: Arc<GoCell<Option<Vec<String>>>>, b: Arc<GoCell<Option<Box_>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).word.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx].clone() + &__rhs; };
    println!("{} {}", format!("{}", "words".to_string()), format!("{}", (*strings::join(s.clone(), Arc::new(GoCell::new(Some(",".to_string())))).lock().unwrap().as_ref().unwrap())));
}

pub fn shifts(s: Arc<GoCell<Option<Vec<i32>>>>, b: Arc<GoCell<Option<Box_>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __shift_x = ({ let __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as i32; let __shift_c = ({ let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).by.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }; (*s.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __shift_x = ({ let __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as i32; let __shift_c = (({
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).by.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 1 as u64;
        __tmp_x - __tmp_y
    })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }; (*s.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {}", format!("{}", "shifts".to_string()), format!("{}", format_slice(&s)));
}

pub fn reals(s: Arc<GoCell<Option<Vec<f64>>>>, b: Arc<GoCell<Option<Box_>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = {
        let __tmp_x = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).real.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() };
        let __tmp_y = 1.0;
        __tmp_x + __tmp_y
    }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] * __rhs; };
    println!("{} {}", format!("{}", "reals".to_string()), format!("{}", format_slice(&s)));
}

pub fn fields(b: Arc<GoCell<Option<Box_>>>, c: Arc<GoCell<Option<Box_>>>, at: Arc<GoCell<Option<i64>>>) {
    { let __idx = ({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __seq = { let __seq_holder = (*c.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    println!("{} {}", format!("{}", "fields".to_string()), format!("{}", format_slice_values(&(*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())));
}

pub fn generic___celsius(s: Arc<GoCell<Option<Vec<Celsius>>>>, b: Arc<GoCell<Option<AnonymousStruct1>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = (*({ let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }).0.lock().unwrap().as_ref().unwrap()).clone(); let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx].clone() + __rhs; };
    println!("{} {}", format!("{}", "generic".to_string()), format!("{}", format_slice(&s)));
}

pub fn generic__int(s: Arc<GoCell<Option<Vec<i64>>>>, b: Arc<GoCell<Option<AnonymousStruct2>>>, i: Arc<GoCell<Option<i64>>>, at: Arc<GoCell<Option<i64>>>) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __seq = { let __seq_holder = (*b.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![({ let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as usize].clone() }; let mut __seq_guard = s.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    println!("{} {}", format!("{}", "generic".to_string()), format!("{}", format_slice(&s)));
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

    let mut r#box = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Box_>>> {
        Arc::new(GoCell::new(Some(Box_ {
            arr: Arc::new(GoCell::new(Some([3i64, 4i64, 5i64]))),
            word: Arc::new(GoCell::new(Some(["x".to_string(), "y".to_string()]))),
            by: Arc::new(GoCell::new(Some([2 as u64, 3 as u64]))),
            real: Arc::new(GoCell::new(Some([0.5, 1.5]))),
            ..Default::default()
        })))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box_>>> + Send + Sync>)));
    { let __range_values = vec![{
    let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box_>>> + Send + Sync> = r#box.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}, Arc::new(GoCell::new(None::<Box_>))]; for b in __range_values.iter() {
        for i in vec![1i64, 7i64].iter().copied() {
        for at in vec![0i64, 1i64, 9i64].iter().copied() {
        let mut name = Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result }), format!("{}", i), format!("{}", at)))));
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let i_closure_clone = i.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "slices ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        slices(
            Arc::new(GoCell::new(Some(vec![10i64, 20i64]))),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(i_closure_clone.clone()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let i_closure_clone = i.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "words ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        words(
            Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()]))),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(i_closure_clone.clone()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let i_closure_clone = i.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "shifts ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        shifts(
            Arc::new(GoCell::new(Some(vec![1 as i32, ((1 as i32) << (30 as i32)) as i32]))),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(i_closure_clone.clone()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let i_closure_clone = i.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "reals ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        reals(
            Arc::new(GoCell::new(Some(vec![1.0, 2.0]))),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(i_closure_clone.clone()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    }
    }
        for at in vec![0i64, 1i64, 9i64].iter().copied() {
        let mut name = Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result }), format!("{}", at)))));
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(10i64))))]))));
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let m_closure_clone = m.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "maps ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        maps(
            m_closure_clone.clone(),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some("a".to_string()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let m_closure_clone = m.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "new ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        maps(
            m_closure_clone.clone(),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some("b".to_string()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        println!("{}", format!("{}", format_map(&m)));
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "nil map ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        maps(
            Arc::new(GoCell::new(None)),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some("a".to_string()))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let mut k = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([(GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(10i64))))]))));
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "keyed ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        keyed(
            k_closure_clone.clone(),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let k_closure_clone = k.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "unhashable ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        keyed(
            k_closure_clone.clone(),
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(vec![1i64]))).clone()) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        println!("{}", format!("{}", ({ let __len = (*k.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let box_closure_clone = r#box.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "fields ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        fields(
            {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box_>>> + Send + Sync> = box_closure_clone.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            },
            b_closure_clone.clone(),
            Arc::new(GoCell::new(Some(at_closure_clone.clone())))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let at_closure_clone = at.clone(); let b_closure_clone = b.clone(); let box_closure_clone = r#box.clone(); r#try(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "nil fields ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __call_arg1 = {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box_>>> + Send + Sync> = box_closure_clone.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; fields(
    b_closure_clone.clone(),
    __call_arg1,
    Arc::new(GoCell::new(Some(at_closure_clone.clone())))
) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    }
    } }
    r#try(
        Arc::new(GoCell::new(Some("generic".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        generic___celsius(
            Arc::new(GoCell::new(Some(vec![Celsius(Arc::new(GoCell::new(Some(1.0)))), Celsius(Arc::new(GoCell::new(Some(2.0))))]))),
            Arc::new(GoCell::new(Some(AnonymousStruct1 { arr: Arc::new(GoCell::new(Some([Celsius(Arc::new(GoCell::new(Some(3.0)))), Celsius(Arc::new(GoCell::new(Some(4.0))))]))) }))),
            Arc::new(GoCell::new(Some(1))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("generic nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        generic__int(
            Arc::new(GoCell::new(Some(vec![1i64]))),
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(3))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub arr: Arc<GoCell<Option<[Celsius; 2]>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.arr.lock().unwrap().as_ref().cloned() }; let __right = { other.arr.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct1 {}

impl PartialOrd for AnonymousStruct1 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct1 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.arr.lock().unwrap().as_ref().cloned() };
            let __right = { other.arr.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            arr: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| Celsius(Arc::new(GoCell::new(Some(0.0))))))));
        Self {
            arr: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.arr));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub arr: Arc<GoCell<Option<[i64; 2]>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.arr.lock().unwrap().as_ref().cloned() }; let __right = { other.arr.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct2 {}

impl PartialOrd for AnonymousStruct2 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct2 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.arr.lock().unwrap().as_ref().cloned() };
            let __right = { other.arr.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            arr: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0))));
        Self {
            arr: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.arr));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl GoValueClone for Box_ {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
