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
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct2>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<holds>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Az>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Num>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_p::r#mod::Inner>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<holds>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<inner>() {
        format!("{}", v)
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
    if let Some(v) = left.downcast_ref::<AnonymousStruct2>() { return right.downcast_ref::<AnonymousStruct2>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Num>>>>() { return right.downcast_ref::<Arc<GoCell<Option<Num>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<holds>>>>() { return right.downcast_ref::<Arc<GoCell<Option<holds>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Az>() { return right.downcast_ref::<Az>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<Num>() { return right.downcast_ref::<Num>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<example_p::r#mod::Inner>() { return right.downcast_ref::<example_p::r#mod::Inner>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<holds>() { return right.downcast_ref::<holds>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<inner>() { return right.downcast_ref::<inner>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(__go_eq) = go_registered_any_eq(left, right) { return __go_eq; }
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
    if let Some(v) = value.downcast_ref::<AnonymousStruct2>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Num>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<holds>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Az>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Fn_>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Num>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<example_p::r#mod::Inner>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<holds>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<inner>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<AnonymousStruct2>() { return "struct { p.Inner }" }
    if val.is::<Arc<GoCell<Option<Num>>>>() { return "*main.Num" }
    if val.is::<Arc<GoCell<Option<holds>>>>() { return "*main.holds" }
    if val.is::<Az>() { return "main.Az" }
    if val.is::<Fn_>() { return "main.Fn" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<Num>() { return "main.Num" }
    if val.is::<example_p::r#mod::Inner>() { return "p.Inner" }
    if val.is::<holds>() { return "main.holds" }
    if val.is::<inner>() { return "main.inner" }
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

pub trait adder: std::fmt::Display + Any {
    fn __go_clone_box_adder(&self) -> Box<dyn adder + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_eq_adder(&self, other: &(dyn adder + Send + Sync)) -> bool;
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn adder + Send + Sync> {
    fn clone(&self) -> Self {
        adder::__go_clone_box_adder(self.as_ref())
    }
}

#[derive(Clone)]
pub struct GoadderInterfaceKey(pub Arc<GoCell<Option<Box<dyn adder + Send + Sync>>>>);

impl GoadderInterfaceKey {
    pub fn new(value: Arc<GoCell<Option<Box<dyn adder + Send + Sync>>>>) -> Self { GoadderInterfaceKey(value) }
    pub fn value(&self) -> Arc<GoCell<Option<Box<dyn adder + Send + Sync>>>> { self.0.clone() }
    fn addr(&self) -> usize { Arc::as_ptr(&self.0) as usize }
    fn identity(&self) -> (u64, String) {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() {
            None => (0, String::new()),
            Some(__v) => {
                let mut __hasher = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&__v.as_ref().__go_as_any().type_id(), &mut __hasher);
                (std::hash::Hasher::finish(&__hasher), __v.as_ref().__go_key_text())
            }
        }
    }
}
impl PartialEq for GoadderInterfaceKey {
    fn eq(&self, other: &Self) -> bool {
        let __left_guard = self.0.lock().unwrap();
        let __right_guard = other.0.lock().unwrap();
        match (__left_guard.as_ref(), __right_guard.as_ref()) {
            (None, None) => true,
            (Some(__left), Some(__right)) => __left.as_ref().__go_eq_adder(__right.as_ref()),
            _ => false,
        }
    }
}
impl Eq for GoadderInterfaceKey {}
impl PartialOrd for GoadderInterfaceKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(std::cmp::Ord::cmp(self, other)) }
}
impl Ord for GoadderInterfaceKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other { return std::cmp::Ordering::Equal; }
        match self.identity().cmp(&other.identity()) {
            std::cmp::Ordering::Equal => self.addr().cmp(&other.addr()),
            ordering => ordering,
        }
    }
}
impl std::fmt::Debug for GoadderInterfaceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let __value = self.0.lock().unwrap().as_ref().map(|__v| format!("{}", __v)).unwrap_or_default();
        write!(f, "{}", __value)
    }
}
impl std::fmt::Display for GoadderInterfaceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let __value = self.0.lock().unwrap().as_ref().map(|__v| format!("{}", __v)).unwrap_or_default();
        write!(f, "{}", __value)
    }
}

#[derive(Clone)]
pub struct adderAsAnonymousInterface1(pub Box<dyn adder + Send + Sync>);

impl std::fmt::Display for adderAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for adderAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn adder + Send + Sync>>()) {
            return (*self.0).__go_eq_adder(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn add(&self, _arg0: Arc<GoCell<Option<i64>>>, _arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (*self.0).add(_arg0, _arg1)
    }
}

#[derive(Debug, Clone, Default)]
pub struct reader(pub Arc<GoCell<Option<strings::reader::Reader>>>);

impl Display for reader {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Debug, Clone, Default)]
pub struct inner(pub Arc<GoCell<Option<example_p::r#mod::Inner>>>);

impl Display for inner {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone)]
pub struct holds {
    pub inner: Arc<GoCell<Option<example_p::r#mod::Inner>>>,
}

impl holds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.inner.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            inner: __go_clone_0_0,
        }
    }
}


impl Default for holds {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            inner: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for holds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.inner.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct blank {
    pub __blank_0_0: Arc<GoCell<Option<i64>>>,
    pub a: Arc<GoCell<Option<i64>>>,
}

impl blank {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.__blank_0_0.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            __blank_0_0: __go_clone_0_0,
            a: __go_clone_1_0,
        }
    }
}


impl Default for blank {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            __blank_0_0: __go_default_0_0,
            a: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for blank {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.__blank_0_0.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for blank {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait A: std::fmt::Display + Any {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool;
    fn alpha(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn A + Send + Sync> {
    fn clone(&self) -> Self {
        A::__go_clone_box_a(self.as_ref())
    }
}

pub trait Z: std::fmt::Display + Any {
    fn __go_clone_box_z(&self) -> Box<dyn Z + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_z(&self, other: &(dyn Z + Send + Sync)) -> bool;
    fn zeta(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Z + Send + Sync> {
    fn clone(&self) -> Self {
        Z::__go_clone_box_z(self.as_ref())
    }
}

pub trait AZ: std::fmt::Display + Any {
    fn __go_clone_box_a_z(&self) -> Box<dyn AZ + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_eq_a_z(&self, other: &(dyn AZ + Send + Sync)) -> bool;
    fn alpha(&self) -> Arc<GoCell<Option<String>>>;
    fn zeta(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AZ + Send + Sync> {
    fn clone(&self) -> Self {
        AZ::__go_clone_box_a_z(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AZAsA(pub Box<dyn AZ + Send + Sync>);

impl std::fmt::Display for AZAsA {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl A for AZAsA {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AZ + Send + Sync>>()) {
            return (*self.0).__go_eq_a_z(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to A from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_a(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).alpha()
    }
}

#[derive(Clone)]
pub struct AZAsZ(pub Box<dyn AZ + Send + Sync>);

impl std::fmt::Display for AZAsZ {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Z for AZAsZ {
    fn __go_clone_box_z(&self) -> Box<dyn Z + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Z + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_z(&self, other: &(dyn Z + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AZ + Send + Sync>>()) {
            return (*self.0).__go_eq_a_z(__other.as_ref());
        }
        if Z::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Z from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_z(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).zeta()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Az {
}

impl Az {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for Az {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for Az {
    fn eq(&self, other: &Self) -> bool {
        true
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


pub type Fn_ = Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>;

#[derive(Clone)]
pub struct Fn_AsAnonymousInterface3(pub Fn_);

impl std::fmt::Display for Fn_AsAnonymousInterface3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Fn_AsAnonymousInterface3>")
    }
}

impl AnonymousInterface3 for Fn_AsAnonymousInterface3 {
    fn call(&self) -> i64 {
        Fn_Methods::call(&self.0)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone())
    }
    fn __go_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }
    fn __go_eq_anonymous_interface3(&self, _other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        false
    }
}


#[derive(Clone)]
pub struct Promoted {
    pub inner: Arc<GoCell<Option<example_p::r#mod::Inner>>>,
}

impl Promoted {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.inner.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            inner: __go_clone_0_0,
        }
    }
}


impl Default for Promoted {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            inner: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Promoted {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.inner.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn inc(&mut self);
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

pub trait AnonymousInterface3: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool;
    fn call(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface3 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface3::__go_clone_box_anonymous_interface3(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Az {
    pub fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("alpha".to_string())))
    }

    pub fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("zeta".to_string())))
    }
}

impl A for Az {
    fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        Az::alpha(self)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new(self.clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Az>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct AzPtr(pub Arc<GoCell<Option<Az>>>);

impl std::fmt::Display for AzPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl A for AzPtr {
    fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Az = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Az };
        let __recv = unsafe { &*__recv_ptr };
        Az::alpha(__recv)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new(self.clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AzPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AZ for Az {
    fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        Az::alpha(self)
    }
    fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        Az::zeta(self)
    }
    fn __go_clone_box_a_z(&self) -> Box<dyn AZ + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AZ + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_a_z(&self, other: &(dyn AZ + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Az>() {
            self == __other
        } else {
            false
        }
    }
}

impl AZ for AzPtr {
    fn alpha(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Az = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Az };
        let __recv = unsafe { &*__recv_ptr };
        Az::alpha(__recv)
    }
    fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Az = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Az };
        let __recv = unsafe { &*__recv_ptr };
        Az::zeta(__recv)
    }
    fn __go_clone_box_a_z(&self) -> Box<dyn AZ + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AZ + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_a_z(&self, other: &(dyn AZ + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AzPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Z for Az {
    fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        Az::zeta(self)
    }
    fn __go_clone_box_z(&self) -> Box<dyn Z + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Z + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_z(&self, other: &(dyn Z + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Az>() {
            self == __other
        } else {
            false
        }
    }
}

impl Z for AzPtr {
    fn zeta(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Az = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Az };
        let __recv = unsafe { &*__recv_ptr };
        Az::zeta(__recv)
    }
    fn __go_clone_box_z(&self) -> Box<dyn Z + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Z + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_z(&self, other: &(dyn Z + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AzPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Num {
    pub fn add(&self, mut m: Arc<GoCell<Option<i64>>>, more: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut more = Arc::new(GoCell::new((*more.lock().unwrap()).clone()));
        { let __range_holder = more.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = m.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
        return (
            { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y },
            { let __return_value_1 = { let __err_source = { let __field = io::EOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; __return_value_1 }
        );
    }

    pub fn inc(&mut self) {
        { let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + 1 as i64); }
    }
}

impl AnonymousInterface1 for Num {
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        Num::add(self, __arg0, __arg1)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Num>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct NumPtr(pub Arc<GoCell<Option<Num>>>);

impl std::fmt::Display for NumPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for NumPtr {
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *const Num = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Num };
        let __recv = unsafe { &*__recv_ptr };
        Num::add(__recv, __arg0, __arg1)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<NumPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for Num {
    fn inc(&mut self) {
        Num::inc(self)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Num>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for NumPtr {
    fn inc(&mut self) {
        let __recv_ptr: *mut Num = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Num };
        let __recv = unsafe { &mut *__recv_ptr };
        Num::inc(__recv)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<NumPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl adder for Num {
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        Num::add(self, __arg0, __arg1)
    }
    fn __go_clone_box_adder(&self) -> Box<dyn adder + Send + Sync> {
        Box::new(self.clone()) as Box<dyn adder + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_adder(&self, other: &(dyn adder + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Num>() {
            self == __other
        } else {
            false
        }
    }
}

impl adder for NumPtr {
    fn add(&self, __arg0: Arc<GoCell<Option<i64>>>, __arg1: Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *const Num = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Num };
        let __recv = unsafe { &*__recv_ptr };
        Num::add(__recv, __arg0, __arg1)
    }
    fn __go_clone_box_adder(&self) -> Box<dyn adder + Send + Sync> {
        Box::new(self.clone()) as Box<dyn adder + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_adder(&self, other: &(dyn adder + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<NumPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub trait Fn_Methods {
    fn call(&self) -> i64;
}

impl Fn_Methods for Fn_ {
    fn call(&self) -> i64 {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }
    }
}

impl Promoted {
}

impl holds {
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        print!("{}{}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ":".to_string()));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", " panic: ".to_string())); let __print_is_string_0 = true; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); let __print_is_string_1 = { let __print_holder = r.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });;
        }
    }
        println!();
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

pub fn fields(t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " ".to_string()), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).pkg_path().lock().unwrap().as_ref().unwrap())), format!("{}", ":".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_field(); __range_len }) as i64) {
        let mut f = (*t.lock().unwrap().as_ref().unwrap()).field(Arc::new(GoCell::new(Some(i))));
        print!(" {}/{}/{}", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).pkg_path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*f.lock().unwrap().as_ref().unwrap()).is_exported()));
    }
    println!();
}

pub fn embed(ts: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<reflect_Value>>> {
    let mut ts = Arc::new(GoCell::new((*ts.lock().unwrap()).clone()));
    let mut fs: Arc<GoCell<Option<Vec<reflect_StructField>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = ts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for x in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        let (mut t, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<reflect_Type>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<reflect_Type>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<reflect_Type>)), false)
        }
    });
        if !ok {
        { let new_val = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *t.lock().unwrap() = __moved_val; };
    }
        let mut name = (*t.lock().unwrap().as_ref().unwrap()).name();
        if {
            let __tmp_x = (*(*t.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap()).clone();
            let __tmp_y = reflect::POINTER;
            __tmp_x == __tmp_y
        } {
        { let new_val = {
            let __recv = (*t.lock().unwrap().as_ref().unwrap()).elem();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).name();
            __result
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *name.lock().unwrap() = __moved_val; };
    }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = fs.clone(); let __append_value = reflect_StructField { name: Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), r#type: t.clone(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }; let mut __appended: Vec<reflect_StructField> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *fs.lock().unwrap() = __slice_header; };
    } }
    let mut v = {
        let __recv = reflect::new(reflect::struct_of(fs.clone()));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    { let __range_holder = ts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for (__range_index, x) in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }).enumerate() {
        let i = __range_index as i64;
        {
        let (_, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<reflect_Type>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<reflect_Type>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<reflect_Type>)), false)
        }
    });;
        if !ok {
            {
                let __recv = (*v.lock().unwrap().as_ref().unwrap()).field(i);
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                    Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))),
                );
                __result
            };;
        }
    }
    } }
    return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn has___a(v: Arc<GoCell<Option<reflect_Value>>>) {
    let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn A + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn A + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn A + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn A + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn A + Send + Sync>>)), false)
        }
    });
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", "/".to_string()), format!("{}", {
        let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn A + Send + Sync>>(),
        );
        __result
    }));
}

pub fn has___z(v: Arc<GoCell<Option<reflect_Value>>>) {
    let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Z + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Z + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn Z + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Z + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Z + Send + Sync>>)), false)
        }
    });
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", "/".to_string()), format!("{}", {
        let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn Z + Send + Sync>>(),
        );
        __result
    }));
}

pub fn has___a_z(v: Arc<GoCell<Option<reflect_Value>>>) {
    let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AZ + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AZ + Send + Sync>>)), false)
        }
    });
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", "/".to_string()), format!("{}", {
        let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn AZ + Send + Sync>>(),
        );
        __result
    }));
}

pub fn has___anonymous_interface2(v: Arc<GoCell<Option<reflect_Value>>>) {
    let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn AnonymousInterface2 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        }
    });
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", "/".to_string()), format!("{}", {
        let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
            reflect::type_for::<Box<dyn AnonymousInterface2 + Send + Sync>>(),
        );
        __result
    }));
}

fn main() {
    go_install_panic_exit();
    ::example_p::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    fields(reflect::type_for::<strings::reader::Reader>());
    fields(reflect::type_for::<reader>());
    fields(reflect::type_for::<example_p::r#mod::Inner>());
    fields(reflect::type_for::<inner>());
    fields(reflect::type_for::<holds>());
    fields(reflect::type_for::<blank>());
    fields(Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))));
    fields(reflect::type_for::</* unknown struct */>());
    println!("{} {} {}", format!("{}", {
        let __recv = reflect::type_for::<inner>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).convertible_to(
            reflect::type_for::<example_p::r#mod::Inner>(),
        );
        __result
    }), format!("{}", {
        let __tmp_x = (*reflect::type_for::<AnonymousStruct1>().lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = (*Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))).lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", {
        let __recv = reflect::type_for::<AnonymousStruct1>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).convertible_to(
            Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))),
        );
        __result
    }));
    r#try(
        Arc::new(GoCell::new(Some("same text".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = example_p::local().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<AnonymousStruct1>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "struct{a int}")).__go_value_clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "struct{a int}")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut sec = reflect::type_for::<Box<dyn example_p::r#mod::Secret + Send + Sync>>();
    { let __range_values = vec![
    { go_register_any_runtime_type::<example_p::r#mod::Inner>("p.Inner", |__value| { let __typed = __value.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_p::r#mod::Inner>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(example_p::r#mod::Inner { ..Default::default() }) as Box<dyn Any + Send + Sync> },
    { go_register_any_runtime_type::<holds>("main.holds", |__value| { let __typed = __value.downcast_ref::<holds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<holds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<holds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<holds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(holds { inner: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync> },
    { go_register_any_runtime_type::<Arc<GoCell<Option<holds>>>>("*main.holds", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<holds>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<holds>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new({
        let __owner = Arc::new(GoCell::new(Some(holds { ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().inner.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    }.clone()) as Box<dyn Any + Send + Sync> },
    { go_register_any_runtime_type::<inner>("main.inner", |__value| { let __typed = __value.downcast_ref::<inner>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<inner>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<inner>().expect("registered interface equality type mismatch"); __right.downcast_ref::<inner>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(inner::default()) as Box<dyn Any + Send + Sync> },
    Box::new(AnonymousStruct2 { ..AnonymousStruct2::default() }) as Box<dyn Any + Send + Sync>,
]; for x in __range_values.into_iter() {
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", {
            let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
                sec.clone(),
            );
            __result
        }), format!("{}", example_p::is(Arc::new(GoCell::new(Some(go_any_clone(x.as_ref())))))));
    } }
    println!();
    r#try(
        Arc::new(GoCell::new(Some("sorted".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn A + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn Z + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
        has___a(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        has___z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        has___a_z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("unsorted".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn Z + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }, { let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn A + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
        has___a(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        has___z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        has___a_z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        let _ = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("twice".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Az>("main.Az", |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Az>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Az>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Az {  }) as Box<dyn Any + Send + Sync> }, { let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn A + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
        has___a_z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", (*{
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.alpha();
            __result
        }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.zeta();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("arguments".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut n = Arc::new(GoCell::new(Some(Num(Arc::new(GoCell::new(Some(3 as i64)))))));
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ let __arg_value = { go_register_any_runtime_type::<Num>("main.Num", |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Num>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Num>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync> }; __arg_value }]))));
        let mut x = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone();
        print!("{}{}{}", format!("{}", " ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.add(Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(vec![2, 3])))); __result }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
        let mut f = ({ let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some(10))), Arc::new(GoCell::new(Some(vec![20]))))
        }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap())));
        has___anonymous_interface2(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("pointer method value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut n = Arc::new(GoCell::new(Some(Num(Arc::new(GoCell::new(Some(3 as i64)))))));
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Arc<GoCell<Option<Num>>>>("*main.Num", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Num>>>>().expect("registered interface formatter type mismatch"); if __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(__typed)) } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Num>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Num>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Num>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync> }]))));
        {
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn AnonymousInterface2 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.inc();
            __result
        };
        let mut f = ({ let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method_by_name("Inc".to_string());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        { let __go_print_arg_1 = (*v.lock().unwrap().as_ref().unwrap()).num_method(); let __go_print_value = print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_1)); __go_print_value };
        let mut g = ({ let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(2);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
let mut g = Arc::new(GoCell::new(GoFuncValue::go_func_value(&g)));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = g.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some(100))), Arc::new(GoCell::new(None)))
        }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("function".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        42
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>]))));
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", {
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Fn_>() {
                Arc::new(GoCell::new(Some(Box::new(Fn_AsAnonymousInterface3(typed_val.clone())) as Box<dyn AnonymousInterface3 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.call();
            __result
        }), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                (),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", ({
        let __f_holder = { let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|| {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)();
            __f_result
        })()
    })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("stub's value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = reflect::type_for::<Box<dyn A + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
        let mut f = ({ let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
        print!("{}", format!("{}", " made".to_string()));
        {
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("pointer to made".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Az>("main.Az", |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Az>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Az>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Az {  }) as Box<dyn Any + Send + Sync> }]))));
        has___a_z((*v.lock().unwrap().as_ref().unwrap()).addr());
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).addr();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
            __result
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("nested".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut r#in = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Az>("main.Az", |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Az>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Az>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Az {  }) as Box<dyn Any + Send + Sync> }]))));
        let mut t = reflect::struct_of(Arc::new(GoCell::new(Some({ let __arg_value = vec![reflect_StructField { name: Arc::new(GoCell::new(Some("In".to_string()))), r#type: (*r#in.lock().unwrap().as_ref().unwrap()).r#type(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }]; __arg_value }))));
        let mut v = {
            let __recv = reflect::new(t.clone());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        };
        has___a_z(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        print!("{}{}{}", format!("{}", " ".to_string()), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", (*{
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Az>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<AzPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Az>>>>() {
                Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.zeta();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("two interfaces alike".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut a, mut b) = ({ let __tuple_value = {
    let __recv = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Num>("main.Num", |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Num>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Num>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Num(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> }]))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
    __result
}.clone(); __tuple_value }, { let __tuple_value = {
    let __recv = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Num>("main.Num", |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Num>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Num>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Num(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> }]))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
    __result
}.clone(); __tuple_value });
        
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", go_any_eq(&a, &b)), format!("{}", { let __left_value = { let __holder = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn adder + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = ({
        let val = b.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn adder + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_adder(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn adder + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = ({
        let val = {
            let __recv = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Num>("main.Num", |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Num>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Num>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Num>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Num(Arc::new(GoCell::new(Some(2 as i64))))) as Box<dyn Any + Send + Sync> }]))));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn adder + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_adder(__right), _ => false }; __eq }));
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GoadderInterfaceKey, Arc<GoCell<Option<i64>>>>::from([(GoadderInterfaceKey::new(({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone()), Arc::new(GoCell::new(Some(1i64))))]))));
        { let __map_holder = m.clone(); let __key = GoadderInterfaceKey::new(({
        let val = b.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Num>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<NumPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn adder + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Num>>>>() {
                Arc::new(GoCell::new(Some(Box::new(NumPtr(typed_val.clone())) as Box<dyn adder + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone()); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("embedded from another package".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<example_p::r#mod::Inner>("p.Inner", |__value| { let __typed = __value.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_p::r#mod::Inner>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_p::r#mod::Inner>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(example_p::r#mod::Inner { ..Default::default() }) as Box<dyn Any + Send + Sync> }]))));
        print!("{}", format!("{}", " fine".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("promoted from another package".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        embed(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = reflect::type_for::<Promoted>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("switch".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
    let _ts_subject = {
        let __recv = embed(Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Az>("main.Az", |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Az>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Az>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Az>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Az {  }) as Box<dyn Any + Send + Sync> }]))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()).is_some() {
        let x: Arc<GoCell<Option<fmt_Stringer>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()) { Arc::new(GoCell::new(Some(typed_val.clone()))) } else { Arc::new(GoCell::new(None)) };
        std::mem::drop(_ts_guard);
        print!("{}", format!("{}", " stringer".to_string()));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Az>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<AzPtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Az>>>>()).is_some() {
        let x: Arc<GoCell<Option<Box<dyn AZ + Send + Sync>>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Az>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<AzPtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AZ + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Az>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(AzPtr(typed_val.clone())) as Box<dyn AZ + Send + Sync>)))
        } else {
            panic!("type switch interface case condition matched no concrete implementor")
        };
        std::mem::drop(_ts_guard);
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.alpha(); __result }.lock().unwrap().as_ref().unwrap())));;
    }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub inner: Arc<GoCell<Option<example_p::r#mod::Inner>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.inner.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            inner: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            inner: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.inner.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl GoValueClone for holds {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for blank {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Az {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Promoted {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
