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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub(crate) const SIZE: i64 = 1 << 16;


pub(crate) const POWER: syscall_Signal = syscall_Signal(30 as i64);
pub(crate) const PROCESSOR_TIME: syscall_Signal = syscall_Signal(24 as i64);


pub(crate) static closed_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static both: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<os_Signal>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static others: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<os_Signal>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static told: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static done_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct2>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *closed_1.lock().unwrap() = Some(Vec::nil());
    *both.lock().unwrap() = Some(Vec::nil());
    *others.lock().unwrap() = Some(Vec::nil());
    *told.lock().unwrap() = Some(Vec::nil());
    *done_1.lock().unwrap() = Some(Vec::nil());
    {
        let mut __go_slice = Vec::<os_Signal>::with_capacity(2);
        __go_slice.push({ let __arg = syscall::S_I_G_S_E_G_V; __arg.into() });
        __go_slice.push({ let __arg = syscall::S_I_G_B_U_S; __arg.into() });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *both.lock().unwrap() = Some(__go_slice);
    }
    *others.lock().unwrap() = Some((*{ let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> (Arc<GoCell<Option<Vec<os_Signal>>>>) {
    let mut all: Arc<GoCell<Option<Vec<os_Signal>>>> = Arc::new(GoCell::new(None));

        let mut s = Arc::new(GoCell::new(Some(syscall_Signal(1 as i64))));
    while { let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = syscall_Signal(65 as i64); __tmp_x < __tmp_y } {
        if {
            let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_y = syscall::S_I_G_C_H_L_D;
            __tmp_x != __tmp_y
        } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = all.clone(); let __append_value = { let __arg = s.clone(); let __arg_guard = __arg.lock().unwrap(); __arg_guard.as_ref().map(|__v| (*__v).clone().into()).unwrap_or_else(os_Signal::default) }; let mut __appended: Vec<os_Signal> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *all.lock().unwrap() = __slice_header; };
    }
        { let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + 1 as i64); }
    }
        all.clone()
    }) as Arc<dyn Fn() -> (Arc<GoCell<Option<Vec<os_Signal>>>>) + Send + Sync>))); let __f: Arc<dyn Fn() -> (Arc<GoCell<Option<Vec<os_Signal>>>>) + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.lock().unwrap().as_ref().unwrap()).clone());
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(10);
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("nothing".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("notify".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::notify(c, both.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("notify all".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::notify(c, ());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("ignore".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::ignore(both.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("notify, reset".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::notify(c, ());
        signal::reset(());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("notify, stop".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::notify(c, ());
        signal::stop(c);
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("ignore, notify".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::ignore(both.clone());
        signal::notify(c, both.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("notify, ignore".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::notify(c, both.clone());
        signal::ignore(both.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("ignore all but SIGCHLD".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        signal::ignore(others.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("ignore, reset".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        signal::ignore(both.clone());
        signal::reset(both.clone());
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *told.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<AnonymousStruct2>::with_capacity(7);
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("overflow".to_string()))),
            at_once: Arc::new(GoCell::new(Some(1))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        overflow();
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("fault".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        asked();
        asked();
        fault();
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("nil".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        let mut p: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        println!("{}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("sent SIGSEGV".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        send(Arc::new(GoCell::new(Some(syscall::S_I_G_S_E_G_V))));
        received(c.clone(), Arc::new(GoCell::new(Some(syscall::S_I_G_S_E_G_V))));
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("sent SIGBUS".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>| {
        send(Arc::new(GoCell::new(Some(syscall::S_I_G_B_U_S))));
        received(c.clone(), Arc::new(GoCell::new(Some(syscall::S_I_G_B_U_S))));
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("collections".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        collect();
        println!("{}", format!("{}", "collected".to_string()));
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("a child".to_string()))),
            at_once: Arc::new(GoCell::new(Some(4))),
            r#do: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>| {
        let (mut out, mut err) = {
            let __recv = exec::command("/bin/sh".to_string(), ("-c".to_string(), "kill -SEGV $$; echo survived".to_string()));
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).output();
            __result
        };
let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
        print!("{}{}{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", (*strings::trim_suffix(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", err.lock().unwrap().as_ref().unwrap()); __arg_value }))), Arc::new(GoCell::new(Some(" (core dumped)".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", "\n".to_string()));
    }) as Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *done_1.lock().unwrap() = Some(__go_slice);
    }
}


pub fn deeper(n: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut a: Arc<GoCell<Option<[i64; 64]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 64, _>(|_| 0))));
    { let __idx = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 64; __tmp_x % __tmp_y }) as usize; let __rhs = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*a.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    return {
        let __tmp_x = {
            let __tmp_x = deeper(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))));
            let __tmp_y = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }); let __tmp_y = 64; __tmp_x % __tmp_y }) as usize].clone() };
            __tmp_x + __tmp_y
        };
        let __tmp_y = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 7; __tmp_x * __tmp_y }; let __tmp_y = 64; __tmp_x % __tmp_y }) as usize].clone() };
        __tmp_x + __tmp_y
    };
}

pub fn overflow() {
    debug::set_max_stack(4194304);
    std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        println!("{}", format!("{}", deeper(Arc::new(GoCell::new(Some(0))))));;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    }
}

pub fn fault() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "recovered".to_string()), format!("{}", !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        println!("{}", format!("{}", { let __seq = { let __seq_holder = closed_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(7) as usize].clone() }));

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

pub fn asked() {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_1 = debug::set_panic_on_fault(true);
    let __go_call_arg_1_defer_captured = __go_call_arg_1.clone(); __defer_stack.push(Box::new(move || {
        debug::set_panic_on_fault(__go_call_arg_1_defer_captured);
    }));
        fault();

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

pub fn send(s: Arc<GoCell<Option<syscall_Signal>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        if !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
        println!("{}", format!("{}", "recovered from a sent signal".to_string()));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        debug::set_panic_on_fault(true);
        syscall::kill(syscall::getpid(), { let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
        let mut t = time::now();
    while {
        let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some((200 as i64 * time::MILLISECOND) as i64))));
        __tmp_x < __tmp_y
    } {
    }
        debug::set_panic_on_fault(false);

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

pub fn received(c: GoChannel<os_Signal>, sent: Arc<GoCell<Option<syscall_Signal>>>) {
    let mut n = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = (c.len() as i64); let __tmp_y = 0; __tmp_x > __tmp_y } {
        if { let __tmp_x = c.recv().unwrap_or_default(); let __tmp_y = { let __arg = sent.clone(); let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: os_Signal = __arg_guard.as_ref().map(|__v| (*__v).clone().into()).unwrap_or_else(os_Signal::default); __converted }; __converted }; __tmp_x == __tmp_y } {
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    println!("{} {}", format!("{}", "received".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn collect() {
    let mut stop = GoChannel::<bool>::new();
    for _ in 0..((4) as i64) {
        let stop_thread = stop.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        loop {
        {
    let __go_select_channel_0 = stop_thread.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            return;
        }
        let _ = { let __append_target = Arc::new(GoCell::new(Some(vec![0u8; ({ let __tmp_x = 1000; let __tmp_y = (stop_thread.len() as i64); __tmp_x + __tmp_y }) as usize]))).clone(); let __append_value = 1 as u8; let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) };
        break;
    }
    }
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    for _ in 0..((20) as i64) {
        runtime::g_c();
    }
    stop.close();
}

pub fn unasked() {
    let mut collected = GoChannel::<bool>::new();
    let collected_thread = collected.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        collect();;
        { let __send_chan = &collected_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut sent = Arc::new(GoCell::new(Some(0i64)));
    let mut done_local = Arc::new(GoCell::new(Some(false)));
    while !{ let __v = (*done_local.lock().unwrap().as_ref().unwrap()).clone(); __v } || { let __tmp_x = { let __v = (*sent.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 300; __tmp_x < __tmp_y } {
        syscall::kill(syscall::getpid(), POWER);
        syscall::kill(syscall::getpid(), PROCESSOR_TIME);
        {
            let __recv = exec::command("/bin/kill".to_string(), ("-s".to_string(), "XCPU".to_string(), Arc::new(GoCell::new(Some(format!("{}", format!("{}", syscall::getpid())))))));
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).run();
            __result
        };
        {
    let __go_select_channel_0 = collected.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            { let new_val = true; *done_local.lock().unwrap() = Some(new_val); };
            break;
        }
        break;
    }
    }
        { let mut guard = sent.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    println!("{}", format!("{}", "goes on".to_string()));
}

pub fn crowded() {
    let mut c = GoChannel::<os_Signal>::new_buffered(1000 as usize);
    signal::notify(c, ({ let __go_arg = syscall::S_I_G_S_E_G_V; __go_arg }, POWER, PROCESSOR_TIME));
    let mut finished = GoChannel::<i64>::new();
    for _ in 0..((4) as i64) {
        let finished_thread = finished.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        debug::set_panic_on_fault(true);;
        let mut caught = Arc::new(GoCell::new(Some(0i64)));;
        let mut kept: Arc<GoCell<Option<Vec<Vec<u8>>>>> = Arc::new(GoCell::new(None));;
        for i in 0..((3000) as i64) {
        let mut caught_closure_clone = caught.clone(); let i_closure_clone = i.clone(); let mut kept_closure_clone = kept.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut caught_closure_clone = caught_closure_clone.clone();
        let mut kept_closure_clone = kept_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut caught_defer_captured = caught_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut caught_defer_captured = caught_defer_captured.clone();
        if !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
        { let mut guard = caught_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = (({ let __len = (*kept_closure_clone.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 500; __tmp_x == __tmp_y } {
        { let __slice_header = None; *kept_closure_clone.lock().unwrap() = __slice_header; };
    }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = kept_closure_clone.clone(); let __append_value = (*Arc::new(GoCell::new(Some(vec![0u8; ({ let __tmp_x = 100; let __tmp_y = { let __tmp_x = i_closure_clone; let __tmp_y = 1000; __tmp_x % __tmp_y }; __tmp_x + __tmp_y }) as usize]))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<Vec<u8>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *kept_closure_clone.lock().unwrap() = __slice_header; };
        { let __outer_idx = ({ let __tmp_x = (({ let __len = (*kept_closure_clone.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __idx = (0) as usize; let __rhs = { let __seq = { let __seq_holder = closed_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i_closure_clone) as usize].clone() }; (*kept_closure_clone.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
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
    };
        { let __send_chan = &finished_thread; let __send_value = (*caught.lock().unwrap().as_ref().unwrap()); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    for _ in 0..((300) as i64) {
        syscall::kill(syscall::getpid(), syscall::S_I_G_S_E_G_V);
        syscall::kill(syscall::getpid(), POWER);
        syscall::kill(syscall::getpid(), PROCESSOR_TIME);
        runtime::gosched();
    }
    for _ in 0..((4) as i64) {
        println!("{} {}", format!("{}", "recovered".to_string()), format!("{}", finished.recv().unwrap_or_default()));
    }
    let mut received = Arc::new(GoCell::new(Some(BTreeMap::<os_Signal, Arc<GoCell<Option<bool>>>>::from([]))));
    while { let __tmp_x = (({ let __len = (*received.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 3; __tmp_x < __tmp_y } {
        { let __map_key = c.recv().unwrap_or_default(); let __map_value = Arc::new(GoCell::new(Some(true))); (*received.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{}", format!("{}", "received all three".to_string()));
}

pub fn ignored(when: Arc<GoCell<Option<String>>>) {
    println!("{} {} {}", format!("{}", { let __v = (*when.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", signal::ignored({ let __go_arg = syscall::S_I_G_S_E_G_V; __go_arg })), format!("{}", signal::ignored({ let __go_arg = syscall::S_I_G_B_U_S; __go_arg })));
}

pub fn run(cmd: Arc<GoCell<Option<exec_Cmd>>>) -> Arc<GoCell<Option<String>>> {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut out: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));let mut errs: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
        {
            let __tmp_0 = out.clone();
            let __tmp_1 = errs.clone();
            *(*cmd.lock().unwrap().as_ref().unwrap()).stdout.lock().unwrap() = __tmp_0.lock().unwrap().take();
            *(*cmd.lock().unwrap().as_ref().unwrap()).stderr.lock().unwrap() = __tmp_1.lock().unwrap().take();
        };
        let cmd_closure_clone = cmd.clone(); let mut late = time::after_func(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((20 as i64 * time::SECOND) as i64))))))), Arc::new(GoCell::new(Some(Arc::new(move || {
        (*(*cmd_closure_clone.lock().unwrap().as_ref().unwrap()).process.lock().unwrap().as_mut().unwrap()).kill();
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        let late_defer_captured = late.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = late_defer_captured.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.stop(); __result };
    }));
        let mut end = Arc::new(GoCell::new(Some("exit 0".to_string())));
        {
        let (mut exit, mut ok) = errors::as_type::<exec_ExitError>({ let __recv = cmd.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.run(); __result });;
        if ok {
            { let new_val = strings::trim_suffix({ let __recv = exit.clone(); let __recv_ptr: *mut exec_ExitError = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_ExitError }; let __result = unsafe { &mut *__recv_ptr }.string(); __result }, Arc::new(GoCell::new(Some(" (core dumped)".to_string())))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *end.lock().unwrap() = __moved_val; };;
        }
    }
        let (mut first, mut rest, _) = strings::cut({ let __recv = errs.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }, Arc::new(GoCell::new(Some("\n".to_string()))));
        if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("unexpected fault address".to_string())))) {
        { let (__tmp_0, __tmp_1, __tmp_2) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_holder = rest.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("\n".to_string())))); let __moved_tmp_0 = { let mut __guard = __tmp_0.lock().unwrap(); __guard.take() }; *first.lock().unwrap() = __moved_tmp_0; };
    }
        {
        let __return_value = strings::trim_space(Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*{ let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", "\n".to_string()));
            __s.push_str(&format!("{}", { let __v = (*end.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        }))));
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
            Arc::new(GoCell::new(Some(String::new())))
        }
    }
}

pub fn side_by_side(atOnce: Arc<GoCell<Option<i64>>>, cmds: Arc<GoCell<Option<Vec<Arc<GoCell<Option<exec_Cmd>>>>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    let mut cmds = Arc::new(GoCell::new((*cmds.lock().unwrap()).clone()));
    let mut got = Arc::new(GoCell::new(Some(vec!["".to_string(); (({ let __len = (*cmds.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize])));
    let mut free = GoChannel::<bool>::new_buffered({ let __cap = (({ let __v = (*atOnce.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize) as isize; if __cap < 0 || (__cap as u128) * (std::mem::size_of::<bool>().max(1) as u128) > (1u128 << 48) { panic!("makechan: size out of range") } __cap as usize });
    let mut all = WaitGroup::new();
    { let __range_holder = cmds.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, cmd) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        { let __send_chan = &free; let __send_value = true; __send_chan.send(__send_value); }
        let cmd_closure_clone = cmd.clone(); let free_closure_clone = free.clone(); let got_closure_clone = got.clone(); let i_closure_clone = i.clone(); all.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __idx = (i_closure_clone) as usize; let __rhs = (*run(cmd_closure_clone.clone()).lock().unwrap().as_ref().unwrap()).clone(); (*got_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        free_closure_clone.recv().unwrap_or_default();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    } }
    all.wait();
    return got.clone();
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

    __go_init_all();
    { let (__tmp_0, __tmp_1) = syscall::mmap(-1, 0 as i64, 65536, syscall::P_R_O_T__N_O_N_E, 34); let __moved_tmp_0 = (*__tmp_0.lock().unwrap()).clone(); *closed_1.lock().unwrap() = __moved_tmp_0; };
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 2; __tmp_x == __tmp_y } {
        if {
            let __tmp_x = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            let __tmp_y = "unasked".to_string();
            __tmp_x == __tmp_y
        } {
        unasked();
        return;
    }
        crowded();
        return;
    }
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 3; __tmp_x == __tmp_y } {
        let mut c = GoChannel::<os_Signal>::new_buffered(1000 as usize);
        { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter() {
        let t = &t.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            __tmp_x == __tmp_y
        } {
        { let __f_holder = t.tell.clone(); let __f: Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(c.clone()) };
    }
    } }
        { let __range_holder = done_1.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for d in __range_values.iter() {
        let d = &d.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = d.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() };
            __tmp_x == __tmp_y
        } {
        { let __f_holder = d.r#do.clone(); let __f: Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(c.clone()) };
    }
    } }
        return;
    }
    ignored(Arc::new(GoCell::new(Some("at the start".to_string()))));
    signal::ignore(({ let __go_arg = syscall::S_I_G_S_E_G_V; __go_arg },));
    ignored(Arc::new(GoCell::new(Some("after Ignore".to_string()))));
    signal::reset(({ let __go_arg = syscall::S_I_G_S_E_G_V; __go_arg },));
    ignored(Arc::new(GoCell::new(Some("after Reset".to_string()))));
    signal::notify(GoChannel::<os_Signal>::new_buffered(1 as usize), ({ let __go_arg = syscall::S_I_G_S_E_G_V; __go_arg },));
    ignored(Arc::new(GoCell::new(Some("after Notify".to_string()))));
    signal::reset(());
    let mut reaches = Arc::new(GoCell::new(Some(true)));
    let mut results: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = done_1.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for d in __range_values.iter() {
        let d = &d.__go_value_clone();
        let mut cmds: Arc<GoCell<Option<Vec<Arc<GoCell<Option<exec_Cmd>>>>>>> = Arc::new(GoCell::new(None));
        { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter() {
        let t = &t.__go_value_clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = cmds.clone(); let __append_value = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ({ let __go_arg = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, { let __go_arg = { let __selector_holder = d.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg })); let mut __appended: Vec<Arc<GoCell<Option<exec_Cmd>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *cmds.lock().unwrap() = __slice_header; };
    } }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = results.clone(); let __append_values: Vec<_> = { let __slice_holder = side_by_side(Arc::new(GoCell::new(Some({ let __selector_holder = d.at_once.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), cmds.clone()).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *results.lock().unwrap() = __slice_header; };
    } }
    { let __range_holder = done_1.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, d) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        let d = &d.__go_value_clone();
        { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, t) in __range_values.iter().enumerate() {
        let j = __range_index as i64;
        let t = &t.__go_value_clone();
        let mut got = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = results.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = ({ let __tmp_x = (i as i64); let __tmp_y = (({ let __len = (*told.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x * __tmp_y } as i64); let __tmp_y = (j as i64); __tmp_x + __tmp_y }) as usize].clone() })));
        {
        let (mut name, mut sent) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __selector_holder = d.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("sent ".to_string()))));;
        if sent {
            let mut want = Arc::new(GoCell::new(Some(format!("{}{}", { let __map = { let __map_holder = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("SIGSEGV".to_string(), Arc::new(GoCell::new(Some("SIGSEGV: segmentation violation".to_string())))), ("SIGBUS".to_string(), Arc::new(GoCell::new(Some("SIGBUS: bus error".to_string()))))])))).clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }, "\nexit status 2".to_string()))));;
            if {
                let __go_cond_0 = {
                    let __go_cond_1 = { let __v = (*reaches.lock().unwrap().as_ref().unwrap()).clone(); __v };
                    if __go_cond_1 {
                        let __go_cond_2 = strings::has_suffix(Arc::new(GoCell::new(Some({ let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("notify".to_string()))));
                        __go_cond_2
                    } else {
                        false
                    }
                };
                if __go_cond_0 {
                    true
                } else {
                    let __go_cond_3 = {
                        let __go_cond_4 = { let __v = (*reaches.lock().unwrap().as_ref().unwrap()).clone(); __v };
                        if __go_cond_4 {
                            let __go_cond_5 = { let __tmp_x = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "notify all".to_string(); __tmp_x == __tmp_y };
                            __go_cond_5
                        } else {
                            false
                        }
                    };
                    __go_cond_3
                }
            } {
            { let new_val = "received 1\n\nexit 0".to_string(); *want.lock().unwrap() = Some(new_val); };
        } else if {
            let __go_cond_0 = {
                let __go_cond_1 = { let __v = (*reaches.lock().unwrap().as_ref().unwrap()).clone(); __v };
                if __go_cond_1 {
                    let __go_cond_2 = strings::has_prefix(Arc::new(GoCell::new(Some({ let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("ignore".to_string()))));
                    __go_cond_2
                } else {
                    false
                }
            };
            if __go_cond_0 {
                true
            } else {
                let __go_cond_3 = {
                    let __go_cond_4 = { let __v = (*reaches.lock().unwrap().as_ref().unwrap()).clone(); __v };
                    if __go_cond_4 {
                        let __go_cond_5 = strings::has_suffix(Arc::new(GoCell::new(Some({ let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("ignore".to_string()))));
                        __go_cond_5
                    } else {
                        false
                    }
                };
                __go_cond_3
            }
        } {
            { let new_val = "received 0\n\nexit 0".to_string(); *want.lock().unwrap() = Some(new_val); };
        };
            if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*want.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y } {
        { let new_val = "as Go does".to_string(); *got.lock().unwrap() = Some(new_val); };
    };
        }
    }
        print!("== {} after {}\n{}\n", format!("{}", (*d.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*t.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    } }
    } }
    let mut started = exec::command("/bin/sh".to_string(), ("-c".to_string(), "trap \"\" SEGV BUS; exec \"$0\" nothing \"sent SIGSEGV\"".to_string(), { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    print!("== started with the signals ignored\n{}\n", (*run(started.clone()).lock().unwrap().as_ref().unwrap()));
    if { let __v = (*reaches.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        let mut results = side_by_side(
            Arc::new(GoCell::new(Some(2))),
            Arc::new(GoCell::new(Some({ let __arg_value = vec![exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("crowded".to_string(),)), exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("unasked".to_string(),))]; __arg_value })))
        );
        let mut results = { let __slice_header = GoSliceHeader::go_slice_header(&results); Arc::new(GoCell::new(__slice_header)) };
        {
        let mut got = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = results.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));;
        if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "recovered 3000\nrecovered 3000\nrecovered 3000\nrecovered 3000\nreceived all three\n\nexit 0".to_string(); __tmp_x != __tmp_y } {
            println!("{}", format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
        {
        let mut got = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = results.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() })));;
        if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "goes on\n\nexit 0".to_string(); __tmp_x != __tmp_y } {
            println!("{}", format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
    }
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub tell: Arc<GoCell<Option<Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.tell.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            tell: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            tell: __go_default_1_0,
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


#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub name: Arc<GoCell<Option<String>>>,
    pub at_once: Arc<GoCell<Option<i64>>>,
    pub r#do: Arc<GoCell<Option<Arc<dyn Fn(GoChannel<os_Signal>) -> () + Send + Sync>>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.at_once.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.r#do.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            at_once: __go_clone_1_0,
            r#do: __go_clone_2_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            at_once: __go_default_1_0,
            r#do: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.at_once.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", "<func>");
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
