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
use std::thread;

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub(crate) static atStart: std::sync::LazyLock<std::sync::Arc<GoCell<Option<usize>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static headAtStart: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static children: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static addresses: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *atStart.lock().unwrap() = Some(0);
    *headAtStart.lock().unwrap() = Some(String::new());
    *children.lock().unwrap() = Some(Vec::nil());
    *addresses.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *atStart.lock().unwrap() = Some(go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d());
    *headAtStart.lock().unwrap() = Some((*head().lock().unwrap().as_ref().unwrap()).clone());
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(14);
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locks inside".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("unlocks inside".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::unlock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locks after".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("unlocks after".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::unlock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locks again after".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { runtime::lock_o_s_thread() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locks and unlocks after".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        pull(
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        runtime::lock_o_s_thread();
        runtime::unlock_o_s_thread();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locks inside and returns".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let (mut next, _) = iter::pull::<i64>(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        runtime::lock_o_s_thread();
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
        {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{}", format!("{}", "goes on".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("resumes on another locked thread".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        runtime::lock_o_s_thread();
        let (mut next, _) = iter::pull::<i64>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(2)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
        {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        let mut done = GoChannel::<bool>::new();
        let done_thread = done.clone(); let next_thread = next.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        runtime::lock_o_s_thread();;
        {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;
        done_thread.close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        done.recv().unwrap_or_default();
        println!("{}", format!("{}", "goes on".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("panics".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        runtime::lock_o_s_thread();
        std::panic::panic_any(Box::new("locked".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("main leaves its thread".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        runtime::lock_o_s_thread();
        let mut id = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d();
        for _ in 0..((4) as i64) {
        let id_thread = id.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((20 as i64 * time::MILLISECOND) as i64))))))));;
        if { let __tmp_x = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); let __tmp_y = id_thread; __tmp_x == __tmp_y } {
        println!("{}", format!("{}", "on main's thread".to_string()));
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((60 as i64 * time::MILLISECOND) as i64))))))));;
        println!("{}", format!("{}", "the others go on".to_string()));;
        os::exit(3);;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        runtime::goexit();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("main leaves its thread to nothing".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        runtime::lock_o_s_thread();
        runtime::goexit();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("locked in init".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut stop = busy(Arc::new(GoCell::new(Some(8))));
let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
        let mut moved = Arc::new(GoCell::new(Some(false)));
        for _ in 0..((200) as i64) {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::MICROSECOND) as i64))))))));
        { let new_val = { let __v = (*moved.lock().unwrap().as_ref().unwrap()).clone(); __v } || { let __tmp_x = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); let __tmp_y = (*atStart.lock().unwrap().as_ref().unwrap()); __tmp_x != __tmp_y }; *moved.lock().unwrap() = Some(new_val); };
    }
        let mut seen = {
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        { let __go_print_arg_1 = head(); let __go_print_value = println!("{} {} {} {} {}", format!("{}", "main moved:".to_string()), format!("{}", { let __v = (*moved.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "shared:".to_string()), format!("{}", { let __map = { let __map_holder = seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&(*atStart.lock().unwrap().as_ref().unwrap()))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("goexit in init".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("panics in init".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || { nothing() }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *children.lock().unwrap() = Some(__go_slice);
    }
    *addresses.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("0x[0-9a-f]+".to_string())))));
}


pub fn head() -> Arc<GoCell<Option<String>>> {
    let (mut first, _, _) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((debug::stack().lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value }))), Arc::new(GoCell::new(Some("\n".to_string()))));
    let (_, mut state, _) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("[".to_string()))));
    return Arc::new(GoCell::new(Some(format!("{}{}", "[".to_string(), { let __v = (*state.lock().unwrap().as_ref().unwrap()).clone(); __v }))));
}

pub fn busy(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync>>>> {
    let mut stop: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync>>>> = Arc::new(GoCell::new(None));

    let mut wait = WaitGroup::new();let mut mu = GoMutex::new();let mut done = GoChannel::<bool>::new();let mut seen = Arc::new(GoCell::new(Some(BTreeMap::<usize, Arc<GoCell<Option<bool>>>>::from([]))));
    for _ in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        let done_closure_clone = done.clone(); let mu_closure_clone = mu.clone(); let seen_closure_clone = seen.clone(); wait.go(
            Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        loop {
        {
    let __go_select_channel_0 = done_closure_clone.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            return;
        }
        break;
    }
    }
        let mut id = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d();
        { let __mutex = mu_closure_clone.clone(); __mutex.lock(); }
        { let __map_key = id; let __map_value = Arc::new(GoCell::new(Some(true))); (*seen_closure_clone.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        mu_closure_clone.unlock();
        runtime::gosched();
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
    let done_closure_clone = done.clone(); let seen_closure_clone = seen.clone(); let wait_closure_clone = wait.clone(); return Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> {
        done_closure_clone.close();
        wait_closure_clone.wait();
        return seen_closure_clone.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync>)));
}

pub fn stays_on_its_thread() -> i64 {
    let mut moved: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut stop = busy(Arc::new(GoCell::new(Some(8))));
    let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
    type result = AnonymousStruct2;
    let mut results = GoChannel::<result>::new();
    for i in 0..((4) as i64) {
        let i_thread = i.clone(); let results_thread = results.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        runtime::lock_o_s_thread();;
        let mut r = Arc::new(GoCell::new(Some(result { id: Arc::new(GoCell::new(Some(go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d()))), ..Default::default() })));;
        let (mut there, mut back) = (GoChannel::<i64>::new(), GoChannel::<i64>::new());;
        let back_thread = back.clone(); let there_thread = there.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        for n in there_thread.clone() {
        { let __send_chan = &back_thread; let __send_value = n; __send_chan.send(__send_value); }
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });;
        let mut mu = GoMutex::new();;
        for n in 0..((100) as i64) {
        { let _switch_val = { let __tmp_x = ({ let __tmp_x = n; let __tmp_y = i_thread; __tmp_x + __tmp_y }); let __tmp_y = 5; __tmp_x % __tmp_y };
    if _switch_val == (0) {
            time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::MICROSECOND) as i64))))))));
        } else if _switch_val == (1) {
            { let __send_chan = &there; let __send_value = n; __send_chan.send(__send_value); }
            back.recv().unwrap_or_default();
        } else if _switch_val == (2) {
            runtime::gosched();
        } else if _switch_val == (3) {
            { let __mutex = mu.clone(); __mutex.lock(); }
            let mu_thread = mu.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        mu_thread.unlock();
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
            { let __mutex = mu.clone(); __mutex.lock(); }
            mu.unlock();
        } else if _switch_val == (4) {
            {
    let __go_select_channel_0 = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MICROSECOND as i64)))))))).clone();
    let __go_select_channel_1 = back.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            break;
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
        }
    }
        if { let __tmp_x = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); let __tmp_y = (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).id.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x != __tmp_y } {
        { let __target = (*r.lock().unwrap().as_ref().unwrap()).moved.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    };
        there.close();;
        { let __send_chan = &results_thread; let __send_value = r.lock().unwrap().as_ref().unwrap().__go_value_clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    for _ in 0..((4) as i64) {
        { let __rhs = (*(results.recv().unwrap_or_default()).moved.lock().unwrap().as_ref().unwrap()); let mut guard = moved.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    return { let __v = (*moved.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn stays_on_its_thread_among_few() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_1 = runtime::g_o_m_a_x_p_r_o_c_s(0);
    let __go_call_arg_1_defer_captured = __go_call_arg_1.clone(); __defer_stack.push(Box::new(move || {
        runtime::g_o_m_a_x_p_r_o_c_s(__go_call_arg_1_defer_captured);
    }));
        for n in vec![1i64, 2i64, 4i64].iter().copied() {
        runtime::g_o_m_a_x_p_r_o_c_s(n.clone());
        let mut moved = Arc::new(GoCell::new(Some(0i64)));
        for _ in 0..((20) as i64) {
        { let __rhs = stays_on_its_thread(); let mut guard = moved.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
        println!("{} {} {} {}", format!("{}", "moved".to_string()), format!("{}", { let __v = (*moved.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "times with".to_string()), format!("{}", n));
    }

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

pub fn shares_its_thread_with_none() {
    let mut stop = busy(Arc::new(GoCell::new(Some(8))));
    let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
    let mut ids = GoChannel::<usize>::new();
    let mut hold = GoChannel::<bool>::new();
    for _ in 0..((4) as i64) {
        let hold_thread = hold.clone(); let ids_thread = ids.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        runtime::lock_o_s_thread();;
        for _ in 0..((200) as i64) {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::MICROSECOND) as i64))))))));
    };
        { let __send_chan = &ids_thread; let __send_value = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); __send_chan.send(__send_value); };
        hold_thread.recv().unwrap_or_default();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    let mut mine = Arc::new(GoCell::new(Some(BTreeMap::<usize, Arc<GoCell<Option<bool>>>>::from([]))));
    for _ in 0..((4) as i64) {
        { let __map_key = ids.recv().unwrap_or_default(); let __map_value = Arc::new(GoCell::new(Some(true))); (*mine.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    { let __func_value = GoFuncValue::go_func_value(&(busy(Arc::new(GoCell::new(Some(20)))))); *stop.lock().unwrap() = __func_value; };
    time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((20 as i64 * time::MILLISECOND) as i64))))))));
    let mut shared = Arc::new(GoCell::new(Some(0i64)));
    for (id, _) in { let __range_holder = {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        if { let __map = { let __map_holder = mine.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&id)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) } {
        { let mut guard = shared.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    hold.close();
    println!("{} {} {} {}", format!("{}", "locked threads:".to_string()), format!("{}", ({ let __len = (*mine.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", "shared:".to_string()), format!("{}", { let __v = (*shared.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn leaves_no_thread() {
    let mut left = GoChannel::<usize>::new();
    for i in 0..((20) as i64) {
        let i_thread = i.clone(); let left_thread = left.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
runtime::lock_o_s_thread();;
        let left_defer_captured = left_thread.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __send_chan = &left_defer_captured; let __send_value = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); __send_chan.send(__send_value); }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));;
        if { let __tmp_x = { let __tmp_x = i_thread; let __tmp_y = 2; __tmp_x % __tmp_y }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        runtime::goexit();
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
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    let mut ids = Arc::new(GoCell::new(Some(BTreeMap::<usize, Arc<GoCell<Option<bool>>>>::from([]))));
    for _ in 0..((20) as i64) {
        { let __map_key = left.recv().unwrap_or_default(); let __map_value = Arc::new(GoCell::new(Some(true))); (*ids.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", "threads left locked:".to_string()), format!("{}", ({ let __len = (*ids.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((50 as i64 * time::MILLISECOND) as i64))))))));
    let mut stop = busy(Arc::new(GoCell::new(Some(20))));
    let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
    time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((50 as i64 * time::MILLISECOND) as i64))))))));
    let mut again = Arc::new(GoCell::new(Some(0i64)));
    for (id, _) in { let __range_holder = {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<usize, Arc<GoCell<Option<bool>>>>>>> + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        if { let __map = { let __map_holder = ids.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&id)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) } && false {
        { let mut guard = again.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    println!("{} {}", format!("{}", "used again:".to_string()), format!("{}", { let __v = (*again.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn leaves_nothing_to_new_threads() {
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let done_defer_captured = done_thread.clone(); __defer_stack.push(Box::new(move || {
        done_defer_captured.close();
    }));;
        runtime::lock_o_s_thread();;
        go2rust_tests_xfail_locked_goroutines_stay_put_threads::set_name(Arc::new(GoCell::new(Some("only this one".to_string()))));;
        let mut wait = WaitGroup::new();;
        let mut wrong = GoChannel::<String>::new_buffered(64 as usize);;
        for _ in 0..((64) as i64) {
        let wrong_closure_clone = wrong.clone(); wait.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        runtime::lock_o_s_thread();
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MILLISECOND as i64))))))));
        if { let __tmp_x = (*go2rust_tests_xfail_locked_goroutines_stay_put_threads::name().lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "only this one".to_string(); __tmp_x == __tmp_y } {
        { let __send_chan = &wrong_closure_clone; let __send_value = "took the name".to_string(); __send_chan.send(__send_value); }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    };
        wait.wait();;
        println!("{} {}", format!("{}", "threads with its name:".to_string()), format!("{}", wrong.len()));;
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
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
}

pub fn counts() {
    println!("{} {}", format!("{}", "unlocked".to_string()), format!("{}", (*head().lock().unwrap().as_ref().unwrap())));
    runtime::unlock_o_s_thread();
    runtime::lock_o_s_thread();
    println!("{} {}", format!("{}", "locked".to_string()), format!("{}", (*head().lock().unwrap().as_ref().unwrap())));
    runtime::lock_o_s_thread();
    runtime::unlock_o_s_thread();
    println!("{} {}", format!("{}", "locked twice and unlocked".to_string()), format!("{}", (*head().lock().unwrap().as_ref().unwrap())));
    let (mut next, mut stop) = iter::pull::<String>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>| {
        let mut id = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d();
        while {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                head()
            )
        } {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MICROSECOND as i64))))))));
        if { let __tmp_x = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); let __tmp_y = id; __tmp_x != __tmp_y } {
        println!("{}", format!("{}", "the sequence moved".to_string()));
    }
    }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = Arc::new(GoCell::new(__results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()))); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (Arc<GoCell<Option<String>>>, bool) + Send + Sync>))) };
    let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
    for _ in 0..((3) as i64) {
        let (mut text, _) = {
            let __f: Arc<dyn Fn() -> (Arc<GoCell<Option<String>>>, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", "in a sequence".to_string()), format!("{}", { let __v = (*text.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{} {}", format!("{}", "after it".to_string()), format!("{}", (*head().lock().unwrap().as_ref().unwrap())));
    let mut done = GoChannel::<String>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = (*head().lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{} {}", format!("{}", "a goroutine it started".to_string()), format!("{}", done.recv().unwrap_or_default()));
    runtime::unlock_o_s_thread();
    println!("{} {}", format!("{}", "unlocked again".to_string()), format!("{}", (*head().lock().unwrap().as_ref().unwrap())));
}

pub fn one_at_a_time() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_2 = runtime::g_o_m_a_x_p_r_o_c_s(1);
    let __go_call_arg_2_defer_captured = __go_call_arg_2.clone(); __defer_stack.push(Box::new(move || {
        runtime::g_o_m_a_x_p_r_o_c_s(__go_call_arg_2_defer_captured);
    }));
        let mut total = Arc::new(GoCell::new(Some(0i64)));
        let mut turn = Arc::new(GoCell::new(Some(vec![GoChannel::<bool>::new(), GoChannel::<bool>::new(), GoChannel::<bool>::new()])));
        let mut done = GoChannel::<bool>::new();
        { let __range_holder = turn.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, mine) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        let done_thread = done.clone(); let i_thread = i.clone(); let mine_thread = mine.clone(); let mut total_thread = total.clone(); let turn_thread = turn.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        if { let __tmp_x = i_thread; let __tmp_y = 1; __tmp_x != __tmp_y } {
        runtime::lock_o_s_thread();
    };
        for _ in 0..((2000) as i64) {
        mine_thread.recv().unwrap_or_default();
        { let __rhs = i_thread; let mut guard = total_thread.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let __send_chan = &{ let __channel = { let __seq = { let __seq_holder = turn_thread.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __tmp_x = i_thread; let __tmp_y = 1; __tmp_x + __tmp_y }) as i64); let __tmp_y = (({ let __len = (*turn_thread.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); i64::wrapping_rem(__tmp_x, __tmp_y) }) as usize].clone() }.clone(); __channel }; let __send_value = true; __send_chan.send(__send_value); }
    };
        if { let __tmp_x = i_thread; let __tmp_y = 0; __tmp_x == __tmp_y } {
        mine_thread.recv().unwrap_or_default();
    };
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    } }
        { let __send_chan = &{ let __channel = { let __seq = { let __seq_holder = turn.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.clone(); __channel }; let __send_value = true; __send_chan.send(__send_value); }
        { let __range_holder = turn.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for _ in __range_values.iter() {
        done.recv().unwrap_or_default();
    } }
        println!("{} {}", format!("{}", "in turns".to_string()), format!("{}", { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }));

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

pub fn pull(before: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, inside: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, between: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>) {
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = before.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    let inside_closure_clone = inside.clone(); let (mut next, _) = iter::pull::<i64>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = inside_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
    let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = __results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()).unwrap_or_default(); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (i64, bool) + Send + Sync>))) };
    {
        let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = between.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    for _ in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        {
            let __f: Arc<dyn Fn() -> (i64, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }
    println!("{}", format!("{}", "goes on".to_string()));
}

pub fn nothing() {
}

pub fn child(name: Arc<GoCell<Option<String>>>) {
    let (mut exe, mut err) = os::executable();
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
    let mut c = exec::command({ let __arg_holder = exe.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, (name.clone(),));
    let mut out: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));let mut errs: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let __tmp_0 = out.clone();
        let __tmp_1 = errs.clone();
        *(*c.lock().unwrap().as_ref().unwrap()).stdout.lock().unwrap() = __tmp_0.lock().unwrap().take();
        *(*c.lock().unwrap().as_ref().unwrap()).stderr.lock().unwrap() = __tmp_1.lock().unwrap().take();
    };
    { let __rhs_holder = { let __recv = c.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.run(); __result }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    print!("{}: {}\n{}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
    let mut __rf_done_22: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = strings::lines({ let __recv = { let __global_ptr = (*addresses.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(
        { let __recv = errs.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result },
        Arc::new(GoCell::new(Some("0x?".to_string()))),
    ); __result }); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_22_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut line = { let __owned = __rf_param_22_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        if { let __tmp_x = (*strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "".to_string(); __tmp_x == __tmp_y } {
        return false;
    }
        print!("{}{}", format!("{}", "  ".to_string()), format!("{}", { let __v = (*line.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_22.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    let mut __rf_done_23: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = strings::lines({ let __recv = errs.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_23_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut line = { let __owned = __rf_param_23_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("goroutine 1 [running".to_string())))) {
        print!("{}{}", format!("{}", "  ".to_string()), format!("{}", { let __v = (*line.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_23.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
}

fn __go_init_0() {
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x == __tmp_y } {
        return;
    }
    { let _switch_val = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    if _switch_val == ("locked in init".to_string()) {
            runtime::lock_o_s_thread();
        } else if _switch_val == ("goexit in init".to_string()) {
            std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((20 as i64 * time::MILLISECOND) as i64))))))));;
        println!("{}", format!("{}", "the others go on".to_string()));;
        os::exit(4);;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
            runtime::goexit();
        } else if _switch_val == ("panics in init".to_string()) {
            std::panic::panic_any(Box::new("in init".to_string()) as Box<dyn Any + Send + Sync>);
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::go2rust_tests_xfail_locked_goroutines_stay_put_threads::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_race::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::iter::__go_init_all();
    ::math_bits::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        { let __range_holder = children.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            __tmp_x == __tmp_y
        } {
        { let __f_holder = c.run.clone(); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
    } }
        return;
    }
    { let __go_print_arg_2 = Arc::new(GoCell::new(Some(go2rust_tests_xfail_locked_goroutines_stay_put_threads::is_main() || { let __tmp_x = go2rust_tests_xfail_locked_goroutines_stay_put_threads::i_d(); let __tmp_y = (*atStart.lock().unwrap().as_ref().unwrap()); __tmp_x != __tmp_y }))); let __go_print_value = println!("{} {} {}", format!("{}", "at start".to_string()), format!("{}", { let __v = (*headAtStart.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    counts();
    println!("{} {} {}", format!("{}", "moved".to_string()), format!("{}", stays_on_its_thread()), format!("{}", "times".to_string()));
    stays_on_its_thread_among_few();
    shares_its_thread_with_none();
    leaves_no_thread();
    leaves_nothing_to_new_threads();
    one_at_a_time();
    { let __range_holder = children.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        child(Arc::new(GoCell::new(Some({ let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))));
    } }
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub run: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.run.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            run: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            run: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub id: Arc<GoCell<Option<usize>>>,
    pub moved: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.id.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.moved.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            id: __go_clone_0_0,
            moved: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            id: __go_default_0_0,
            moved: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.moved.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
        self::__go_init_0();
    });
}
