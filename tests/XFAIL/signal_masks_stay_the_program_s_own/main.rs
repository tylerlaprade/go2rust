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
    if let Some(v) = value.downcast_ref::<syscall_Errno>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<syscall_Errno>() { return "syscall.Errno" }
    std::any::type_name_of_val(val)
}

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub(crate) const EVERY: u64 = !(0 as u64);


pub(crate) const IGNORED_BY_ALL: &'static str = "all but ILL TRAP BUS FPE SEGV SYS PIPE PROF";


#[derive(Debug, Clone)]
pub struct call {
    pub number: Arc<GoCell<Option<usize>>>,
    pub block: Arc<GoCell<Option<usize>>>,
    pub unblock: Arc<GoCell<Option<usize>>>,
    pub set: Arc<GoCell<Option<usize>>>,
}

impl call {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.number.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.block.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_2 = { let __guard = self.unblock.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_3 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            number: __go_clone_0_0,
            block: __go_clone_0_1,
            unblock: __go_clone_0_2,
            set: __go_clone_0_3,
        }
    }
}


impl Default for call {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_2 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_3 = Arc::new(GoCell::new(Some(0)));
        Self {
            number: __go_default_0_0,
            block: __go_default_0_1,
            unblock: __go_default_0_2,
            set: __go_default_0_3,
        }
    }
}

impl std::fmt::Display for call {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.number.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.block.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.unblock.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.set.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


pub(crate) static onLinux: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static signals: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static ignoredAtLaunch: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *onLinux.lock().unwrap() = Some(false);
    *signals.lock().unwrap() = Some(Vec::nil());
    *ignoredAtLaunch.lock().unwrap() = Some(0);
    *onLinux.lock().unwrap() = Some(true);
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(27);
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("HUP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_H_U_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("INT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_N_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("QUIT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_Q_U_I_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ILL".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_L_L))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TRAP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_R_A_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ABRT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_A_B_R_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("BUS".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_B_U_S))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("FPE".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_F_P_E))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("SEGV".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_S_E_G_V))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("SYS".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_S_Y_S))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("PIPE".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_P_I_P_E))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ALRM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_A_L_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TERM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_E_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("URG".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_R_G))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TSTP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_S_T_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("CONT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_C_O_N_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("CHLD".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_C_H_L_D))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TTIN".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_T_I_N))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TTOU".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_T_O_U))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("IO".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_O))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("XCPU".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_X_C_P_U))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("XFSZ".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_X_F_S_Z))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("VTALRM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_V_T_A_L_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("PROF".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_P_R_O_F))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("WINCH".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_W_I_N_C_H))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("USR1".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R1))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("USR2".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R2))), ..Default::default() });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *signals.lock().unwrap() = Some(__go_slice);
    }
    *ignoredAtLaunch.lock().unwrap() = Some({ let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> (u64) {
    let mut mask: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));

        { let __range_holder = signals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        if signal::ignored({ let __go_arg = { let __selector_holder = s.sig.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }) {
        { let __rhs = bit(Arc::new(GoCell::new(Some({ let __selector_holder = s.sig.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))); let mut guard = mask.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() | __rhs); };
    }
    } }
        return { let __v = (*mask.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> (u64) + Send + Sync>))); let __f: Arc<dyn Fn() -> (u64) + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() });
}


pub fn mask_call() -> Arc<GoCell<Option<call>>> {
    if !(*onLinux.lock().unwrap().as_ref().unwrap()) {
            return Arc::new(GoCell::new(Some(call { number: Arc::new(GoCell::new(Some(329 as usize))), block: Arc::new(GoCell::new(Some(1 as usize))), unblock: Arc::new(GoCell::new(Some(2 as usize))), set: Arc::new(GoCell::new(Some(3 as usize))), ..Default::default() })));
        } else if false {
            return Arc::new(GoCell::new(Some(call { number: Arc::new(GoCell::new(Some(135 as usize))), block: Arc::new(GoCell::new(Some(0 as usize))), unblock: Arc::new(GoCell::new(Some(1 as usize))), set: Arc::new(GoCell::new(Some(2 as usize))), ..Default::default() })));
        } else {
            return Arc::new(GoCell::new(Some(call { number: Arc::new(GoCell::new(Some(14 as usize))), block: Arc::new(GoCell::new(Some(0 as usize))), unblock: Arc::new(GoCell::new(Some(1 as usize))), set: Arc::new(GoCell::new(Some(2 as usize))), ..Default::default() })));
        }
}

pub fn change(how: Arc<GoCell<Option<usize>>>, to: Arc<GoCell<Option<u64>>>) -> u64 {
    let mut before: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));
    {
        let (_, _, mut e) = syscall::raw_syscall6({ let __selector_holder = (*mask_call().lock().unwrap().as_ref().unwrap()).number.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&to) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&before.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), 8 as usize, 0 as usize, 0 as usize);;
        if { let __tmp_x = ({ let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = syscall_Errno(0 as usize); __tmp_x != __tmp_y } {
            std::panic::panic_any(Box::new(({ let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);;
        }
    }
    return { let __v = (*before.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn bit(s: Arc<GoCell<Option<syscall_Signal>>>) -> u64 {
    return { let __shift_x = 1u64; let __shift_c = ((({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0 - 1))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } };
}

pub fn block(mask: Arc<GoCell<Option<u64>>>) {
    change(
        Arc::new(GoCell::new(Some({ let __selector_holder = (*mask_call().lock().unwrap().as_ref().unwrap()).block.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
        mask.clone()
    );
}

pub fn unblock(mask: Arc<GoCell<Option<u64>>>) {
    change(
        Arc::new(GoCell::new(Some({ let __selector_holder = (*mask_call().lock().unwrap().as_ref().unwrap()).unblock.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
        mask.clone()
    );
}

pub fn set(mask: Arc<GoCell<Option<u64>>>) {
    change(
        Arc::new(GoCell::new(Some({ let __selector_holder = (*mask_call().lock().unwrap().as_ref().unwrap()).set.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
        mask.clone()
    );
}

pub fn current() -> u64 {
    change(Arc::new(GoCell::new(Some(0 as usize))), Arc::new(GoCell::new(None)))
}

pub fn names(mask: Arc<GoCell<Option<u64>>>) -> Arc<GoCell<Option<String>>> {
    let mut r#in: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));let mut out: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = signals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        if { let __tmp_x = { let __tmp_x = { let __v = (*mask.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = bit(Arc::new(GoCell::new(Some({ let __selector_holder = s.sig.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))); __tmp_x & __tmp_y }; let __tmp_y = 0 as u64; __tmp_x != __tmp_y } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = r#in.clone(); let __append_value = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *r#in.lock().unwrap() = __slice_header; };
    } else {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = out.clone(); let __append_value = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *out.lock().unwrap() = __slice_header; };
    }
    } }
    if { let __tmp_x = (({ let __len = (*out.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
            return Arc::new(GoCell::new(Some("everything".to_string())));
        } else if { let __tmp_x = (({ let __len = (*r#in.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = (({ let __len = (*out.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x > __tmp_y } {
            return Arc::new(GoCell::new(Some(format!("{}{}", "all but ".to_string(), (*strings::join(out.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())))));
        } else {
            return strings::join(r#in.clone(), Arc::new(GoCell::new(Some(" ".to_string()))));
        }
}

pub fn real_time(mask: Arc<GoCell<Option<u64>>>) -> Arc<GoCell<Option<String>>> {
    let mut r#in: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    for s in vec![syscall_Signal(34 as i64), syscall_Signal(35 as i64), syscall_Signal(63 as i64), syscall_Signal(64 as i64)].iter().cloned() {
        if { let __tmp_x = { let __tmp_x = { let __v = (*mask.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = bit(Arc::new(GoCell::new(Some(s.clone())))); __tmp_x & __tmp_y }; let __tmp_y = 0 as u64; __tmp_x != __tmp_y } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = r#in.clone(); let __append_value = (*strconv::itoa(Arc::new(GoCell::new(Some(s.0 as i64)))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *r#in.lock().unwrap() = __slice_header; };
    }
    }
    return strings::join(r#in.clone(), Arc::new(GoCell::new(Some(" ".to_string()))));
}

pub fn linux(what: Arc<GoCell<Option<String>>>, elsewhere: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>) {
    let mut got = { let __owned = elsewhere.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    if (*onLinux.lock().unwrap().as_ref().unwrap()) {
        { let new_val = {
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *got.lock().unwrap() = __moved_val; };
    }
    print!("{} ({})\n", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn show(what: Arc<GoCell<Option<String>>>, last: Arc<GoCell<Option<String>>>) {
    let mut mask = current();
    print!("{} ({})\n", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*names(Arc::new(GoCell::new(Some(mask)))).lock().unwrap().as_ref().unwrap())));
    let mask_closure_clone = mask.clone(); linux(
        Arc::new(GoCell::new(Some("  and".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_holder = last.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        real_time(Arc::new(GoCell::new(Some(mask_closure_clone))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
}

pub fn child(what: Arc<GoCell<Option<String>>>, blocks: Arc<GoCell<Option<String>>>, last: Arc<GoCell<Option<String>>>, ignores: Arc<GoCell<Option<String>>>, lastIgnored: Arc<GoCell<Option<String>>>) {
    let mut command = exec::command("true".to_string(), ());
    if (*onLinux.lock().unwrap().as_ref().unwrap()) {
        { let new_val = exec::command("sed".to_string(), ("-n".to_string(), "s/^SigBlk:.//p; s/^SigIgn:.//p".to_string(), "/proc/self/status".to_string())).clone(); command = new_val; };
    }
    let (mut out, mut err) = { let __recv = command.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.output(); __result };
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    let mut fields = { let __append_target = strings::fields(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))).clone(); let __append_values = vec!["".to_string(), "".to_string()]; let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) };
    let (mut blocked, _) = strconv::parse_uint(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = fields.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))), Arc::new(GoCell::new(Some(16))), Arc::new(GoCell::new(Some(64))));
    let (mut ignored, _) = strconv::parse_uint(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = fields.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }))), Arc::new(GoCell::new(Some(16))), Arc::new(GoCell::new(Some(64))));
    println!("{} {}", format!("{}", format!("{}{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }, ":".to_string())), format!("{}", (*strings::replace(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); __arg_value }))), Arc::new(GoCell::new(Some("waitid:".to_string()))), Arc::new(GoCell::new(Some("wait:".to_string()))), Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())));
    let blocked_closure_clone = blocked.clone(); linux(
        Arc::new(GoCell::new(Some("  a child blocks".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_holder = blocks.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        names(Arc::new(GoCell::new(Some(blocked_closure_clone))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    let blocked_closure_clone = blocked.clone(); linux(
        Arc::new(GoCell::new(Some("  and".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_holder = last.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        real_time(Arc::new(GoCell::new(Some(blocked_closure_clone))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    let ignored_closure_clone = ignored.clone(); linux(
        Arc::new(GoCell::new(Some("  ignores".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_holder = ignores.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        names(Arc::new(GoCell::new(Some({ let __go_rhs_1 = Arc::new(GoCell::new(Some(({ let __tmp_x = bit(Arc::new(GoCell::new(Some(syscall::S_I_G_P_I_P_E)))); let __tmp_y = (*ignoredAtLaunch.lock().unwrap().as_ref().unwrap()); __tmp_x | __tmp_y })))); let __go_binary_value = { let __tmp_x = ignored_closure_clone; let __tmp_y = { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x & ! __tmp_y }; __go_binary_value }))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    let ignored_closure_clone = ignored.clone(); linux(
        Arc::new(GoCell::new(Some("  and".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_holder = lastIgnored.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        real_time(Arc::new(GoCell::new(Some(ignored_closure_clone))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
}

pub fn collect_while(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let (mut stop, mut stopped) = (GoChannel::<bool>::new(), GoChannel::<bool>::new());
    for _ in 0..((4) as i64) {
        let stop_thread = stop.clone(); let stopped_thread = stopped.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let stopped_defer_captured = stopped_thread.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __send_chan = &stopped_defer_captured; let __send_value = true; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));;
        loop {
        {
    let __go_select_channel_0 = stop_thread.clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
        }
        let _ = Arc::new(GoCell::new(Some(vec![0u8; ((4096i64)) as usize])));
        break;
    }
    }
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
    {
        let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    for _ in 0..((5) as i64) {
        runtime::g_c();
    }
    stop.close();
    for _ in 0..((4) as i64) {
        stopped.recv().unwrap_or_default();
    }
}

pub fn locked(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); let f_thread = f.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        runtime::lock_o_s_thread();;
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f_thread.lock().unwrap().as_ref().unwrap().clone();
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
}

pub fn again(mask: Arc<GoCell<Option<u64>>>, blocks: Arc<GoCell<Option<String>>>, last: Arc<GoCell<Option<String>>>) {
    let (mut exe, mut err) = os::executable();
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
    let blocks_closure_clone = blocks.clone(); let exe_closure_clone = exe.clone(); let last_closure_clone = last.clone(); let mask_closure_clone = mask.clone(); locked(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        set(Arc::new(GoCell::new(Some({ let __arg_holder = mask_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        std::panic::panic_any({ let __err_holder = syscall::exec({ let __arg_holder = exe_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, Arc::new(GoCell::new(Some({ let __arg_value = vec![({ let __v = (*exe_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }), "in main".to_string(), ({ let __v = (*blocks_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }), ({ let __v = (*last_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v })]; __arg_value }))), os::environ()).clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
}

pub fn run(what: Arc<GoCell<Option<String>>>) {
    let (mut exe, mut err) = os::executable();
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
    let (mut out, __tmp_1) = {
        let __recv = exec::command({ let __arg_holder = exe.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, (what.clone(),));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).combined_output();
        __result
    }; let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    print!("{}: {}\n{}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()));
}

pub fn waiting(mask: Arc<GoCell<Option<u64>>>) {
    if !(*onLinux.lock().unwrap().as_ref().unwrap()) {
        return;
    }
    let (mut poll, mut sleep) = (Arc::new(GoCell::new(Some(271 as usize))), Arc::new(GoCell::new(Some([0 as i64, 50000000 as i64]))));
    let (mut pselect, mut epoll, mut epollCreate) = (Arc::new(GoCell::new(Some(270 as usize))), Arc::new(GoCell::new(Some(281 as usize))), Arc::new(GoCell::new(Some(291 as usize))));
    if false {
        {
            let __tmp_0 = 73;
            let __tmp_1 = 72;
            let __tmp_2 = 22;
            let __tmp_3 = 20;
            *poll.lock().unwrap() = Some(__tmp_0 as usize);
            *pselect.lock().unwrap() = Some(__tmp_1 as usize);
            *epoll.lock().unwrap() = Some(__tmp_2 as usize);
            *epollCreate.lock().unwrap() = Some(__tmp_3 as usize);
        };
    }
    let (mut fd, _, _) = syscall::syscall({ let __arg_holder = epollCreate.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize, 0 as usize, 0 as usize);
    let mut events: Arc<GoCell<Option<[u8; 12]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 12, _>(|_| 0))));
    let mut both = Arc::new(GoCell::new(Some(AnonymousStruct2 { mask: mask.clone().clone(), size: Arc::new(GoCell::new(Some(8 as usize))) })));
    let both_closure_clone = both.clone(); let epoll_closure_clone = epoll.clone(); let events_closure_clone = events.clone(); let fd_closure_clone = fd.clone(); let mask_closure_clone = mask.clone(); let poll_closure_clone = poll.clone(); let pselect_closure_clone = pselect.clone(); let sleep_closure_clone = sleep.clone(); { let __range_values = vec![Arc::new(GoCell::new(Some({ let mask_closure_clone_closure_clone = mask_closure_clone.clone(); let sleep_closure_clone_closure_clone = sleep_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<syscall_Errno>>> {
        let (_, _, mut e) = syscall::syscall6({ let __arg_holder = poll_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize, 0 as usize, Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&sleep_closure_clone_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&mask_closure_clone_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), 8 as usize, 0 as usize);
        return { let __owned = e.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<syscall_Errno>>> + Send + Sync> }))), Arc::new(GoCell::new(Some({ let sleep_closure_clone_closure_clone = sleep_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<syscall_Errno>>> {
        let (_, _, mut e) = syscall::syscall6({ let __arg_holder = pselect_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize, 0 as usize, 0 as usize, 0 as usize, Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&sleep_closure_clone_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&both_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))));
        return { let __owned = e.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<syscall_Errno>>> + Send + Sync> }))), Arc::new(GoCell::new(Some({ let mask_closure_clone_closure_clone = mask_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<syscall_Errno>>> {
        let (_, _, mut e) = syscall::syscall6({ let __arg_holder = epoll_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, fd_closure_clone, Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&events_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), 1 as usize, 50 as usize, Arc::new(GoCell::new(Some({ let __arg_value = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&mask_closure_clone_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize; __arg_value }))), 8 as usize);
        return { let __owned = e.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<syscall_Errno>>> + Send + Sync> })))]; for how in __range_values.iter().cloned() {
        let mut done = GoChannel::<syscall_Errno>::new();
        let done_thread = done.clone(); let how_thread = how.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = (*{
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<syscall_Errno>>> + Send + Sync> = how_thread.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }.lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        collect_while(Arc::new(GoCell::new(Some(Arc::new(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((5 as i64 * time::MILLISECOND) as i64))))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        {
        let mut e = Arc::new(GoCell::new(Some(syscall_Errno(done.recv().unwrap_or_default().0 as usize))));;
        if {
            let __go_cond_0 = { let __tmp_x = ({ let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = syscall_Errno(0 as usize); __tmp_x != __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = {
                    let __tmp_x = ({ let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v });
                    let __tmp_y = syscall::E_I_N_T_R;
                    __tmp_x != __tmp_y
                };
                __go_cond_1
            } else {
                false
            }
        } {
            println!("{} {}", format!("{}", "waiting:".to_string()), format!("{}", { let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
    } }
}

pub fn masks_at_a_bad_address() -> Arc<GoCell<Option<String>>> {
    const bad: i64 = 8;

    let (mut suspend, mut change, mut poll, mut pselect, mut epoll) = (Arc::new(GoCell::new(Some(130 as usize))), Arc::new(GoCell::new(Some(14 as usize))), Arc::new(GoCell::new(Some(271 as usize))), Arc::new(GoCell::new(Some(270 as usize))), Arc::new(GoCell::new(Some(281 as usize))));
    if false {
        {
            let __tmp_0 = 133;
            let __tmp_1 = 135;
            let __tmp_2 = 73;
            let __tmp_3 = 72;
            let __tmp_4 = 22;
            *suspend.lock().unwrap() = Some(__tmp_0 as usize);
            *change.lock().unwrap() = Some(__tmp_1 as usize);
            *poll.lock().unwrap() = Some(__tmp_2 as usize);
            *pselect.lock().unwrap() = Some(__tmp_3 as usize);
            *epoll.lock().unwrap() = Some(__tmp_4 as usize);
        };
    }
    let (mut mask, mut sleep) = (bit(Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R1)))), Arc::new(GoCell::new(Some([0, 0]))));
    let mut events: Arc<GoCell<Option<[u8; 12]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 12, _>(|_| 0))));
    let mut both = Arc::new(GoCell::new(Some([bad as usize, 8 as usize])));
    let mut got: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    let mut got_closure_clone = got.clone(); let mut tell = Arc::new(GoCell::new(Some(Arc::new(move |call: Arc<GoCell<Option<usize>>>, mut a: Arc<GoCell<Option<Vec<usize>>>>| {
        let mut got_closure_clone = got_closure_clone.clone();
        let mut a = Arc::new(GoCell::new((*a.lock().unwrap()).clone()));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = a.clone(); let __append_values: Vec<_> = { let __slice_holder = Arc::new(GoCell::new(Some(vec![0usize; (6) as usize]))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<usize> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *a.lock().unwrap() = __slice_header; };
        let (_, _, mut e) = syscall::syscall6({ let __arg_holder = call.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(4) as usize].clone() }, { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(5) as usize].clone() });
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = got_closure_clone.clone(); let __append_value = (*syscall_Errno::error(&{ let __recv_value = (*e.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *got_closure_clone.lock().unwrap() = __slice_header; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync>)));
    let both_closure_clone = both.clone(); let change_closure_clone = change.clone(); let epoll_closure_clone = epoll.clone(); let events_closure_clone = events.clone(); let mut got_closure_clone = got.clone(); let mask_closure_clone = mask.clone(); let poll_closure_clone = poll.clone(); let pselect_closure_clone = pselect.clone(); let sleep_closure_clone = sleep.clone(); let suspend_closure_clone = suspend.clone(); let tell_closure_clone = tell.clone(); locked(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut got_closure_clone = got_closure_clone.clone();
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = suspend_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![bad as usize, 8 as usize]))))
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = poll_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![0 as usize, 0 as usize, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&sleep_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }, bad as usize, 8 as usize]))))
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = pselect_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![0 as usize, 0 as usize, 0 as usize, 0 as usize, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&sleep_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }, bad as usize]))))
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = pselect_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![0 as usize, 0 as usize, 0 as usize, 0 as usize, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&sleep_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&both_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }]))))
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = epoll_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![0 as usize, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&events_closure_clone.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }, 1 as usize, 0 as usize, bad as usize, 8 as usize]))))
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = change_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*(*mask_call().lock().unwrap().as_ref().unwrap()).block.lock().unwrap().as_ref().unwrap()); __arg_value }, bad as usize, 0 as usize, 8 as usize]))))
        };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = got_closure_clone.clone(); let __append_value = format!("{}{}", "then ".to_string(), (*names(Arc::new(GoCell::new(Some(current())))).lock().unwrap().as_ref().unwrap())); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *got_closure_clone.lock().unwrap() = __slice_header; };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<usize>>>, Arc<GoCell<Option<Vec<usize>>>>) -> () + Send + Sync> = tell_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = change_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*(*mask_call().lock().unwrap().as_ref().unwrap()).block.lock().unwrap().as_ref().unwrap()); __arg_value }, { let __arg_value = (*Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(&mask as *const _ as usize))).lock().unwrap().as_ref().unwrap()) as usize))).lock().unwrap().as_ref().unwrap()); __arg_value }, bad as usize, 8 as usize]))))
        };
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = got_closure_clone.clone(); let __append_value = format!("{}{}", "then ".to_string(), (*names(Arc::new(GoCell::new(Some(current())))).lock().unwrap().as_ref().unwrap())); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *got_closure_clone.lock().unwrap() = __slice_header; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    return strings::join(got.clone(), Arc::new(GoCell::new(Some(", ".to_string()))));
}

pub fn received(c: GoChannel<os_Signal>) -> Arc<GoCell<Option<String>>> {
    {
    let __go_select_channel_0 = c.clone();
    let __go_select_channel_1 = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((300 as i64 * time::MILLISECOND) as i64)))))))).clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let s = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut s = Arc::new(GoCell::new(Some(s)));
            return Arc::new(GoCell::new(Some(format!("{}{}", "received ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_value = ({
        let val = s.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<syscall_Signal>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "os.Signal", __go_type_name(&**any_val), "syscall.Signal")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "os.Signal", "syscall.Signal")
        }
    }).0 as i64; __arg_value })))).lock().unwrap().as_ref().unwrap())))));
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            return Arc::new(GoCell::new(Some("nothing yet".to_string())));
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    }
}

pub fn held(s: Arc<GoCell<Option<syscall_Signal>>>) {
    let mut c = GoChannel::<os_Signal>::new_buffered(1 as usize);
    signal::notify(c, (s.clone(),));
    let c_closure_clone = c.clone(); let s_closure_clone = s.clone(); locked(Arc::new(GoCell::new(Some(Arc::new(move || {
        block(Arc::new(GoCell::new(Some({ let __arg_value = bit(Arc::new(GoCell::new(Some({ let __arg_holder = s_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __arg_value }))));
        let (mut kill, mut self_) = (Arc::new(GoCell::new(Some(234 as usize))), syscall::getpid());
        if false {
        { let new_val = 131 as usize; *kill.lock().unwrap() = Some(new_val); };
    }
        let mut thread = Arc::new(GoCell::new(Some(186 as usize)));
        if false {
        { let new_val = 178 as usize; *thread.lock().unwrap() = Some(new_val); };
    }
        let (mut id, _, _) = syscall::raw_syscall({ let __arg_holder = thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize, 0 as usize, 0 as usize);
        syscall::raw_syscall({ let __arg_holder = kill.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, Arc::new(GoCell::new(Some(self_ as usize))), id, Arc::new(GoCell::new(Some({ let __arg_value = { let __v = (*s_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }.0 as usize; __arg_value }))));
        println!("{} {}", format!("{}", "blocked:".to_string()), format!("{}", (*received(c_closure_clone.clone()).lock().unwrap().as_ref().unwrap())));
        collect_while(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        unblock(Arc::new(GoCell::new(Some({ let __arg_value = bit(Arc::new(GoCell::new(Some({ let __arg_holder = s_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __arg_value }))));
        println!("{} {}", format!("{}", "unblocked:".to_string()), format!("{}", (*received(c_closure_clone.clone()).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
}

pub fn output(args: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut args = Arc::new(GoCell::new((*args.lock().unwrap()).clone()));
    let (mut exe, mut err) = os::executable();
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
    let (mut out, __tmp_1) = {
        let __recv = exec::command({ let __arg_holder = exe.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, args.clone());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).combined_output();
        __result
    }; let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    return strings::replace_all(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", format!("{}", String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); __arg_value }))), Arc::new(GoCell::new(Some("\n".to_string()))), Arc::new(GoCell::new(Some(", ".to_string()))));
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        let mut what = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() })));
    { let _switch_val = ({ let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == ("in main".to_string()) {
            let (mut blocks, mut last) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() }))); __tuple_value });
            show(Arc::new(GoCell::new(Some("starts with".to_string()))), Arc::new(GoCell::new(Some({ let __arg_holder = last.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
            child(
                Arc::new(GoCell::new(Some("at start".to_string()))),
                Arc::new(GoCell::new(Some({ let __arg_holder = blocks.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                Arc::new(GoCell::new(Some({ let __arg_holder = last.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                Arc::new(GoCell::new(Some("".to_string()))),
                Arc::new(GoCell::new(Some("".to_string())))
            );
            let last_closure_clone = last.clone(); locked(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("another thread".to_string()))), Arc::new(GoCell::new(Some({ let __arg_holder = last_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
            collect_while(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        } else if _switch_val == ("every".to_string()) {
            again(Arc::new(GoCell::new(Some(EVERY as u64))), Arc::new(GoCell::new(Some("PIPE ALRM TSTP CONT TTIN TTOU IO XCPU XFSZ VTALRM WINCH USR1 USR2".to_string()))), Arc::new(GoCell::new(Some("35 63 64".to_string()))));
        } else if _switch_val == ("none".to_string()) {
            again(Arc::new(GoCell::new(Some(0 as u64))), Arc::new(GoCell::new(Some("".to_string()))), Arc::new(GoCell::new(Some("".to_string()))));
        } else if _switch_val == ("three".to_string()) {
            again(
                Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = bit(Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R1)))); let __tmp_y = ((1 as u64) << (33 as u64)) as u64; __tmp_x | __tmp_y }; let __tmp_y = ((1 as u64) << (63 as u64)) as u64; __tmp_x | __tmp_y }))),
                Arc::new(GoCell::new(Some("USR1".to_string()))),
                Arc::new(GoCell::new(Some("64".to_string())))
            );
        } else if _switch_val == ("held".to_string()) {
            let (mut s, _) = strconv::atoi(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }))));
            held(Arc::new(GoCell::new(Some(syscall_Signal(s as i64)))));
        }
    }
        return;
    }
    for what in &vec!["none".to_string(), "every".to_string(), "three".to_string()] {
        run(Arc::new(GoCell::new(Some(what.clone()))));
    }
    locked(Arc::new(GoCell::new(Some(Arc::new(move || {
        block(Arc::new(GoCell::new(Some(EVERY as u64))));
        show(Arc::new(GoCell::new(Some("blocked".to_string()))), Arc::new(GoCell::new(Some("34 35 63 64".to_string()))));
        collect_while(Arc::new(GoCell::new(Some(Arc::new(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MILLISECOND as i64))))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        child(
            Arc::new(GoCell::new(Some("blocked".to_string()))),
            Arc::new(GoCell::new(Some("everything".to_string()))),
            Arc::new(GoCell::new(Some("34 35 63 64".to_string()))),
            Arc::new(GoCell::new(Some("".to_string()))),
            Arc::new(GoCell::new(Some("".to_string())))
        );
        show(Arc::new(GoCell::new(Some("still".to_string()))), Arc::new(GoCell::new(Some("34 35 63 64".to_string()))));
        unblock(Arc::new(GoCell::new(Some({ let __tmp_x = ((1 as u64) << (33 as u64)) as u64; let __tmp_y = bit(Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R2)))); __tmp_x | __tmp_y }))));
        show(Arc::new(GoCell::new(Some("less".to_string()))), Arc::new(GoCell::new(Some("35 63 64".to_string()))));
        child(
            Arc::new(GoCell::new(Some("less".to_string()))),
            Arc::new(GoCell::new(Some("all but USR2".to_string()))),
            Arc::new(GoCell::new(Some("35 63 64".to_string()))),
            Arc::new(GoCell::new(Some("".to_string()))),
            Arc::new(GoCell::new(Some("".to_string())))
        );
        set(Arc::new(GoCell::new(Some(((1 as u64) << (63 as u64)) as u64))));
        show(Arc::new(GoCell::new(Some("one".to_string()))), Arc::new(GoCell::new(Some("64".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    locked(Arc::new(GoCell::new(Some(Arc::new(move || {
        show(Arc::new(GoCell::new(Some("a new thread".to_string()))), Arc::new(GoCell::new(Some("".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    waiting(Arc::new(GoCell::new(Some(EVERY as u64))));
    linux(Arc::new(GoCell::new(Some("masks at a bad address".to_string()))), Arc::new(GoCell::new(Some("bad address, bad address, bad address, bad address, bad address, bad address, then , bad address, then USR1".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> { masks_at_a_bad_address() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>))));
    linux(
        Arc::new(GoCell::new(Some("held 10".to_string()))),
        Arc::new(GoCell::new(Some("blocked: nothing yet, unblocked: received 10, <nil>".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        output(Arc::new(GoCell::new(Some(vec!["held".to_string(), "10".to_string()]))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    linux(
        Arc::new(GoCell::new(Some("held 34".to_string()))),
        Arc::new(GoCell::new(Some("blocked: nothing yet, signal: signal 34".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        output(Arc::new(GoCell::new(Some(vec!["held".to_string(), "34".to_string()]))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    linux(
        Arc::new(GoCell::new(Some("held 64".to_string()))),
        Arc::new(GoCell::new(Some("blocked: nothing yet, unblocked: received 64, <nil>".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        output(Arc::new(GoCell::new(Some(vec!["held".to_string(), "64".to_string()]))))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    );
    let mut c = GoChannel::<os_Signal>::new_buffered(100 as usize);
    signal::notify(c, ());
    { let new_val = 0 as u64; *ignoredAtLaunch.lock().unwrap() = Some(new_val); };
    child(
        Arc::new(GoCell::new(Some("notify of everything".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string())))
    );
    signal::stop(c);
    signal::ignore(());
    child(
        Arc::new(GoCell::new(Some("ignore of everything".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some(IGNORED_BY_ALL.to_string()))),
        Arc::new(GoCell::new(Some("35 63 64".to_string())))
    );
    signal::reset(());
    child(
        Arc::new(GoCell::new(Some("reset of everything".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some(IGNORED_BY_ALL.to_string()))),
        Arc::new(GoCell::new(Some("35 63 64".to_string())))
    );
    signal::notify(c, (syscall_Signal(34 as i64), syscall_Signal(64 as i64)));
    signal::ignore((syscall_Signal(34 as i64), syscall_Signal(64 as i64)));
    child(
        Arc::new(GoCell::new(Some("ignore of two".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some(IGNORED_BY_ALL.to_string()))),
        Arc::new(GoCell::new(Some("35 63 64".to_string())))
    );
    signal::notify(c, ());
    child(
        Arc::new(GoCell::new(Some("notify again".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string()))),
        Arc::new(GoCell::new(Some("".to_string())))
    );
    collect_while(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    println!("{}", format!("{}", "done".to_string()));
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub sig: Arc<GoCell<Option<syscall_Signal>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.sig.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            sig: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(syscall_Signal(0))));
        Self {
            name: __go_default_0_0,
            sig: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.sig.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub mask: Arc<GoCell<Option<u64>>>,
    pub size: Arc<GoCell<Option<usize>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mask.clone();
        let __go_clone_1_0 = { let __guard = self.size.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            mask: __go_clone_0_0,
            size: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            mask: __go_default_0_0,
            size: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.mask.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.size.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for call {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
