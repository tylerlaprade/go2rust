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
    std::any::type_name_of_val(val)
}

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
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

pub(crate) static signals: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static told: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct2>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static onAMac: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<String>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);


fn __go_init_globals() {
    *signals.lock().unwrap() = Some(Vec::nil());
    *told.lock().unwrap() = Some(Vec::nil());
    *onAMac.lock().unwrap() = None;
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(25);
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("HUP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_H_U_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("INT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_N_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("QUIT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_Q_U_I_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ILL".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_L_L))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TRAP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_R_A_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ABRT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_A_B_R_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("FPE".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_F_P_E))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("SYS".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_S_Y_S))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("USR1".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R1))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("USR2".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R2))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("PIPE".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_P_I_P_E))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("ALRM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_A_L_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TERM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_E_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("CHLD".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_C_H_L_D))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("CONT".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_C_O_N_T))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TSTP".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_S_T_P))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TTIN".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_T_I_N))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("TTOU".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_T_T_O_U))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("URG".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_U_R_G))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("XCPU".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_X_C_P_U))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("XFSZ".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_X_F_S_Z))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("VTALRM".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_V_T_A_L_R_M))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("PROF".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_P_R_O_F))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("WINCH".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_W_I_N_C_H))), ..Default::default() });
        __go_slice.push(AnonymousStruct1 { name: Arc::new(GoCell::new(Some("IO".to_string()))), sig: Arc::new(GoCell::new(Some(syscall::S_I_G_I_O))), ..Default::default() });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *signals.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<AnonymousStruct2>::with_capacity(8);
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("nothing".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>, _: Arc<GoCell<Option<os_Signal>>>| {
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("notify".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::notify(c, (s.clone(),));
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("notify, stop".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::notify(c, (s.clone(),));
        signal::stop(c);
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("ignore".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::ignore((s.clone(),));
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("ignore, notify".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::ignore((s.clone(),));
        signal::notify(c, (s.clone(),));
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("ignore, reset".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::ignore((s.clone(),));
        signal::reset((s.clone(),));
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("ignore, notify, stop".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |c: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::ignore((s.clone(),));
        signal::notify(c, (s.clone(),));
        signal::stop(c);
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct2 {
            name: Arc::new(GoCell::new(Some("reset".to_string()))),
            tell: Arc::new(GoCell::new(Some(Arc::new(move |_: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>| {
        signal::reset((s.clone(),));
    }) as Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *told.lock().unwrap() = Some(__go_slice);
    }
    *onAMac.lock().unwrap() = Some((*{ let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>> {
        let mut same = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([]))));
        const illegal: &'static str = "; exit status 2";

        for before in &vec!["".to_string(), "ignored by the parent, ".to_string()] {
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "ILL, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "notify: false false ".to_string()));
            __s.push_str(&format!("{}", illegal));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("received true; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "ILL, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "ignore: false true ".to_string()));
            __s.push_str(&format!("{}", illegal));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("goes on; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "ILL, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "ignore, notify: false false ".to_string()));
            __s.push_str(&format!("{}", illegal));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("received true; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "ILL, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "ignore, reset: false true ".to_string()));
            __s.push_str(&format!("{}", illegal));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("goes on; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "PIPE, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "notify: false false goes on; <nil>".to_string()));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("received true; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "PIPE, ".to_string()));
            __s.push_str(&format!("{}", before));
            __s.push_str(&format!("{}", "ignore, notify: false false goes on; <nil>".to_string()));
            __s
        }; let __map_value = Arc::new(GoCell::new(Some("received true; <nil>".to_string()))); (*same.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        return same.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>> + Send + Sync>))); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.lock().unwrap().as_ref().unwrap()).clone());
}


pub fn stops(s: Arc<GoCell<Option<os_Signal>>>, how: Arc<GoCell<Option<String>>>) -> bool {
    { let _switch_val = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == (syscall::S_I_G_T_S_T_P) || _switch_val == (syscall::S_I_G_T_T_I_N) || _switch_val == (syscall::S_I_G_T_T_O_U) {
            return { let __tmp_x = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "nothing".to_string(); __tmp_x == __tmp_y } || { let __tmp_x = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "reset".to_string(); __tmp_x == __tmp_y };
        }
    }
    false
}

pub fn ends_a_shell_everywhere(s: Arc<GoCell<Option<os_Signal>>>) -> bool {
    !stops(s.clone(), Arc::new(GoCell::new(Some("nothing".to_string())))) && { let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = { let __arg = syscall::S_I_G_I_O; __arg.into() }; __tmp_x != __tmp_y }
}

pub fn tell(c: GoChannel<os_Signal>, s: Arc<GoCell<Option<os_Signal>>>, how: Arc<GoCell<Option<String>>>) {
    { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter() {
        let t = &t.__go_value_clone();
        if { let __tmp_x = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y } {
        { let __f_holder = t.tell.clone(); let __f: Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(c.clone(), s.clone()) };
    }
    } }
}

pub fn child(s: Arc<GoCell<Option<syscall_Signal>>>, mut how: Arc<GoCell<Option<String>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut c = GoChannel::<os_Signal>::new_buffered(10 as usize);
        {
        let (mut first, mut ok) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("a closed standard output, ".to_string()))));;
        if ok {
            tell(c.clone(), { let __arg = s.clone(); let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: Option<os_Signal> = __arg_guard.as_ref().map(|__v| (*__v).clone().into()); __converted }; Arc::new(GoCell::new(__converted)) }, Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
            let (_, mut err) = { let __go_print_text: String = (*Arc::new(GoCell::new(Some(format!("\n")))).lock().unwrap().as_ref().unwrap()).clone(); print!("{}", __go_print_text); (__go_print_text.len() as i64, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))) };;
            eprint!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
            if strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = first.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("notify".to_string())))) {
        eprint!("{}{}", format!("{}", "; received ".to_string()), format!("{}", { let __tmp_x = c.recv().unwrap_or_default(); let __tmp_y = { let __arg = s.clone(); let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: os_Signal = __arg_guard.as_ref().map(|__v| (*__v).clone().into()).unwrap_or_else(os_Signal::default); __converted }; __converted }; __tmp_x == __tmp_y }));
    };
            {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    };
        }
    }
        {
        let (mut first, mut ok) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("a child after ".to_string()))));;
        if ok {
            { let new_val = first.lock().unwrap().as_ref().unwrap().clone(); *how.lock().unwrap() = Some(new_val); };;
            __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        print!("{}", format!("{}", (*outcome(exec::command("/bin/sh".to_string(), ("-c".to_string(), {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "kill -s ".to_string()));
            __s.push_str(&format!("{}", { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }));
            __s.push_str(&format!("{}", " $$; echo goes on".to_string()));
            __s
        }))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));;
        }
    }
        print!("{}{}", format!("{}", signal::ignored(s.clone())), format!("{}", " ".to_string()));
        tell(c.clone(), { let __arg = s.clone(); let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: Option<os_Signal> = __arg_guard.as_ref().map(|__v| (*__v).clone().into()); __converted }; Arc::new(GoCell::new(__converted)) }, Arc::new(GoCell::new(Some({ let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        if strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("stop".to_string())))) {
        while { let __tmp_x = (c.len() as i64); let __tmp_y = 0; __tmp_x > __tmp_y } {
        c.recv().unwrap_or_default();
    }
    }
        print!("{}{}", format!("{}", signal::ignored(s.clone())), format!("{}", " ".to_string()));
        if { let __tmp_x = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "a closed pipe".to_string(); __tmp_x == __tmp_y } {
        signal::reset(());
        print!("{}", format!("{}", { let __text = match write_to_a_closed_pipe().lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        if {
            let __tmp_x = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() };
            __tmp_x != __tmp_y
        } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 3; __tmp_x > __tmp_y } {
        send_to_this_thread(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    } else if {
        let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = syscall::S_I_G_P_I_P_E;
        __tmp_x == __tmp_y
    } {
        write_to_a_closed_pipe();
    } else {
        syscall::kill(syscall::getpid(), { let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
    }
        if strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = how.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("notify".to_string())))) {
        let mut last = Arc::new(GoCell::new(Some(syscall::S_I_G_U_S_R2)));
        if { let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*last.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y } {
        { let new_val = syscall::S_I_G_U_S_R1; *last.lock().unwrap() = Some(new_val); };
    }
        let mut d = GoChannel::<os_Signal>::new_buffered(1 as usize);
        signal::notify(d, (last.clone(),));
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::MILLISECOND) as i64))))))));
        syscall::kill(syscall::getpid(), { let __arg_holder = last.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
        d.recv().unwrap_or_default();
    }
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((200 as i64 * time::MILLISECOND) as i64))))))));
        {
    let __go_select_channel_0 = c.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let got = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut got = Arc::new(GoCell::new(Some(got)));
            print!("{}{}", format!("{}", "received ".to_string()), format!("{}", { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = { let __arg = s.clone(); let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: os_Signal = __arg_guard.as_ref().map(|__v| (*__v).clone().into()).unwrap_or_else(os_Signal::default); __converted }; __converted }; __tmp_x == __tmp_y }));
            break;
        }
        print!("{}", format!("{}", "goes on".to_string()));
        break;
    }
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

pub fn name_of(sent: Arc<GoCell<Option<syscall_Signal>>>) -> Arc<GoCell<Option<String>>> {
    { let __range_holder = signals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = s.sig.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = ({ let __v = (*sent.lock().unwrap().as_ref().unwrap()).clone(); __v });
            __tmp_x == __tmp_y
        } {
        return Arc::new(GoCell::new(Some({ let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
    } }
    Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*Arc::new(GoCell::new(Some({ let __v = (*sent.lock().unwrap().as_ref().unwrap()).clone(); __v }.0 as i64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn outcome(cmd: Arc<GoCell<Option<exec_Cmd>>>) -> Arc<GoCell<Option<String>>> {
    let mut out: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));let mut errs: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(errs.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*cmd.lock().unwrap().as_mut().unwrap()).stderr.lock().unwrap() = __iface_value.map(|__io| go2rust_stdlib_stubs::GoStubWriter::__go_from_fn({ let __io = std::sync::Mutex::new(__io); move |__data: &[u8]| { let _ = __io.lock().unwrap().write(Arc::new(GoCell::new(Some(Vec::from(__data))))); } })); };
    if { let __iface_handle = { let __field = (*cmd.lock().unwrap().as_ref().unwrap()).stdout.clone(); __field }; let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).is_none() } {
        { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(out.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*cmd.lock().unwrap().as_mut().unwrap()).stdout.lock().unwrap() = __iface_value.map(|__io| go2rust_stdlib_stubs::GoStubWriter::__go_from_fn({ let __io = std::sync::Mutex::new(__io); move |__data: &[u8]| { let _ = __io.lock().unwrap().write(Arc::new(GoCell::new(Some(Vec::from(__data))))); } })); };
    }
    let mut err = { let __recv = cmd.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.run(); __result };
    let (mut first, _, _) = strings::cut({ let __recv = errs.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }, Arc::new(GoCell::new(Some("\n".to_string()))));
    let mut how = strings::replace(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); __arg_value }))), Arc::new(GoCell::new(Some("waitid:".to_string()))), Arc::new(GoCell::new(Some("wait:".to_string()))), Arc::new(GoCell::new(Some(1))));
    if { let __tmp_x = ({ let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "exit status 2".to_string(); __tmp_x == __tmp_y } {
        { let new_val = "".to_string(); *first.lock().unwrap() = Some(new_val); };
    }
    {
        let (mut ended, mut ok) = ({
        let val = err.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<exec_ExitError>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<exec_ExitError>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<exec_ExitError>)), false)
        }
    });;
        if ok && {
            let __recv = ({
        let val = { let __recv = ended.clone(); let __recv_ptr: *mut exec_ExitError = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_ExitError }; let __result = unsafe { &mut *__recv_ptr }.sys(); __result }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<syscall_WaitStatus>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "syscall.WaitStatus")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "syscall.WaitStatus")
        }
    });
            let __result = __recv.signaled();
            __result
        } {
            { let new_val = format!("{}{}", "ended by ".to_string(), (*name_of({
                let __recv = ({
        let val = { let __recv = ended.clone(); let __recv_ptr: *mut exec_ExitError = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_ExitError }; let __result = unsafe { &mut *__recv_ptr }.sys(); __result }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<syscall_WaitStatus>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "syscall.WaitStatus")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "syscall.WaitStatus")
        }
    });
                let __result = __recv.signal();
                __result
            }).lock().unwrap().as_ref().unwrap())); *how.lock().unwrap() = Some(new_val); };;
        }
    }
    return strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}; {} {}", format!("{}", (*{ let __recv = out.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*first.lock().unwrap().as_ref().unwrap()).clone(); __v })); __arg_value }))));
}

pub fn write_to_a_closed_pipe() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    let mut p: Arc<GoCell<Option<[i64; 2]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0))));
    syscall::pipe(Arc::new(GoCell::new(Some({ let __array_cell = p.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 2, 2) }))));
    syscall::close({ let __seq = { let __seq_holder = p.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() });
    let (_, mut err) = syscall::write({ let __seq = { let __seq_holder = p.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }, Arc::new(GoCell::new(Some(("x".to_string()).as_bytes().to_go_slice()))));
    return { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
}

pub fn send_to_this_thread(s: Arc<GoCell<Option<syscall_Signal>>>) {
    let (mut gettid, mut tgkill) = (Arc::new(GoCell::new(Some(186 as usize))), Arc::new(GoCell::new(Some(234 as usize))));
    if false {
        {
            let __tmp_0 = 178;
            let __tmp_1 = 131;
            *gettid.lock().unwrap() = Some(__tmp_0 as usize);
            *tgkill.lock().unwrap() = Some(__tmp_1 as usize);
        };
    }
    let (mut thread, _, _) = syscall::raw_syscall({ let __arg_holder = gettid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize, 0 as usize, 0 as usize);
    syscall::raw_syscall({ let __arg_holder = tgkill.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, Arc::new(GoCell::new(Some(syscall::getpid() as usize))), thread, Arc::new(GoCell::new(Some({ let __arg_value = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.0 as usize; __arg_value }))));
}

pub fn on_linux_only() {
    const goesOn: &'static str = "false false goes on; <nil>";
const received: &'static str = "false false received true; <nil>";

    for c in &vec![
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(16))), nothing: Arc::new(GoCell::new(Some("false false ; exit status 2".to_string()))), notify: Arc::new(GoCell::new(Some(received))), stop: Arc::new(GoCell::new(Some("false false ; exit status 2".to_string()))), ..Default::default() },
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(24))), nothing: Arc::new(GoCell::new(Some(goesOn))), notify: Arc::new(GoCell::new(Some(received))), stop: Arc::new(GoCell::new(Some(goesOn))), ..Default::default() },
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(30))), nothing: Arc::new(GoCell::new(Some(goesOn))), notify: Arc::new(GoCell::new(Some(received))), stop: Arc::new(GoCell::new(Some(goesOn))), ..Default::default() },
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(34))), nothing: Arc::new(GoCell::new(Some("false false ; ended by 34".to_string()))), notify: Arc::new(GoCell::new(Some("false false ; ended by 34".to_string()))), stop: Arc::new(GoCell::new(Some("false false ; ended by 34".to_string()))), ..Default::default() },
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(35))), nothing: Arc::new(GoCell::new(Some(goesOn))), notify: Arc::new(GoCell::new(Some(received))), stop: Arc::new(GoCell::new(Some(goesOn))), ..Default::default() },
        AnonymousStruct3 { sig: Arc::new(GoCell::new(Some(64))), nothing: Arc::new(GoCell::new(Some(goesOn))), notify: Arc::new(GoCell::new(Some(received))), stop: Arc::new(GoCell::new(Some(goesOn))), ..Default::default() },
    ] {
        let c = &c.__go_value_clone();
        for (how, mut want) in { let __range_holder = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("nothing".to_string(), Arc::new(GoCell::new(Some((*c.nothing.lock().unwrap().as_ref().unwrap()).clone())))), ("notify".to_string(), Arc::new(GoCell::new(Some((*c.notify.lock().unwrap().as_ref().unwrap()).clone())))), ("notify, stop".to_string(), Arc::new(GoCell::new(Some((*c.stop.lock().unwrap().as_ref().unwrap()).clone())))), ("ignore".to_string(), strings::replace(Arc::new(GoCell::new(Some("false false goes on; <nil>".to_string()))), Arc::new(GoCell::new(Some("false goes".to_string()))), Arc::new(GoCell::new(Some("true goes".to_string()))), Arc::new(GoCell::new(Some(1))))), ("ignore, notify".to_string(), Arc::new(GoCell::new(Some((*c.notify.lock().unwrap().as_ref().unwrap()).clone()))))])))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let want = Arc::new(GoCell::new(Some(want.lock().unwrap().as_ref().unwrap().clone())));
        if { let __tmp_x = (*c.sig.lock().unwrap().as_ref().unwrap()); let __tmp_y = 34; __tmp_x == __tmp_y } {
        { let new_val = strings::replace(Arc::new(GoCell::new(Some({ let __selector_holder = c.nothing.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("false ;".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __tmp_x = how.clone(); let __tmp_y = "ignore".to_string(); __tmp_x == __tmp_y }))))).lock().unwrap().as_ref().unwrap()), " ;".to_string()); __arg_value }))), Arc::new(GoCell::new(Some(1)))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *want.lock().unwrap() = __moved_val; };
    }
        {
        let mut got = outcome(exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, (Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*c.sig.lock().unwrap().as_ref().unwrap())))))), how.clone())));;
        if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*want.lock().unwrap().as_ref().unwrap()).clone(); __tmp_x != __tmp_y } {
            print!("{}, {}: {}\n", format!("{}", (*c.sig.lock().unwrap().as_ref().unwrap())), format!("{}", how), format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
        {
        let mut got = outcome(exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, (Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*c.sig.lock().unwrap().as_ref().unwrap())))))), how.clone(), "to this thread".to_string())));;
        if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*want.lock().unwrap().as_ref().unwrap()).clone(); __tmp_x != __tmp_y } {
            print!("{} to this thread, {}: {}\n", format!("{}", (*c.sig.lock().unwrap().as_ref().unwrap())), format!("{}", how), format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
    }
    }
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
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 2; __tmp_x > __tmp_y } {
        { let __range_holder = signals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            __tmp_x == __tmp_y
        } {
        child(
            Arc::new(GoCell::new(Some({ let __selector_holder = s.sig.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
            Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() })))
        );
        return;
    }
    } }
        let (mut number, _) = strconv::atoi(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }))));
        child(
            Arc::new(GoCell::new(Some(syscall_Signal(number as i64)))),
            Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() })))
        );
        return;
    }
    signal::notify(GoChannel::<os_Signal>::new_buffered(1 as usize), ({ let __go_arg = syscall::S_I_G_H_U_P; __go_arg }, { let __go_arg = syscall::S_I_G_I_N_T; __go_arg }, { let __go_arg = syscall::S_I_G_Q_U_I_T; __go_arg }));
    let mut wait = WaitGroup::new();
    let mut running = GoChannel::<bool>::new_buffered({ let __cap = (({ let __tmp_x = 8; let __tmp_y = runtime::num_c_p_u(); __tmp_x * __tmp_y }) as usize) as isize; if __cap < 0 || (__cap as u128) * (std::mem::size_of::<bool>().max(1) as u128) > (1u128 << 48) { panic!("makechan: size out of range") } __cap as usize });
    let mut lines: Arc<GoCell<Option<Vec<Arc<GoCell<Option<String>>>>>>> = Arc::new(GoCell::new(None));
    let mut lines_closure_clone = lines.clone(); let running_closure_clone = running.clone(); let wait_closure_clone = wait.clone(); let mut start = Arc::new(GoCell::new(Some(Arc::new(move |name: Arc<GoCell<Option<String>>>, cmd: Arc<GoCell<Option<exec_Cmd>>>| {
        let mut lines_closure_clone = lines_closure_clone.clone();
        let mut line = Arc::new(GoCell::new(Some(String::default())));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = lines_closure_clone.clone(); let __append_value = line.clone(); let mut __appended: Vec<Arc<GoCell<Option<String>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *lines_closure_clone.lock().unwrap() = __slice_header; };
        wait_closure_clone.add(1);
        let cmd_thread = cmd.clone(); let line_thread = line.clone(); let name_thread = name.clone(); let running_thread = running.clone(); let wait_thread = wait.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wait_defer_captured = wait_thread.clone(); __defer_stack.push(Box::new(move || {
        wait_defer_captured.done();
    }));;
        { let __send_chan = &running_thread; let __send_value = true; __send_chan.send(__send_value); };
        { let new_val = { let __go_rhs_1 = outcome(cmd_thread.clone()); let __go_binary_value = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*name_thread.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", ": ".to_string()));
            __s.push_str(&format!("{}", { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        }; __go_binary_value }; *line_thread.lock().unwrap() = Some(new_val); };;
        running_thread.recv().unwrap_or_default();;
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
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync>)));
    { let __range_holder = signals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter() {
        let t = &t.__go_value_clone();
        if stops({ let __arg = { let __field = s.sig.clone(); __field }; let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: Option<os_Signal> = __arg_guard.as_ref().map(|__v| (*__v).clone().into()); __converted }; Arc::new(GoCell::new(__converted)) }, Arc::new(GoCell::new(Some({ let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))) {
        continue
    }
        { let __call_arg1 = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ({ let __go_arg = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, { let __go_arg = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg })); {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*s.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s.push_str(&format!("{}", ", ".to_string()));
            __s.push_str(&format!("{}", (*t.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s
        }))),
        __call_arg1
    )
} };
        {
        let mut how = Arc::new(GoCell::new(Some(format!("{}{}", "a child after ".to_string(), (*t.name.lock().unwrap().as_ref().unwrap()).clone()))));;
        if {
            let __go_cond_0 = ends_a_shell_everywhere({ let __arg = { let __field = s.sig.clone(); __field }; let __converted = { let __arg_guard = __arg.lock().unwrap(); let __converted: Option<os_Signal> = __arg_guard.as_ref().map(|__v| (*__v).clone().into()); __converted }; Arc::new(GoCell::new(__converted)) });
            if __go_cond_0 {
                true
            } else {
                let __go_cond_1 = {
                    let __go_cond_2 = {
                        let __go_cond_3 = strings::has_prefix(Arc::new(GoCell::new(Some({ let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some("ignore".to_string()))));
                        if __go_cond_3 {
                            let __go_cond_4 = { let __tmp_x = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "ignore, notify".to_string(); __tmp_x != __tmp_y };
                            __go_cond_4
                        } else {
                            false
                        }
                    };
                    if __go_cond_2 {
                        let __go_cond_5 = { let __tmp_x = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "ignore, notify, stop".to_string(); __tmp_x != __tmp_y };
                        __go_cond_5
                    } else {
                        false
                    }
                };
                __go_cond_1
            }
        } {
            { let __call_arg1 = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ({ let __go_arg = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, how.clone())); {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*s.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s.push_str(&format!("{}", ", ".to_string()));
            __s.push_str(&format!("{}", { let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        }))),
        __call_arg1
    )
} };;
        }
    }
        { let __call_arg1 = exec::command("/bin/sh".to_string(), ("-c".to_string(), {
            let mut __s = String::new();
            __s.push_str(&format!("{}", "trap \"\" ".to_string()));
            __s.push_str(&format!("{}", (*s.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s.push_str(&format!("{}", "; exec \"$0\" \"$1\" \"$2\"".to_string()));
            __s
        }, { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, { let __go_arg = { let __selector_holder = s.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, { let __go_arg = { let __selector_holder = t.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg })); {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*s.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s.push_str(&format!("{}", ", ignored by the parent, ".to_string()));
            __s.push_str(&format!("{}", (*t.name.lock().unwrap().as_ref().unwrap()).clone()));
            __s
        }))),
        __call_arg1
    )
} };
    } }
    } }
    { let __range_holder = told.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for t in __range_values.iter() {
        let t = &t.__go_value_clone();
        let mut how = Arc::new(GoCell::new(Some(format!("{}{}", "a closed standard output, ".to_string(), (*t.name.lock().unwrap().as_ref().unwrap()).clone()))));
        let mut cmd = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("PIPE".to_string(), how.clone()));
        let (mut read, mut write, _) = os::pipe();
        { let __recv = read.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; let __result = unsafe { &mut *__recv_ptr }.close(); __result };
        { let __iface_handle = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = write.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn io::r#mod::Writer + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*cmd.lock().unwrap().as_mut().unwrap()).stdout.lock().unwrap() = __iface_value.map(|__io| go2rust_stdlib_stubs::GoStubWriter::__go_from_fn({ let __io = std::sync::Mutex::new(__io); move |__data: &[u8]| { let _ = __io.lock().unwrap().write(Arc::new(GoCell::new(Some(Vec::from(__data))))); } })); };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", "PIPE, ".to_string(), { let __v = (*how.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))),
                cmd.clone()
            )
        };
    } }
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("signal 0".to_string()))),
            exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("0".to_string(), "ignore".to_string()))
        )
    };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<exec_Cmd>>>) -> () + Send + Sync> = start.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("a closed pipe".to_string()))),
            exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("PIPE".to_string(), "a closed pipe".to_string()))
        )
    };
    wait.wait();
    { let __range_holder = lines.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for l in __range_values.iter() {
        {
        let (mut onLinux, mut ok) = { let __map = { let __map_holder = onAMac.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v })) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(String::new()))), false) } };;
        if ok && false {
            println!("{}", format!("{}", format!("{}{}", (*strings::trim_suffix(strings::trim_suffix(Arc::new(GoCell::new(Some({ let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }))), Arc::new(GoCell::new(Some("; exit status 2".to_string())))), Arc::new(GoCell::new(Some("goes on; <nil>".to_string())))).lock().unwrap().as_ref().unwrap()), { let __v = (*onLinux.lock().unwrap().as_ref().unwrap()).clone(); __v })));;
            continue;
        }
    }
        println!("{}", format!("{}", { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    } }
    if true {
        on_linux_only();
    }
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


#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub name: Arc<GoCell<Option<String>>>,
    pub tell: Arc<GoCell<Option<Arc<dyn Fn(GoChannel<os_Signal>, Arc<GoCell<Option<os_Signal>>>) -> () + Send + Sync>>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.tell.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            tell: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            tell: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct3 {
    pub sig: Arc<GoCell<Option<i64>>>,
    pub nothing: Arc<GoCell<Option<String>>>,
    pub notify: Arc<GoCell<Option<String>>>,
    pub stop: Arc<GoCell<Option<String>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.sig.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.nothing.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_1 = { let __guard = self.notify.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_2 = { let __guard = self.stop.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            sig: __go_clone_0_0,
            nothing: __go_clone_1_0,
            notify: __go_clone_1_1,
            stop: __go_clone_1_2,
        }
    }
}


impl Default for AnonymousStruct3 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_1 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_2 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            sig: __go_default_0_0,
            nothing: __go_default_1_0,
            notify: __go_default_1_1,
            stop: __go_default_1_2,
        }
    }
}

impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.sig.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.nothing.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.notify.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.stop.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
