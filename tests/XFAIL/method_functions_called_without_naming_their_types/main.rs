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
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct1>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<T>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<bytes::buffer::Buffer>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Emb>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Gen__float64>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Gen__string>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Num>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<P>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<T>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<time::r#mod::Duration_>() {
        format!("{}", v)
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

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// Go's append for a []any, whose elements have no Clone: in place while
/// the slice has room, else into a new backing array holding __copy of the
/// elements, so a full slice that shares its array with another one leaves
/// that array as it was. An element __copy has no copy for, such as a
/// channel or a function, leaves the append to GoSliceAppendBoxed.
trait GoSliceAppendInterfaces<T> {
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>);
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>);
}

impl<T> GoSliceAppendInterfaces<T> for GoSlice<T>
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>) {
        if self.len() == self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::push(self, __value);
    }
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>) {
        let __values = __values.into_boxed_values();
        if self.len() + __values.len() > self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::extend(self, __values);
    }
}

fn go_slice_copy_into_own_array<T>(__slice: &mut GoSlice<T>, __copy: &impl Fn(&T) -> Option<T>)
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    let mut __own = GoSlice::with_capacity(__slice.capacity());
    for __elem in __slice.as_slice() {
        match __copy(__elem) {
            Some(__elem_copy) => GoSliceAppendBoxed::push(&mut __own, __elem_copy),
            None => return,
        }
    }
    *__slice = __own;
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
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<T>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<bytes::buffer::Buffer>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Emb>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Gen__float64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Gen__string>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoChannel<Arc<GoCell<Option<T>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Num>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<P>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<T>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<time::r#mod::Duration_>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<AnonymousStruct1>() { return "main.local" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>>() { return "func(main.T) error" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "map[string]int" }
    if val.is::<Arc<GoCell<Option<T>>>>() { return "*main.T" }
    if val.is::<Arc<GoCell<Option<bytes::buffer::Buffer>>>>() { return "*bytes.Buffer" }
    if val.is::<Arc<GoCell<Option<f64>>>>() { return "*float64" }
    if val.is::<Emb>() { return "main.Emb" }
    if val.is::<Gen__float64>() { return "main.Gen[float64]" }
    if val.is::<Gen__string>() { return "main.Gen[string]" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<Num>() { return "main.Num" }
    if val.is::<P>() { return "main.P" }
    if val.is::<T>() { return "main.T" }
    if val.is::<time::r#mod::Duration_>() { return "time.Duration" }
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
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Gen__float64 {
    pub v: Arc<GoCell<Option<f64>>>,
}

impl Gen__float64 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Gen__float64 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Gen__float64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.v.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Gen__string {
    pub v: Arc<GoCell<Option<String>>>,
}

impl Gen__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Gen__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Gen__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Emb {
    pub t: Arc<GoCell<Option<T>>>,
    pub extra: Arc<GoCell<Option<i64>>>,
}

impl Emb {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.t.clone();
        let __go_clone_1_0 = { let __guard = self.extra.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            t: __go_clone_0_0,
            extra: __go_clone_1_0,
        }
    }
}


impl Default for Emb {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            t: __go_default_0_0,
            extra: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Emb {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.t.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.extra.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub type Getter = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>;


#[derive(Clone, Default)]
pub struct Holder {
    pub f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> + Send + Sync>>>>,
}

impl Holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            f: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct Num(pub Arc<GoCell<Option<i64>>>);

impl Clone for Num {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Num(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Num {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Num {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Num {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Num {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Num> for i64 {
    fn eq(&self, other: &Num) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Num> for i64 {
    fn partial_cmp(&self, other: &Num) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Num {
    type Output = Num;
    fn add(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Num {
    type Output = Num;
    fn add(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Num> for i64 {
    type Output = Num;
    fn add(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Num {
    type Output = Num;
    fn sub(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Num {
    type Output = Num;
    fn sub(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Num> for i64 {
    type Output = Num;
    fn sub(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Num {
    type Output = Num;
    fn mul(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Num {
    type Output = Num;
    fn mul(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Num> for i64 {
    type Output = Num;
    fn mul(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Num {
    type Output = Num;
    fn div(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Num {
    type Output = Num;
    fn div(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Num> for i64 {
    type Output = Num;
    fn div(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Num {
    type Output = Num;
    fn neg(self) -> Num {
        Num(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Num {
    type Output = Num;
    fn rem(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Num {
    type Output = Num;
    fn rem(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Num> for i64 {
    type Output = Num;
    fn rem(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Num {
    type Output = Num;
    fn bitand(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Num {
    type Output = Num;
    fn bitand(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Num> for i64 {
    type Output = Num;
    fn bitand(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Num {
    type Output = Num;
    fn bitor(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Num {
    type Output = Num;
    fn bitor(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Num> for i64 {
    type Output = Num;
    fn bitor(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Num {
    type Output = Num;
    fn bitxor(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Num {
    type Output = Num;
    fn bitxor(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Num> for i64 {
    type Output = Num;
    fn bitxor(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Num {
    type Output = Num;
    fn not(self) -> Num {
        Num(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Num {
    type Output = Num;
    fn shl(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Num {
    type Output = Num;
    fn shl(self, other: i32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Num {
    type Output = Num;
    fn shl(self, other: i8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Num {
    type Output = Num;
    fn shl(self, other: i16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Num {
    type Output = Num;
    fn shl(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Num {
    type Output = Num;
    fn shl(self, other: u32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Num {
    type Output = Num;
    fn shl(self, other: u8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Num {
    type Output = Num;
    fn shl(self, other: u16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Num {
    type Output = Num;
    fn shl(self, other: u64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Num {
    type Output = Num;
    fn shl(self, other: usize) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Num {
    type Output = Num;
    fn shr(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Num {
    type Output = Num;
    fn shr(self, other: i32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Num {
    type Output = Num;
    fn shr(self, other: i8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Num {
    type Output = Num;
    fn shr(self, other: i16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Num {
    type Output = Num;
    fn shr(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Num {
    type Output = Num;
    fn shr(self, other: u32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Num {
    type Output = Num;
    fn shr(self, other: u8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Num {
    type Output = Num;
    fn shr(self, other: u16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Num {
    type Output = Num;
    fn shr(self, other: u64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Num {
    type Output = Num;
    fn shr(self, other: usize) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Num {}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct P {
    pub s: Arc<GoCell<Option<String>>>,
}

impl P {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}


impl Default for P {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            s: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for P {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.s.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl T {
    pub fn get(&self, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{} {}{}", format!("{}", (*self.n.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v })))))
    }

    pub fn many(&self, xs: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
        return (
            { let __tmp_x = (({ let __len = (*xs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = ((*self.n.clone().lock().unwrap().as_ref().unwrap()) as i64); __tmp_x + __tmp_y },
            Arc::new(GoCell::new(None))
        );
    }

    pub fn set(&mut self, n: Arc<GoCell<Option<i64>>>) {
        { let new_val = n.lock().unwrap().as_ref().unwrap().clone(); *self.n.lock().unwrap() = Some(new_val); };
    }

    pub fn none(&self) {
        println!("{} {}", format!("{}", "none".to_string()), format!("{}", (*self.n.lock().unwrap().as_ref().unwrap())));
    }

    pub fn self_(&self, o: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> {
        Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*o.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))), ..Default::default() })))
    }

    pub fn boom(&self, m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) {
        { let __map_key = "x".to_string(); let __map_value = Arc::new(GoCell::new(Some(1))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }

    pub fn weird(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>, c: GoChannel<Arc<GoCell<Option<T>>>>) -> Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Box::new(strings::reader::ReaderPtr(strings::new_reader(Arc::new(GoCell::new(Some("weird".to_string())))).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>)))
    }
}

impl Gen__float64 {
    pub fn val(&self, p: Arc<GoCell<Option<f64>>>) -> f64 {
        return (*self.v.lock().unwrap().as_ref().unwrap());
    }
}

impl Gen__string {
    pub fn val(&self, p: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.v.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl Num {
    pub fn add(&self, m: Arc<GoCell<Option<Num>>>) -> Arc<GoCell<Option<Num>>> {
        return Arc::new(GoCell::new(Some(Num(Arc::new(GoCell::new(Some(({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } + { let __named_value = (*{ let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value }))))))));
    }
}

impl P {
    pub fn str(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "P".to_string(), (*self.s.clone().lock().unwrap().as_ref().unwrap())))));
    }

    pub fn cat(&self, q: Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", (*self.s.clone().lock().unwrap().as_ref().unwrap()), (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).s.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()))));
    }

    pub fn two(&self, q: Arc<GoCell<Option<P>>>) -> (Arc<GoCell<Option<String>>>, i64) {
        return (
            { let __arg_value = Arc::new(GoCell::new(Some(format!("{}{}", (*self.s.clone().lock().unwrap().as_ref().unwrap()), (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).s.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())))); __arg_value },
            2
        );
    }
}

impl Emb {
    pub fn boom(&self, m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.boom(m)
    }

    pub fn get(&self, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.get(a, b)
    }

    pub fn many(&self, xs: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.many(xs)
    }

    pub fn none(&self) {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.none()
    }

    pub fn self_(&self, o: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.self_(o)
    }

    pub fn set(&mut self, n: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.set(n)
    }

    pub fn weird(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>, c: GoChannel<Arc<GoCell<Option<T>>>>) -> Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.weird(f, c)
    }
}

pub fn as___p__string(m: Arc<GoCell<Option<reflect_Method>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>> {
    let (mut f, _) = ({
        let val = (*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() {
                (typed_val.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>)), false)
        }
    });
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    return Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value }));
}

pub fn as___p__int(m: Arc<GoCell<Option<reflect_Method>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> i64 + Send + Sync>>>> {
    let (mut f, _) = ({
        let val = (*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> i64 + Send + Sync>>>>>() {
                (typed_val.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> i64 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> i64 + Send + Sync>>)), false)
        }
    });
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    return Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value }));
}

pub fn as2___p___p__string(m: Arc<GoCell<Option<reflect_Method>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(({
        let val = (*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "func(main.P, main.P) string")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "func(main.P, main.P) string")
        }
    }))))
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
            println!("{} {} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "panics:".to_string()), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "done".to_string()));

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

pub fn method(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, name: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<reflect_Method>>> {
    let (mut m, mut ok) = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
            Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        );
        __result
    };
    if !ok {
        std::panic::panic_any(Box::new(format!("{}{}", "no method ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);
    }
    return { let __owned = m.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn call(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, name: Arc<GoCell<Option<String>>>, args: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>> {
    let mut args = Arc::new(GoCell::new((*args.lock().unwrap()).clone()));
    let mut r#in = Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])));
    { let __range_holder = args.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for a in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = r#in.clone(); let __append_value = (*Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<reflect_Value> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *r#in.lock().unwrap() = __slice_header; };
    } }
    let mut out: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = (*(*method(go_any_handle_copy(&v), Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call(r#in.clone()).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for r in __range_values.iter() {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = out.clone(); let __append_value = { let __any_holder = r.interface().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }; let mut __appended: Vec<Box<dyn Any + Send + Sync>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Arc::new(GoCell::new(Some(__appended))) })); *out.lock().unwrap() = __slice_header; };
    } }
    return out.clone();
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut t = Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(5))), ..Default::default() })));
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call get".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("x".to_string()) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call many".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Many".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new(2i64) as Box<dyn Any + Send + Sync>, Box::new(3i64) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call slice".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", {
            let __recv = {
                let __seq = { let __seq_holder = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Many".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call_slice(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                __seq[(0) as usize].clone()
            };
            let __result = __recv.int();
            __result
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call set".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        call(Arc::new(GoCell::new(Some(Box::new(t_closure_clone.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Set".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(9i64) as Box<dyn Any + Send + Sync>]))));
        println!("{}", format!("{}", (*{ let __field = (*t_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call none".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("None".to_string()))), Arc::new(GoCell::new(None)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call through pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(t_closure_clone.clone().clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Self".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(T { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call boom".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Boom".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(Arc::new(GoCell::new(None::<BTreeMap<String, Arc<GoCell<Option<i64>>>>>))) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("call generic".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut p = Arc::new(GoCell::new(Some(2.5)));
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(Gen__float64 { v: Arc::new(GoCell::new(Some(1.5))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Val".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(p.clone().clone()) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call promoted".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(Emb { t: t_closure_clone.clone().clone(), extra: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Get".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(7i64) as Box<dyn Any + Send + Sync>, Box::new("e".to_string()) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("call weird".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut b, _) = io::read_all(({
        let __seq_operand_0 = call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Weird".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<T>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>, Box::new(GoChannel::<Arc<GoCell<Option<T>>>>::new().clone()) as Box<dyn Any + Send + Sync>]))));
        let __idx = (0) as usize;
        let __seq_holder = __seq_operand_0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<Box<dyn io::r#mod::Reader + Send + Sync>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "io.Reader")).clone()
    }).clone());
let mut b = { let __slice_header = GoSliceHeader::go_slice_header(&b); Arc::new(GoCell::new(__slice_header)) };
        println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((b.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("call num".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(Num(Arc::new(GoCell::new(Some(3 as i64))))) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Add".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(Num(Arc::new(GoCell::new(Some(4 as i64))))) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("call library".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Truncate".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))))) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("call buffer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(bytes::new_buffer_string(Arc::new(GoCell::new(Some("abc".to_string())))).clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Len".to_string()))), Arc::new(GoCell::new(None)))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("nil receiver".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some({ let __boxed = Box::new(Arc::new(GoCell::new(None::<T>))) as Box<dyn Any + Send + Sync>; go_register_any_type_with_elem::<Arc<GoCell<Option<T>>>>("pointer", true, "struct", true); __boxed }))), Arc::new(GoCell::new(Some("Get".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("x".to_string()) as Box<dyn Any + Send + Sync>]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("too few".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call(());
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("wrong receiver".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("types".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __range_values = vec![
    Box::new({ let __element = (*t.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new(t_closure_clone.clone().clone()) as Box<dyn Any + Send + Sync>,
    Box::new(Emb { t: t_closure_clone.clone().clone(), extra: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync>,
    Box::new(Num(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync>,
    Box::new(Gen__string { v: Arc::new(GoCell::new(Some("s".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>,
]; for v in __range_values.into_iter() {
        let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        { let __f_holder = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).methods();
            __result
        }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Method>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<reflect_Method>>>| -> bool {
        let mut m = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        print!("{} {} {} {} {}\n", format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", { let __type_name = match ((*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface()).lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", (*(*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap())), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).is_nil()));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Method>>>) -> bool + Send + Sync>)))) };
        if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    } }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("generic assertion".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __f_holder = as___p__string(method(
            Arc::new(GoCell::new(Some(Box::new(P { s: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(Some("Str".to_string())))
        )); let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })))) }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("generic assertion of two".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __f_holder = as2___p___p__string(method(
            Arc::new(GoCell::new(Some(Box::new(P { s: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(Some("Cat".to_string())))
        )); let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(
            Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }))),
            Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("c".to_string()))), ..Default::default() })))
        ) }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("generic miss".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __nil_result = (*as___p__int(method(
            Arc::new(GoCell::new(Some(Box::new(P { s: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(Some("Str".to_string())))
        )).lock().unwrap()).is_none(); __nil_result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("into a variable".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<P>>>) -> (Arc<GoCell<Option<String>>>, i64) + Send + Sync>>>> = Arc::new(GoCell::new(None));
        {
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                { let __go_arg = { let __selector_holder = (*method(
    Arc::new(GoCell::new(Some(Box::new(P { s: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync>))),
    Arc::new(GoCell::new(Some("Two".to_string())))
).lock().unwrap().as_ref().unwrap()).func.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg },
            );
            __result
        };
        let (mut __go_mv_1_0, mut __go_mv_1_1) = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<P>>>, Arc<GoCell<Option<P>>>) -> (Arc<GoCell<Option<String>>>, i64) + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("q".to_string()))), ..Default::default() }))),
                Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("r".to_string()))), ..Default::default() })))
            )
        };
println!("{} {}", format!("{}", { let __v = (*__go_mv_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_1_1));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("into a field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut h: Arc<GoCell<Option<Holder>>> = Arc::new(GoCell::new(Some(Default::default())));
        {
            let __recv = {
                let __recv = {
                    let __recv = { let __reflect_target = h.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.Holder".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("F".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("func(main.T, main.T) main.T".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                    __result
                };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                { let __go_arg = { let __selector_holder = (*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Self".to_string())))).lock().unwrap().as_ref().unwrap()).func.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg },
            );
            __result
        };
        println!("{}", format!("{}", (*{
            let __f_holder = (*h.lock().unwrap().as_ref().unwrap()).f.clone();
            let __f: Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))),
                Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(2))), ..Default::default() }))),
            )
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("convert to a named type".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut g = ({ let val = {
            let __recv = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).convert(reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Getter>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
let mut g = Arc::new(GoCell::new(GoFuncValue::go_func_value(&g)));
        println!("{}", format!("{}", (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<T>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = g.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(8))), ..Default::default() }))),
                Arc::new(GoCell::new(Some(1))),
                Arc::new(GoCell::new(Some("n".to_string())))
            )
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("into any".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));
        {
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                { let __go_arg = { let __selector_holder = (*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("None".to_string())))).lock().unwrap().as_ref().unwrap()).func.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg },
            );
            __result
        };
        {
        let (mut f, mut ok) = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync>>>>>() {
                (typed_val.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync>>)), false)
        }
    });
let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));;
        if ok {
            {
                let __f: Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
                (__f)(
                    Arc::new(GoCell::new(Some(T { n: Arc::new(GoCell::new(Some(77))), ..Default::default() })))
                )
            };;
        }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("map of functions".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<reflect_Value>>>>::from([]))));
        let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
let m_closure_clone = m.clone(); { let __f_holder = {
    let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.P".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("s".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).methods();
    __result
}; let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Method>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<reflect_Method>>>| -> bool {
        let mut x = { let __owned = __rf_param_2_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __map_key = { let __selector_holder = (*x.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __map_value = Arc::new(GoCell::new((*x.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().map(|__go_field| __go_field.clone()))); (*m_closure_clone.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Method>>>) -> bool + Send + Sync>)))) };
if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
        println!("{} {}", format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __seq = { let __seq_holder = { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"Str".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| Default::default()) }.call(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("same pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut a, mut b) = ({ let __tuple_value = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).pointer(); __tuple_value }, { let __tuple_value = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Get".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).pointer(); __tuple_value });
        println!("{} {} {}", format!("{}", { let __tmp_x = a; let __tmp_y = b; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = a; let __tmp_y = 0 as usize; __tmp_x != __tmp_y }), format!("{}", {
            let __tmp_x = a;
            let __tmp_y = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("None".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).pointer();
            __tmp_x != __tmp_y
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("interface method".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut m = {
            let __recv = reflect::type_for::<Box<dyn io::r#mod::Reader + Send + Sync>>();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(0))),
            );
            __result
        };
        println!("{} {}", format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).is_valid()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut anon = Arc::new(GoCell::new(Some(AnonymousStruct1 { p: Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("anon".to_string()))), ..Default::default() }))) })));
    let anon_closure_clone = anon.clone(); r#try(
        Arc::new(GoCell::new(Some("anonymous struct".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = anon_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Str".to_string()))), Arc::new(GoCell::new(None)))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let anon_closure_clone = anon.clone(); r#try(
        Arc::new(GoCell::new(Some("anonymous struct asserted".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*({
        let __f_holder = { let val = (*(*method(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = anon_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value }))), Arc::new(GoCell::new(Some("Str".to_string())))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).interface().clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<AnonymousStruct1>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<AnonymousStruct1>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0);
            __f_result
        })(Arc::new(GoCell::new(Some({ let __arg_holder = anon_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))
    }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    type local = AnonymousStruct1;
    r#try(
        Arc::new(GoCell::new(Some("local type".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format_any_variadic(&call(Arc::new(GoCell::new(Some(Box::new(local { p: Arc::new(GoCell::new(Some(P { s: Arc::new(GoCell::new(Some("loc".to_string()))), ..Default::default() }))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some("Str".to_string()))), Arc::new(GoCell::new(None)))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("made".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f = reflect::make_func({ let __go_arg = { let __selector_holder = (*method(
    Arc::new(GoCell::new(Some(Box::new(P { s: Arc::new(GoCell::new(Some(String::new()))) }) as Box<dyn Any + Send + Sync>))),
    Arc::new(GoCell::new(Some("Str".to_string())))
).lock().unwrap().as_ref().unwrap()).r#type.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        let mut a = Arc::new(GoCell::new((*a.lock().unwrap()).clone()));
        Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
        println!("{}", format!("{}", { let __seq = { let __seq_holder = (*f.lock().unwrap().as_ref().unwrap()).call(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub p: Arc<GoCell<Option<P>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.p.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            p: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn cat(&self, q: Arc<GoCell<Option<P>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.p.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cat(q)
    }

    pub fn str(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.p.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.str()
    }

    pub fn two(&self, q: Arc<GoCell<Option<P>>>) -> (Arc<GoCell<Option<String>>>, i64) {
        // Forward to embedded type's method
        let embedded = self.p.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.two(q)
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(P::default())));
        Self {
            p: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.p.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl GoValueClone for T {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Gen__float64 {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Gen__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Emb {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for P {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
