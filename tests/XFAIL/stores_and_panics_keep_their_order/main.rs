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


// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<node>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<[i64; 2]>() {
        format_slice_values(&v[..])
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

fn go_any_eq(left: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, right: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    if Arc::ptr_eq(left, right) {
        let guard = left.lock().unwrap();
        return match guard.as_ref() {
            None => true,
            Some(value) => go_any_values_eq(value.as_ref(), value.as_ref()),
        };
    }
    let left_guard = left.lock().unwrap();
    let right_guard = right.lock().unwrap();
    match (left_guard.as_ref(), right_guard.as_ref()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(left), Some(right)) => go_any_values_eq(left.as_ref(), right.as_ref()),
    }
}

fn go_any_values_eq(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> bool {
    if left.type_id() != right.type_id() {
        return false;
    }
    if let Some(v) = left.downcast_ref::<i32>() { return right.downcast_ref::<i32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i64>() { return right.downcast_ref::<i64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i8>() { return right.downcast_ref::<i8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i16>() { return right.downcast_ref::<i16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u32>() { return right.downcast_ref::<u32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u64>() { return right.downcast_ref::<u64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u8>() { return right.downcast_ref::<u8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u16>() { return right.downcast_ref::<u16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<usize>() { return right.downcast_ref::<usize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<isize>() { return right.downcast_ref::<isize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f64>() { return right.downcast_ref::<f64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f32>() { return right.downcast_ref::<f32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<String>() { return right.downcast_ref::<String>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<&str>() { return right.downcast_ref::<&str>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<bool>() { return right.downcast_ref::<bool>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<char>() { return right.downcast_ref::<char>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<node>>>>() { return right.downcast_ref::<Arc<GoCell<Option<node>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<[i64; 2]>() { return right.downcast_ref::<[i64; 2]>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    panic!("interface comparison with uncomparable dynamic type")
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<node>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[i64; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "[]int" }
    if val.is::<Arc<GoCell<Option<node>>>>() { return "*main.node" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<[i64; 2]>() { return "[2]int" }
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

#[derive(Clone)]
pub struct node {
    pub n: Arc<GoCell<Option<i64>>>,
    pub s: Arc<GoCell<Option<Vec<i64>>>>,
    pub arr: Arc<GoCell<Option<[i64; 3]>>>,
    pub grid: Arc<GoCell<Option<[[i64; 3]; 3]>>>,
    pub next: Arc<GoCell<Option<node>>>,
    pub m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
    pub f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.grid.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = self.next.clone();
        let __go_clone_5_0 = self.m.clone();
        let __go_clone_6_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
            s: __go_clone_1_0,
            arr: __go_clone_2_0,
            grid: __go_clone_3_0,
            next: __go_clone_4_0,
            m: __go_clone_5_0,
            f: __go_clone_6_0,
        }
    }
}


impl Default for node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0))));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| std::array::from_fn::<_, 3, _>(|_| 0)))));
        let __go_default_4_0 = Arc::new(GoCell::new(None));
        let __go_default_5_0 = Arc::new(GoCell::new(None));
        let __go_default_6_0 = Arc::new(GoCell::new(None));
        Self {
            n: __go_default_0_0,
            s: __go_default_1_0,
            arr: __go_default_2_0,
            grid: __go_default_3_0,
            next: __go_default_4_0,
            m: __go_default_5_0,
            f: __go_default_6_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.s));
        let __go_fmt_2 = format!("{}", format_slice(&self.arr));
        let __go_fmt_3 = format!("{}", format_nested_slice(&self.grid));
        let __go_fmt_4 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_5 = format!("{}", format_map(&self.m));
        let __go_fmt_6 = format!("{}", "<func>");
        write!(f, "{{{} {} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5, __go_fmt_6)
    }
}


#[derive(Debug, Clone)]
pub struct big {
    pub a: Arc<GoCell<Option<[i64; 40]>>>,
    pub n: Arc<GoCell<Option<i64>>>,
}

impl big {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for big {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 40, _>(|_| 0))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for big {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.a));
        let __go_fmt_1 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for big {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct pair {
    pub a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
    pub b: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}

impl pair {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.a.clone();
        let __go_clone_0_1 = self.b.clone();
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}

impl std::fmt::Display for pair {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.a.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        let __go_fmt_1 = format!("{}", match self.b.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair {
    fn eq(&self, other: &Self) -> bool {
        (
            go_any_eq(&self.a, &other.a)
                && go_any_eq(&self.b, &other.b)
        )
    }
}


pub trait number: std::fmt::Display + Any {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool;
}

impl Clone for Box<dyn number + Send + Sync> {
    fn clone(&self) -> Self {
        number::__go_clone_box_number(self.as_ref())
    }
}

impl number for i8 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i16 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for i64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for isize {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u8 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u16 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for u64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for usize {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for f32 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for f64 {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl number for String {
    fn __go_clone_box_number(&self) -> Box<dyn number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

pub(crate) static base_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static arr0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[i64; 2]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static st0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<AnonymousStruct1>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ptr0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<node>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static nest0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Vec<i64>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static any0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static any1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static mapIn0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ptrs0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Arc<GoCell<Option<node>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static pairs: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<pair>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static call0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static callLit: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static x0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static y0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static z0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static w0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static e0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static fn0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static short0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static swap0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static afterBlank: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *base_1.lock().unwrap() = Some(0);
    *arr0.lock().unwrap() = Some(std::array::from_fn::<_, 2, _>(|_| 0));
    *st0.lock().unwrap() = Some(Default::default());
    *ptr0.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *nest0.lock().unwrap() = Some(Vec::nil());
    *any0.lock().unwrap() = None;
    *any1.lock().unwrap() = None;
    *mapIn0.lock().unwrap() = Some(Vec::nil());
    *ptrs0.lock().unwrap() = Some(Vec::nil());
    *pairs.lock().unwrap() = Some(Vec::nil());
    *call0.lock().unwrap() = Some(String::new());
    *callLit.lock().unwrap() = Some(String::new());
    *x0.lock().unwrap() = Some(0);
    *y0.lock().unwrap() = Some(0);
    *z0.lock().unwrap() = None;
    *w0.lock().unwrap() = None;
    *e0.lock().unwrap() = None;
    *fn0.lock().unwrap() = Some(Vec::nil());
    *short0.lock().unwrap() = Some(false);
    *swap0.lock().unwrap() = Some(String::new());
    *afterBlank.lock().unwrap() = Some(0);
    *base_1.lock().unwrap() = Some(2);
    {
        let mut __go_array = std::vec::Vec::<i64>::with_capacity(2);
        __go_array.push(({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __go_array.push(bump());
        let __go_array: [i64; 2] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!("go2rust array literal length mismatch") };
        *arr0.lock().unwrap() = Some(__go_array);
    }
    *st0.lock().unwrap() = Some(AnonymousStruct1 { a: Arc::new(GoCell::new(Some({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Arc::new(GoCell::new(Some(bump()))) });
    *ptr0.lock().unwrap() = Some(Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), arr: Arc::new(GoCell::new(Some([bump(), ({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), 0]))), ..Default::default() }))));
    {
        let mut __go_slice = Vec::<Vec<i64>>::with_capacity(2);
        __go_slice.push(vec![({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), bump()]);
        __go_slice.push(vec![{ let __tmp_x = (*base_1.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }, bump()]);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *nest0.lock().unwrap() = Some(__go_slice);
    }
    *any0.lock().unwrap() = Some(Box::new(Arc::new(GoCell::new(Some(vec![({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), bump()]))).clone()) as Box<dyn Any + Send + Sync>);
    *any1.lock().unwrap() = { let __rhs_holder = Arc::new(GoCell::new(Some(Box::new([({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), bump()]) as Box<dyn Any + Send + Sync>))).clone(); let __rhs_guard = __rhs_holder.lock().unwrap(); (*__rhs_guard).clone() };
    {
        let mut __go_slice = Vec::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>::with_capacity(2);
        __go_slice.push(Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([((*base_1.lock().unwrap().as_ref().unwrap()), Arc::new(GoCell::new(Some(bump()))))])))));
        __go_slice.push(Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([((*base_1.lock().unwrap().as_ref().unwrap()), Arc::new(GoCell::new(Some(bump()))))])))));
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *mapIn0.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<Arc<GoCell<Option<node>>>>::with_capacity(3);
        __go_slice.push(Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))));
        __go_slice.push(Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(bump()))), ..Default::default() }))));
        __go_slice.push(Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))));
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *ptrs0.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<pair>::with_capacity(2);
        __go_slice.push(pair { a: Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>))), b: Arc::new(GoCell::new(Some(Box::new(bump()) as Box<dyn Any + Send + Sync>))), ..Default::default() });
        __go_slice.push(pair { b: Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>))), a: Arc::new(GoCell::new(Some(Box::new(bump()) as Box<dyn Any + Send + Sync>))), ..Default::default() });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *pairs.lock().unwrap() = Some(__go_slice);
    }
    *call0.lock().unwrap() = Some((*{ let __go_print_arg_1 = bump(); let __go_print_value = Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_1))))); __go_print_value }.lock().unwrap().as_ref().unwrap()).clone());
    *callLit.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some(vec![({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), bump()]))))), format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap()).clone());
    *x0.lock().unwrap() = Some(({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    *y0.lock().unwrap() = Some(bump());
    *z0.lock().unwrap() = Some(Box::new({ let __arg_holder = base_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>);
    *w0.lock().unwrap() = Some(Box::new(bump()) as Box<dyn Any + Send + Sync>);
    { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from((*{ let __go_print_arg_2 = bump(); let __go_print_value = Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_2), format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); __go_print_value }.lock().unwrap().as_ref().unwrap()).clone()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *e0.lock().unwrap() = new_val; }
    *fn0.lock().unwrap() = Some((*{ let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Vec<i64>>>> {
        let mut v = bump();
        Arc::new(GoCell::new(Some(vec![({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), v])))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Vec<i64>>>> + Send + Sync>))); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Vec<i64>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.lock().unwrap().as_ref().unwrap()).clone());
    *short0.lock().unwrap() = Some({ let __tmp_x = (*base_1.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x > __tmp_y } && { let __tmp_x = { let __go_rhs_1 = Arc::new(GoCell::new(Some(bump()))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*base_1.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; let __tmp_y = 0; __tmp_x == __tmp_y });
    *swap0.lock().unwrap() = Some(format!("{}{}", (*strings::repeat(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some({ let __tmp_x = bump(); let __tmp_y = (*base_1.lock().unwrap().as_ref().unwrap()); __tmp_x - __tmp_y })))).lock().unwrap().as_ref().unwrap()), (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
    let _ = bump();
    *afterBlank.lock().unwrap() = Some(({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}


impl big {
    pub fn val(&self, xs: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> i64 {
        let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
        return { let __tmp_x = ({ let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x * __tmp_y } as i64); let __tmp_y = (({ let __len = (*xs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x + __tmp_y };
    }

    pub fn ptr(&self, x: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y };
    }
}

impl node {
    pub fn val(&self, x: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y };
    }

    pub fn up(&mut self) -> i64 {
        { let __target = self.n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn push(&mut self, x: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<i64>>>> {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.s.clone(); let __append_value = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.s.lock().unwrap() = __slice_header; };
        return self.s.clone();
    }
}

pub fn bump() -> i64 {
    { let mut guard = base_1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    (*base_1.lock().unwrap().as_ref().unwrap())
}

pub fn guard(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "panic:".to_string()), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
        } else {
            println!("{} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "ok".to_string()));;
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

pub fn sum__float64(p: Arc<GoCell<Option<f64>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> f64 + Send + Sync>>>>) -> f64 {
    return { let __go_rhs_2 = Arc::new(GoCell::new(Some({
        let __f: Arc<dyn Fn() -> f64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }))); let __go_binary_value = { let __tmp_x = { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*__go_rhs_2.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
}

pub fn pick__int(s: Arc<GoCell<Option<Vec<i64>>>>, i: Arc<GoCell<Option<i64>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>) -> (i64, i64) {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    return (
        { let __arg_value = { let __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value },
        {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }
    );
}

pub fn show__int(p: Arc<GoCell<Option<i64>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    { let __go_print_arg_3 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_value = Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_3))))); __go_print_value }
}

pub fn results(p: Arc<GoCell<Option<node>>>) -> (i64, i64, Arc<GoCell<Option<Vec<i64>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut a: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut b: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut c: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let a_defer_captured = a.clone(); let b_defer_captured = b.clone(); let c_defer_captured = c.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {} {}", format!("{}", "results".to_string()), format!("{}", { let __v = (*a_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&c_defer_captured)));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let new_val = 7; *a.lock().unwrap() = Some(new_val); };
        {
        { let new_val = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; *a.lock().unwrap() = Some(new_val); };;
        { let new_val = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *b.lock().unwrap() = Some(new_val); };;
        { let new_val = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *c.lock().unwrap() = __moved_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()), c.clone());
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
            ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()), c.clone())
        }
    }
}

pub fn results_panic(p: Arc<GoCell<Option<node>>>, zero: Arc<GoCell<Option<i64>>>) -> (i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut a: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut b: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let a_defer_captured = a.clone(); let b_defer_captured = b.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
        println!("{} {} {}", format!("{}", "resultsPanic".to_string()), format!("{}", { let __v = (*a_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __tmp_0 = 7;
            let __tmp_1 = 8;
            *a.lock().unwrap() = Some(__tmp_0);
            *b.lock().unwrap() = Some(__tmp_1);
        };
        {
        { let new_val = { let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *a.lock().unwrap() = Some(new_val); };;
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }; *b.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()));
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
            ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()))
        }
    }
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

    __go_init_all();
    println!("{} {} {} {} {} {} {} {}", format!("{}", format_slice(&arr0.clone())), format!("{}", (*st0.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*(*ptr0.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice_values(&(*{ let __field = (*(*ptr0.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).arr.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", { let __rows = nest0.lock().unwrap(); match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => "[]".to_string() } }), format!("{}", { let __text = match any0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match any1.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __maps = (*mapIn0.clone().lock().unwrap()).as_ref().map(|__v| __v.to_vec()).unwrap_or_default(); format!("[{}]", __maps.iter().map(|__m| format_map(__m)).collect::<Vec<_>>().join(" ")) }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", (*(*{ let __seq = { let __seq_holder = ptrs0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*{ let __seq = { let __seq_holder = ptrs0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*{ let __seq = { let __seq_holder = ptrs0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice(&pairs.clone())), format!("{}", { let __v = (*call0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*callLit.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*x0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*y0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match z0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match w0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match e0.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", format_slice(&fn0.clone())), format!("{}", { let __v = (*short0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*swap0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*afterBlank.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let (mut s, mut five, mut one, mut zero) = (Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64]))), Arc::new(GoCell::new(Some(5i64))), Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(0i64))));
    let mut i: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)));
    let mut np: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
    let mut nb: Arc<GoCell<Option<big>>> = Arc::new(GoCell::new(None));
    let mut p = Arc::new(GoCell::new(Some(node {
        n: Arc::new(GoCell::new(Some(1))),
        s: Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 8i64]))),
        arr: Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))),
        m: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))])))),
        ..Default::default()
    })));
    let mut __cell_p_1 = Arc::new(GoCell::new(Some(AnonymousStruct2 { v: p.clone() })));
    let mut b = Arc::new(GoCell::new(Some(big { n: Arc::new(GoCell::new(Some(3))), ..Default::default() })));
    let mut lo = Arc::new(GoCell::new(Some(0i64)));
    let mut lo_closure_clone = lo.clone(); let mut next = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut lo_closure_clone = lo_closure_clone.clone();
        { let mut guard = lo_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __v = (*lo_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    let mut lo_closure_clone = lo.clone(); let mut far = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut lo_closure_clone = lo_closure_clone.clone();
        { let __rhs = 3; let mut guard = lo_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        return { let __v = (*lo_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = ({ let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __high = ({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = far.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = ({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize;
        let __high = ({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = far.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let new_val = 0; *lo.lock().unwrap() = Some(new_val); };
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let far_closure_clone = far.clone(); let lo_closure_clone = lo.clone(); guard(
        Arc::new(GoCell::new(Some("slice3".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
            let mut __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
            let __low = ({ let __v = (*lo_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = ({
                let __f: Arc<dyn Fn() -> i64 + Send + Sync> = far_closure_clone.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            }) as usize;
            let __max = ({
                let __f: Arc<dyn Fn() -> i64 + Send + Sync> = far_closure_clone.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            }) as usize;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))))), format!("{}", { let __v = (*lo_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    { let new_val = 0; *lo.lock().unwrap() = Some(new_val); };
    { let new_val = 0; *lo.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_4 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_arg_5 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_arg_6 = Arc::new(GoCell::new(Some(({ let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).grid.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x % __tmp_y }) as usize].clone() })[({ let __tmp_x = ({ let __tmp_x = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __tmp_y = { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }); let __tmp_y = 3; __tmp_x % __tmp_y }) as usize].clone()))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x % __tmp_y }) as usize].clone() }), format!("{}", __go_print_arg_4), format!("{}", { let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x % __tmp_y }) as usize].clone() }), format!("{}", __go_print_arg_5), format!("{}", { let __v = (*__go_print_arg_6.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let new_val = 0; *lo.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_7 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_arg_8 = Arc::new(GoCell::new(Some({
    let mut __s = String::new();
    __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
    __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }))))).lock().unwrap().as_ref().unwrap())));
    __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
    __s
}))); let __go_print_value = println!("{} {} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &("abcdefgh".to_string()); let __low = ({ let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_7), format!("{}", { let __v = (*__go_print_arg_8.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let (mut x, mut y) = ({ let __tuple_value = { let __owned = lo.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }; __tuple_value }, { let __tuple_value = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; __tuple_value });
    println!("{} {}", format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", y));
    {
        let __tmp_0 = {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        let __tmp_1 = ({ let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v });
        *lo.lock().unwrap() = Some(__tmp_0);
        *x.lock().unwrap() = Some(__tmp_1);
    };
    println!("{} {}", format!("{}", { let __v = (*lo.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    {
        let __go_lhs_sequence_1 = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.clone();
        let __go_lhs_index_1 = ({ let __tmp_x = (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 3; __tmp_x % __tmp_y }) as usize;
        let __tmp_0 = { let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
        let __tmp_1 = { let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
        *(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_0);
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    println!("{} {}", format!("{}", (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice_values(&(*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_ref().unwrap()).clone())));
    {
        let __go_lhs_sequence_0 = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone();
        let __go_lhs_index_0 = ({
            let __tmp_x = { let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
            let __tmp_y = 8;
            __tmp_x % __tmp_y
        }) as usize;
        let __go_lhs_sequence_1 = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone();
        let __go_lhs_index_1 = (1) as usize;
        let __tmp_0 = { let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
        let __tmp_1 = { let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({
            let __tmp_x = { let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            let __tmp_y = 8;
            __tmp_x % __tmp_y
        }) as usize].clone() };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    println!("{}", format!("{}", { let __slice_field = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).s.lock().unwrap().as_ref().unwrap()).clone())) } }));
    {
        let __tmp_0 = Arc::new(GoCell::new(Some(node {
            n: Arc::new(GoCell::new(Some(50))),
            m: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))),
            arr: Arc::new(GoCell::new(Some([4i64, 5i64, 6i64]))),
            ..Default::default()
        })));
        let __tmp_1 = { let __field = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __field };
        (*__cell_p_1.lock().unwrap().as_mut().unwrap()).v = __tmp_0.clone();
        (*(*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_mut().unwrap()).next = __tmp_1.clone();
    };
    println!("{} {}", format!("{}", (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())), format!("{}", { let __nil_target = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }));
    println!("{} {} {}", format!("{}", { let __method_args = (Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))),); { let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *const node = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const node }; let __result = unsafe { &*__recv_ptr }.val(__method_args.0); __result } }), format!("{}", ({ let __v = (*(*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }).val(Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))))), format!("{}", {
        let __recv = node { n: Arc::new(GoCell::new(Some({ let __selector_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ..Default::default() };
        let __result = __recv.val(
            Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))),
        );
        __result
    }));
    { let __map_holder = (*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).m.clone(); let __key = "k".to_string(); let __rhs = { let __go_rhs_3 = Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_3.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __map_key = { let __map_key_holder = Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())))))).clone(); let __map_key_guard = __map_key_holder.lock().unwrap(); let __cloned = (*__map_key_guard.as_ref().unwrap()).clone(); std::mem::drop(__map_key_guard); __cloned }; let __map_value = Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); (*(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{}", format!("{}", format_map(&(*{ let __base = (*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).m)));
    let mut ii = Arc::new(GoCell::new(Some(1i64)));
    let mut ii_closure_clone = ii.clone(); let mut inc = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut ii_closure_clone = ii_closure_clone.clone();
        { let mut guard = ii_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __v = (*ii_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    { let __rhs = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = inc.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; let mut guard = ii.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    println!("{}", format!("{}", { let __v = (*ii.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let new_val = { let __go_rhs_4 = Arc::new(GoCell::new(Some({
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = inc.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = { let __v = (*ii.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_4.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; *ii.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", { let __v = (*ii.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut a = Arc::new(GoCell::new(Some([1i64, 2i64, 3i64])));
    let a_closure_clone = a.clone(); let mut setA = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        { let __idx = (0) as usize; let __rhs = 9; (*a_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        return { let __seq = { let __seq_holder = a_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    { let __go_print_arg_9 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = setA.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_value = println!("{} {} {}", format!("{}", format_slice(&a)), format!("{}", __go_print_arg_9), format!("{}", format_slice(&a))); __go_print_value };
    { let __idx = (0) as usize; let __rhs = 1; (*a.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    let mut c = Arc::new(GoCell::new(Some([({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), [{
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = setA.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }, 0, 0]])));
    println!("{} {}", format!("{}", format_nested_slice(&c)), format!("{}", { let __go_cmp_call_5 = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = setA.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; let __go_binary_value = { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some([__go_cmp_call_5, 2i64, 3i64]))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }; __go_binary_value }));
    let (mut __go_mv_1_0, mut __go_mv_1_1, mut __go_mv_1_2) = results(Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))));
    let mut __go_mv_1_2 = { let __slice_header = GoSliceHeader::go_slice_header(&__go_mv_1_2); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1), format!("{}", format_slice(&__go_mv_1_2)));
    let (mut __go_mv_2_0, mut __go_mv_2_1) = results_panic(
        Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = zero.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
    );
    println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1));
    let mut f = Arc::new(GoCell::new(Some(1.5)));
    let mut f_closure_clone = f.clone(); let mut ii_closure_clone = ii.clone(); println!("{} {}", { let __text = go_float_string((sum__float64(f_closure_clone.clone(), Arc::new(GoCell::new(Some({ let mut f_closure_clone_closure_clone = f_closure_clone.clone(); Arc::new(move || -> f64 {
        let mut f_closure_clone_closure_clone = f_closure_clone_closure_clone.clone();
        { let new_val = 3.0; *f_closure_clone_closure_clone.lock().unwrap() = Some(new_val); };
        1.0
    }) as Arc<dyn Fn() -> f64 + Send + Sync> }))))) as f64, false); __text }, format!("{}", (*show__int(ii_closure_clone.clone(), Arc::new(GoCell::new(Some({ let mut ii_closure_clone_closure_clone = ii_closure_clone.clone(); Arc::new(move || -> i64 {
        let mut ii_closure_clone_closure_clone = ii_closure_clone_closure_clone.clone();
        { let new_val = 0; *ii_closure_clone_closure_clone.lock().unwrap() = Some(new_val); };
        1
    }) as Arc<dyn Fn() -> i64 + Send + Sync> })))).lock().unwrap().as_ref().unwrap())));
    let (mut __go_mv_3_0, mut __go_mv_3_1) = pick__int(s.clone(), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        0
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))));
    println!("{} {}", format!("{}", __go_mv_3_0), format!("{}", __go_mv_3_1));
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("println".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }), format!("{}", { let __text = match { let __pointee = (*({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("bool".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }), format!("{}", { let __nil_result = (*({ let val = i_closure_clone.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } }).lock().unwrap()).is_none(); __nil_result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("deref".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }), format!("{}", (*(*({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("pair".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut a, mut b) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }))); __tuple_value }, { let __tuple_value = ({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).clone(); __tuple_value });
        println!("{} {}", format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match { let __pointee = (*b.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("lit".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x = Arc::new(GoCell::new(Some(vec![Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>, Box::new(({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).clone()) as Box<dyn Any + Send + Sync>])));
        println!("{}", format!("{}", format_any_slice(&x)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let nb_closure_clone = nb.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("defer big idx".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_1 = Arc::new(GoCell::new(Some({ let __v = (*nb_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let mut __go_call_arg_2 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_1_defer_captured = { let __defer_receiver = (*__go_call_arg_1.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let __go_call_arg_2_defer_captured = Arc::new(GoCell::new((*__go_call_arg_2.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_1_defer_captured.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.val(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __go_call_arg_2_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let nb_closure_clone = nb.clone(); let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("defer big div".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_3 = Arc::new(GoCell::new(Some({ let __v = (*nb_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let mut __go_call_arg_4 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
    let __go_call_arg_3_defer_captured = { let __defer_receiver = (*__go_call_arg_3.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let __go_call_arg_4_defer_captured = Arc::new(GoCell::new((*__go_call_arg_4.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_3_defer_captured.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.val(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __go_call_arg_4_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let nb_closure_clone = nb.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("defer big nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_5 = Arc::new(GoCell::new(Some({ let __v = (*nb_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let mut __go_call_arg_6 = Arc::new(GoCell::new(Some({ let __selector_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let mut __go_call_arg_7 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_5_defer_captured = { let __defer_receiver = (*__go_call_arg_5.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let __go_call_arg_6_defer_captured = Arc::new(GoCell::new((*__go_call_arg_6.lock().unwrap()).clone())); let __go_call_arg_7_defer_captured = Arc::new(GoCell::new((*__go_call_arg_7.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_5_defer_captured.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.val(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __go_call_arg_6_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __arg_holder = __go_call_arg_7_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let nb_closure_clone = nb.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("defer ptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_8 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_8_defer_captured = Arc::new(GoCell::new((*__go_call_arg_8.lock().unwrap()).clone())); let nb_defer_captured = nb_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = nb_defer_captured.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.ptr(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_8_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("defer lit".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_9 = os::Stdout().clone();
    let mut __go_call_arg_10 = Arc::new(GoCell::new(Some(vec![{ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }, { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }])));
    let mut __go_call_arg_11 = Arc::new(GoCell::new(Some({ let __selector_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_10_defer_captured = Arc::new(GoCell::new((*__go_call_arg_10.lock().unwrap()).clone())); let __go_call_arg_11_defer_captured = Arc::new(GoCell::new((*__go_call_arg_11.lock().unwrap()).clone())); let __go_call_arg_9_defer_captured = __go_call_arg_9.clone(); __defer_stack.push(Box::new(move || {
        { let __s = format!("{} {}\n", format!("{}", format_slice(&__go_call_arg_10_defer_captured)), format!("{}", { let __v = (*__go_call_arg_11_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v })); let __recv = __go_call_arg_9_defer_captured.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; unsafe { &mut *__recv_ptr }.write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("defer lit2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_12 = Arc::new(GoCell::new(Some([{ let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }, { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }])));
    let mut __go_call_arg_13 = Arc::new(GoCell::new(Some({ let __selector_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_12_defer_captured = __go_call_arg_12.clone(); let __go_call_arg_13_defer_captured = Arc::new(GoCell::new((*__go_call_arg_13.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        show2(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_12_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_13_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("defer lit3".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_14 = Arc::new(GoCell::new(Some([1i64, 2i64])));
    let mut __go_call_arg_15 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_14_defer_captured = __go_call_arg_14.clone(); let __go_call_arg_15_defer_captured = Arc::new(GoCell::new((*__go_call_arg_15.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        show2(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_14_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_15_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("defer fn".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_16 = Arc::new(GoCell::new({ let __func_value = (*(*np_closure_clone.lock().unwrap().as_ref().unwrap()).f.lock().unwrap()).clone(); __func_value }));
let mut __go_call_arg_16 = Arc::new(GoCell::new(GoFuncValue::go_func_value(&__go_call_arg_16)));
    let mut __go_call_arg_17 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_16_defer_captured = __go_call_arg_16.clone(); let __go_call_arg_17_defer_captured = Arc::new(GoCell::new((*__go_call_arg_17.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = __go_call_arg_16_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_17_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("defer fn2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_18 = Arc::new(GoCell::new({ let __func_value = (*(*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).f.lock().unwrap()).clone(); __func_value }));
let mut __go_call_arg_18 = Arc::new(GoCell::new(GoFuncValue::go_func_value(&__go_call_arg_18)));
    let __go_call_arg_18_defer_captured = __go_call_arg_18.clone(); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = __go_call_arg_18_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("defer order".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_19 = Arc::new(GoCell::new(Some([{ let __selector_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __recv = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }])));
    let mut __go_call_arg_20 = Arc::new(GoCell::new(Some({ let __selector_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_19_defer_captured = __go_call_arg_19.clone(); let __go_call_arg_20_defer_captured = Arc::new(GoCell::new((*__go_call_arg_20.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        show2(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_19_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_20_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let b_closure_clone = b.clone(); guard(
        Arc::new(GoCell::new(Some("defer big order".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_21 = Arc::new(GoCell::new(Some({ let __selector_holder = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let mut __go_call_arg_22 = { let __method_args = (Arc::new(GoCell::new(Some({ let __recv = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))),); { let __recv = b_closure_clone.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.ptr(__method_args.0); __result } };
    let mut __go_call_arg_23 = Arc::new(GoCell::new(Some({ let __selector_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let __go_call_arg_21_defer_captured = Arc::new(GoCell::new((*__go_call_arg_21.lock().unwrap()).clone())); let __go_call_arg_22_defer_captured = __go_call_arg_22.clone(); let __go_call_arg_23_defer_captured = Arc::new(GoCell::new((*__go_call_arg_23.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        println!("{} {} {}", format!("{}", { let __v = (*__go_call_arg_21_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_call_arg_22_defer_captured), format!("{}", { let __v = (*__go_call_arg_23_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }));
        { let new_val = 5; *(*b_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("defer arg".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_24 = Arc::new(GoCell::new(Some({ let __selector_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let mut __go_call_arg_25 = { let __recv = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
    let mut __go_call_arg_26 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    let __go_call_arg_24_defer_captured = __go_call_arg_24.clone(); let __go_call_arg_25_defer_captured = __go_call_arg_25.clone(); let __go_call_arg_26_defer_captured = Arc::new(GoCell::new((*__go_call_arg_26.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        println!("{} {} {}", format!("{}", format_slice(&__go_call_arg_24_defer_captured)), format!("{}", __go_call_arg_25_defer_captured), format!("{}", { let __v = (*__go_call_arg_26_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }));
        { let __idx = (0) as usize; let __rhs = 77; (*(*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let nb_closure_clone = nb.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("go big".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __go_call_arg_27 = Arc::new(GoCell::new(Some({ let __v = (*nb_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let mut __go_call_arg_28 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
    let __go_call_arg_27_thread = { let __defer_receiver = (*__go_call_arg_27.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let __go_call_arg_28_thread = Arc::new(GoCell::new(Some((*__go_call_arg_28.lock().unwrap().as_ref().unwrap()).clone()))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = __go_call_arg_27_thread.clone(); let __recv_ptr: *const big = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const big }; let __result = unsafe { &*__recv_ptr }.val(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __arg_holder = __go_call_arg_28_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value }])))); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("iface eq".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __right_holder = Arc::new(GoCell::new(Some(Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>))); go_any_eq(&i_closure_clone, &__right_holder) }), format!("{}", (*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("eq right".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", go_any_eq(&Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>))), &Arc::new(GoCell::new(Some(Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let np_closure_clone = np.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("eq mixed".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __right_holder = Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as Box<dyn Any + Send + Sync>))); go_any_eq(&Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>))), &__right_holder) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("neq mixed".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", !{ let __left_holder = Arc::new(GoCell::new(Some(Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>))); go_any_eq(&__left_holder, &Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>)))) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("eq var".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut e = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
        println!("{} {}", format!("{}", { let __left_holder = Arc::new(GoCell::new(Some(Box::new({ let __recv = e.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }) as Box<dyn Any + Send + Sync>))); go_any_eq(&__left_holder, &Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*e.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>)))) }), format!("{}", { let __go_cmp_call_6 = { let __recv = e.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __go_binary_value = go_any_eq(&Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*e.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>))), &Arc::new(GoCell::new(Some(Box::new(__go_cmp_call_6) as Box<dyn Any + Send + Sync>)))); __go_binary_value }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("array idx".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __seq = { let __seq_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("array grid".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", ({ let __seq = { let __seq_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).grid.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as usize].clone() })[({ let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as usize].clone()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let five_closure_clone = five.clone(); let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("array grid2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", ({ let __seq = { let __seq_holder = (*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).grid.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })[({ let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as usize].clone()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("array grid3".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __outer_idx = ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __idx = ({ let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as usize; let __rhs = (*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); (*(*{ let __base = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).grid.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("array grid4".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __outer_idx = ({ let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __idx = ({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as usize; let __seq_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).grid.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = &mut __seq_guard.as_mut().unwrap()[__outer_idx]; __seq[__idx] = __seq[__idx] + 1; }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("array set".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = ({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as usize; let __rhs = { let __recv = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; (*(*np_closure_clone.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("append spread".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", format_slice(&{ let __append_target = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).s.clone(); let __append_values: Vec<_> = { let __slice_holder = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("append elems".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", format_slice(&{ let __append_target = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).s.clone(); let __append_values = vec![
            { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) },
            { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() },
        ]; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("append get".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", format_slice(&{ let __append_target = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).clone(); let __append_value = { let __selector_holder = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("fprintln".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", (*{ let __field = (*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); let np_closure_clone = np.clone(); let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); guard(
        Arc::new(GoCell::new(Some("concat".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __go_lhs_call_7 = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __nil_result = (*np_closure_clone.lock().unwrap()).is_none(); __nil_result }))))); { let __go_rhs_8 = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); let __go_binary_value = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*__go_lhs_call_7.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some({ let __code = ({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() } as i32) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", { let __v = (*__go_rhs_8.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        }; __go_binary_value } }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("shift".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __shift_x = 1i64; let __shift_c = ((({ let __tmp_x = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("shift2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", { let __shift_x = 1i64; let __shift_c = ((({ let __tmp_x = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("make".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", format_slice(&Arc::new(GoCell::new(Some(vec![0i64; ({ let __tmp_x = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("array conv".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", format_slice(&{ let __v = (*s_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("array conv2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", format_slice(&{ let __v = (*s_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    guard(
        Arc::new(GoCell::new(Some("closure par".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut q, mut r) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
        let mut q_closure_clone = q.clone(); let mut h = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut q_closure_clone = q_closure_clone.clone();
        { let mut guard = q_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __v = (*q_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
        {
            let __tmp_0 = ({ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = { let __go_rhs_9 = Arc::new(GoCell::new(Some({
                let __f: Arc<dyn Fn() -> i64 + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            }))); let __go_binary_value = { let __tmp_x = { let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*__go_rhs_9.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
            *q.lock().unwrap() = Some(__tmp_0);
            *r.lock().unwrap() = Some(__tmp_1);
        };
        println!("{} {}", format!("{}", { let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> i64 + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = ({ let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v });
            *q.lock().unwrap() = Some(__tmp_0);
            *r.lock().unwrap() = Some(__tmp_1);
        };
        println!("{} {}", format!("{}", { let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let np_closure_clone = np.clone(); guard(
        Arc::new(GoCell::new(Some("half store".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut q = Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
        let q_defer_captured = q.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __field = (*q_defer_captured.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            *(*q.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_0);
            *(*np_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_1);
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let five_closure_clone = five.clone(); guard(
        Arc::new(GoCell::new(Some("half store2".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut q = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
        let q_defer_captured = q.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", format_slice(&q_defer_captured)));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __go_lhs_sequence_0 = q.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = q.clone();
            let __go_lhs_index_1 = ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let one_closure_clone = one.clone(); let zero_closure_clone = zero.clone(); guard(
        Arc::new(GoCell::new(Some("half store3".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut q = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
        let q_defer_captured = q.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", format_slice(&q_defer_captured)));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __go_lhs_sequence_0 = q.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = q.clone();
            let __go_lhs_index_1 = (1) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = { let __tmp_x = { let __v = (*one_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    guard(
        Arc::new(GoCell::new(Some("half store map".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut q = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let mut nm: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let q_defer_captured = q.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", format_map(&q_defer_captured)));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __go_lhs_map_0 = q.clone();
            let __go_lhs_key_0 = 1;
            let __go_lhs_map_1 = nm.clone();
            let __go_lhs_key_1 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(5)));
            let __tmp_1 = Arc::new(GoCell::new(Some(6)));
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut five_closure_clone = five.clone(); guard(
        Arc::new(GoCell::new(Some("range".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut five_closure_clone = five_closure_clone.clone();
        let mut q = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
        { let __range_holder = q.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_key, __range_five) in __range_values.iter().copied().enumerate() {
        { let __idx = (0) as usize; let __rhs = __range_key as i64; (*q.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let new_val = __range_five; *five_closure_clone.lock().unwrap() = Some(new_val); };
        println!("{} {}", format!("{}", format_slice(&q)), format!("{}", { let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    } }
        { let new_val = 5; *five_closure_clone.lock().unwrap() = Some(new_val); };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("switch".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut q = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
        {
        let _switch_val = { let __v = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned };
        let mut _fallthrough = false;
        let mut _matched = false;
        if !_matched && (_switch_val == { let __tmp_x = { let __recv = q.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __tmp_y = 1; __tmp_x - __tmp_y } || _switch_val == (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            println!("{} {}", format!("{}", "first".to_string()), format!("{}", (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
            _fallthrough = true;
        }
        if !_matched && (_switch_val == { let __recv = q.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            println!("{} {}", format!("{}", "second".to_string()), format!("{}", (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        }
        if !_matched || _fallthrough {
            _matched = true;
            _fallthrough = false;
            println!("{} {}", format!("{}", "none".to_string()), format!("{}", (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        }
    }
        'outer: loop {
        if { let __tmp_x = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x > __tmp_y } && { let __go_rhs_10 = Arc::new(GoCell::new(Some({ let __recv = q.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_10.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y }; __go_binary_value } {
            println!("{} {}", format!("{}", "grown".to_string()), format!("{}", (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
            break 'outer
        }
        println!("{}", format!("{}", "again".to_string()));
        break
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_p_1_closure_clone = __cell_p_1.clone(); guard(
        Arc::new(GoCell::new(Some("select".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut c = GoChannel::<i64>::new_buffered(4 as usize);
        let mut q = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
        {
    let __go_select_channel_0 = c.clone();
    let mut __go_select_value_0 = Some({ let __go_rhs_11 = Arc::new(GoCell::new(Some({ let __recv = q.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_11.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value });
    loop {
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            break;
        }
        break;
    }
    }
        let mut ok: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        {
    let __go_select_channel_0 = c.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let __go_recv_value_1 = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut __go_recv_ok_2 = Arc::new(GoCell::new(Some(__select_ok)));
            let mut __go_recv_value_1 = Arc::new(GoCell::new(Some(__go_recv_value_1)));
            {
                let __go_lhs_sequence_0 = (*q.lock().unwrap().as_ref().unwrap()).arr.clone();
                let __go_lhs_index_0 = ({ let __tmp_x = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 3; __tmp_x % __tmp_y }) as usize;
                let __tmp_0 = ({ let __v = (*__go_recv_value_1.lock().unwrap().as_ref().unwrap()).clone(); __v });
                let __tmp_1 = ({ let __v = (*__go_recv_ok_2.lock().unwrap().as_ref().unwrap()).clone(); __v });
                (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
                *ok.lock().unwrap() = Some(__tmp_1);
            };
            println!("{} {}", format!("{}", format_slice_values(&(*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).arr.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            break;
        }
        break;
    }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn show2(a: Arc<GoCell<Option<[i64; 2]>>>, n: Arc<GoCell<Option<i64>>>) {
    println!("{} {} {}", format!("{}", "show2".to_string()), format!("{}", format_slice(&a)), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct2 {
    pub v: Arc<GoCell<Option<node>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.v.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) type st0 = AnonymousStruct1;


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for big {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
