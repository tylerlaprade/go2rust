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
use std::sync::{Arc};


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

pub(crate) static builds: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static buildTablesOnce: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *builds.lock().unwrap() = Some(0);
    *buildTablesOnce.lock().unwrap() = Some((*sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || { build_tables() }) as Arc<dyn Fn() -> () + Send + Sync>)))).lock().unwrap().as_ref().unwrap()).clone());
}


pub fn build_tables() {
    { let mut guard = builds.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    println!("{} {}", format!("{}", "building tables, build".to_string()), format!("{}", { let __v = (*builds.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn load_config() -> Arc<GoCell<Option<String>>> {
    println!("{}", format!("{}", "loading config".to_string()));
    Arc::new(GoCell::new(Some("debug=true".to_string())))
}

pub fn parse_port() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    println!("{}", format!("{}", "parsing port".to_string()));
    strconv::atoi(Arc::new(GoCell::new(Some("8080".to_string()))))
}

pub fn parse_bad() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    println!("{}", format!("{}", "parsing bad".to_string()));
    strconv::atoi(Arc::new(GoCell::new(Some("eighty".to_string()))))
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = buildTablesOnce.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = buildTablesOnce.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {}", format!("{}", "builds:".to_string()), format!("{}", { let __v = (*builds.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut config = __sync__once_value__string(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> { load_config() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>))));
    let mut config = Arc::new(GoCell::new(GoFuncValue::go_func_value(&config)));
    println!("{} {}", format!("{}", (*{
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = config.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = config.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.lock().unwrap().as_ref().unwrap())));
    let mut port = __sync__once_values__int__error(Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) { parse_port() }) as Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>))));
    let mut port = Arc::new(GoCell::new(GoFuncValue::go_func_value(&port)));
    let (mut p, mut err) = {
        let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = port.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {}", format!("{}", p), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let (mut p2, mut err2) = {
        let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = port.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {}", format!("{}", p2), format!("{}", { let __text = match err2.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut bad = __sync__once_values__int__error(Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) { parse_bad() }) as Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>))));
    let mut bad = Arc::new(GoCell::new(GoFuncValue::go_func_value(&bad)));
    {
        let (_, mut err) = {
            let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = bad.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
        }
    }
    {
        let (_, mut err) = {
            let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = bad.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
        }
    }
    let mut again = sync::once_func(Arc::new(GoCell::new(Some(Arc::new(move || { build_tables() }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut again = Arc::new(GoCell::new(GoFuncValue::go_func_value(&again)));
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = again.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = again.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {}", format!("{}", "builds:".to_string()), format!("{}", { let __v = (*builds.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn __sync__once_value__string(f: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>> {
    let mut once = GoOnce::new();let mut valid: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));let mut p: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));let mut result: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
    let mut f_closure_clone = f.clone(); let mut p_closure_clone = p.clone(); let mut result_closure_clone = result.clone(); let mut valid_closure_clone = valid.clone(); let mut g = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f_closure_clone = f_closure_clone.clone();
        let mut p_closure_clone = p_closure_clone.clone();
        let mut result_closure_clone = result_closure_clone.clone();
        let mut valid_closure_clone = valid_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut p_defer_captured = p_closure_clone.clone(); let valid_defer_captured = valid_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut p_defer_captured = p_defer_captured.clone();
        if let Some(__shared) = go_any_store(&p_defer_captured, go_recover().clone()) { p_defer_captured = __shared; };
        if !{ let __v = (*valid_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        std::panic::panic_any({ let __any_holder = p_defer_captured.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let new_val = {
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *result_closure_clone.lock().unwrap() = __moved_val; };
        *f_closure_clone.lock().unwrap() = None;
        { let new_val = true; *valid_closure_clone.lock().unwrap() = Some(new_val); };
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)));
    let g_closure_clone = g.clone(); let once_closure_clone = once.clone(); let p_closure_clone = p.clone(); let result_closure_clone = result.clone(); let valid_closure_clone = valid.clone(); return Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        { let __once = once_closure_clone.clone(); __once.r#do({ let __once_func = (*g_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); move || __once_func() }) };
        if !{ let __v = (*valid_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        std::panic::panic_any({ let __any_holder = p_closure_clone.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });
    }
        return { let __owned = result_closure_clone.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)));
}

pub fn __sync__once_values__int__error(f: Arc<GoCell<Option<Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>> {
    let mut once = GoOnce::new();let mut valid: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));let mut p: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));let mut r1: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));let mut r2: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
    let mut f_closure_clone = f.clone(); let mut p_closure_clone = p.clone(); let mut r1_closure_clone = r1.clone(); let mut r2_closure_clone = r2.clone(); let mut valid_closure_clone = valid.clone(); let mut g = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f_closure_clone = f_closure_clone.clone();
        let mut p_closure_clone = p_closure_clone.clone();
        let mut r1_closure_clone = r1_closure_clone.clone();
        let mut r2_closure_clone = r2_closure_clone.clone();
        let mut valid_closure_clone = valid_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut p_defer_captured = p_closure_clone.clone(); let valid_defer_captured = valid_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut p_defer_captured = p_defer_captured.clone();
        if let Some(__shared) = go_any_store(&p_defer_captured, go_recover().clone()) { p_defer_captured = __shared; };
        if !{ let __v = (*valid_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        std::panic::panic_any({ let __any_holder = p_defer_captured.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        { let (__tmp_0, __tmp_1) = {
            let __f: Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }; *r1_closure_clone.lock().unwrap() = Some(__tmp_0); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *r2_closure_clone.lock().unwrap() = __moved_tmp_1; };
        *f_closure_clone.lock().unwrap() = None;
        { let new_val = true; *valid_closure_clone.lock().unwrap() = Some(new_val); };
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)));
    let g_closure_clone = g.clone(); let once_closure_clone = once.clone(); let p_closure_clone = p.clone(); let r1_closure_clone = r1.clone(); let r2_closure_clone = r2.clone(); let valid_closure_clone = valid.clone(); return Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        { let __once = once_closure_clone.clone(); __once.r#do({ let __once_func = (*g_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); move || __once_func() }) };
        if !{ let __v = (*valid_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        std::panic::panic_any({ let __any_holder = p_closure_clone.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });
    }
        return ({ let __v = (*r1_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __err_source = r2_closure_clone.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    }) as Arc<dyn Fn() -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>)));
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
