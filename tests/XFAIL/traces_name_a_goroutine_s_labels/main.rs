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
use std::thread;

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub fn header() -> Arc<GoCell<Option<String>>> {
    let (mut first, _, _) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((debug::stack().lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value }))), Arc::new(GoCell::new(Some("\n".to_string()))));
    let (_, mut state, _) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("[".to_string()))));
    return { let __owned = state.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn r#in(what: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); let f_thread = f.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let done_defer_captured = done_thread.clone(); __defer_stack.push(Box::new(move || {
        done_defer_captured.close();
    }));;
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;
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
    println!("{} {}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "done".to_string()));
}

pub fn labeled(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, labels: Arc<GoCell<Option<Vec<String>>>>) {
    let mut labels = Arc::new(GoCell::new((*labels.lock().unwrap()).clone()));
    let f_closure_clone = f.clone(); pprof::r#do(context::background(), pprof::labels(labels.clone()), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>) -> () + Send + Sync>))));
}

pub fn crash() {
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut done = GoChannel::<bool>::new();
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        std::panic::panic_any(Box::new("labeled".to_string()) as Box<dyn Any + Send + Sync>);;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        done.recv().unwrap_or_default();
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["request".to_string(), "/index.html".to_string(), "user name".to_string(), "x".to_string()]))));
}

fn main() {
    go_install_panic_exit();
    ::context::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_race::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::iter::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        crash();
    }
    println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["b".to_string(), "2".to_string(), "a".to_string(), "1".to_string()]))));
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["a.b/c_D9".to_string(), "".to_string(), "".to_string(), "empty".to_string()]))));
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["sp ace".to_string(), String::from_utf8_lossy(&[0x71u8, 0x22u8, 0x5cu8, 0xau8, 0xdu8, 0x9u8, 0x1u8, 0x7eu8, 0x7fu8, 0xc3u8, 0xa9u8, 0xe2u8, 0x80u8, 0xaeu8, 0xefu8, 0xbfu8, 0xbdu8, 0xf0u8, 0x9fu8, 0x98u8, 0x80u8, 0xffu8, 0xe2u8, 0x82u8]).into_owned().to_string(), "-".to_string(), "\u{e9}".to_string()]))));
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        r#in(
            Arc::new(GoCell::new(Some("a goroutine".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
        labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["inner".to_string(), "1".to_string()]))));
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
        r#in(
            Arc::new(GoCell::new(Some("its own".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        pprof::set_goroutine_labels(context::background());
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let (mut next, mut stop) = iter::pull::<String>(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                header()
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
let mut next = { let __generic_fn = (*next.lock().unwrap()).clone(); Arc::new(GoCell::new(__generic_fn.map(|__f| Arc::new(move || { let __results = (__f)(); let __r0 = Arc::new(GoCell::new(__results.0.lock().unwrap().as_ref().map(|__go_value| __go_value.clone()))); let __r1 = __results.1; (__r0, __r1) }) as Arc<dyn Fn() -> (Arc<GoCell<Option<String>>>, bool) + Send + Sync>))) };
let mut stop = Arc::new(GoCell::new(GoFuncValue::go_func_value(&stop)));
        let (mut __go_mv_1_0, mut __go_mv_1_1) = {
            let __f: Arc<dyn Fn() -> (Arc<GoCell<Option<String>>>, bool) + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
println!("{} {}", format!("{}", { let __v = (*__go_mv_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_1_1));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = stop.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["outer".to_string(), "yes".to_string()]))));
    println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    labeled(Arc::new(GoCell::new(Some(Arc::new(move || {
        for settings in &vec!["tracebacklabels=0".to_string(), "tracebacklabels=1".to_string(), "panicnil=1".to_string(), "tracebacklabels=1".to_string()] {
        os::setenv("GODEBUG".to_string(), (*settings).clone());
        println!("{} {}", format!("{}", settings), format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }
        os::unsetenv("GODEBUG".to_string());
        println!("{}", format!("{}", (*header().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))), Arc::new(GoCell::new(Some(vec!["set".to_string(), "while running".to_string()]))));
    for settings in &vec!["".to_string(), "tracebacklabels=0".to_string(), "tracebacklabels=1".to_string()] {
        let mut command = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("crash".to_string(),));
        { let new_val = { let __append_target = os::environ().clone(); let __append_value = format!("{}{}", "GODEBUG=".to_string(), settings); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; (*command.lock().unwrap().as_mut().unwrap()).env = new_val; };
        let (mut out, mut err) = { let __recv = command.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.combined_output(); __result };
        let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
        let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        let settings_closure_clone = settings.clone(); { let __f_holder = strings::lines(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut line = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        {
        let (mut state, mut ok) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("goroutine ".to_string()))));;
        if ok {
            { let (__tmp_0, __tmp_1, __tmp_2) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_holder = state.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("[".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *state.lock().unwrap() = __moved_tmp_1; };;
            print!("{}{}{}", format!("{}", settings_closure_clone), format!("{}", ": ".to_string()), format!("{}", { let __v = (*state.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
            return false;;
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))) };
        if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
        println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    }
}