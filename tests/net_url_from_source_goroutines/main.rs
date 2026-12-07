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
use std::fmt::{Display};
use std::sync::{Arc};
use std::thread;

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

struct GoPointerError<T> {
    handle: Arc<GoCell<Option<T>>>,
}

impl<T> GoPointerError<T> {
    fn new(handle: Arc<GoCell<Option<T>>>) -> Self { Self { handle } }
}

impl<T: std::fmt::Display> std::fmt::Display for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.handle.lock().unwrap();
        match guard.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => Ok(()),
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Debug for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl<T: std::fmt::Display + Send + Sync + 'static> std::error::Error for GoPointerError<T> {}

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

// An error that wraps others: fmt.Errorf with %w, or errors.Join. many is
// true when it wraps more than one, and then errors.Unwrap does not see it.
#[derive(Debug)]
struct GoWrapError {
    msg: String,
    wrapped: Vec<Arc<dyn StdError + Send + Sync>>,
    many: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}

fn go_error_wrap(msg: String, wrapped: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Arc<dyn StdError + Send + Sync> {
    let many = wrapped.len() > 1;
    Arc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Arc<dyn StdError + Send + Sync>
}

fn go_errors_join(errs: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let errs: Vec<Arc<dyn StdError + Send + Sync>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Arc::new(GoWrapError { msg, wrapped: errs, many: true }) as Arc<dyn StdError + Send + Sync>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Arc<dyn StdError + Send + Sync>>) -> Vec<Arc<dyn StdError + Send + Sync>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        if let Some(__v) = e.downcast_ref::<net_url::r#mod::Error>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Arc<dyn StdError + Send + Sync>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = Vec::new();
        if let Some(__v) = e.downcast_ref::<net_url::r#mod::Error>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::EscapeError>(), target.downcast_ref::<net_url::r#mod::EscapeError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::InvalidHostError>(), target.downcast_ref::<net_url::r#mod::InvalidHostError>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::Error>(), target.downcast_ref::<net_url::r#mod::Error>()) { return Arc::ptr_eq(&__a.op, &__b.op); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<net_url::r#mod::Error>>(), target.downcast_ref::<GoPointerError<net_url::r#mod::Error>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<net_url::r#mod::Error>>(), target.downcast_ref::<net_url::r#mod::Error>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.op, &__b.op)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<net_url::r#mod::Error>(), target.downcast_ref::<GoPointerError<net_url::r#mod::Error>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.op, &__b.op)); }
    false
}

fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::net_url::__go_init_all();
    ::path::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let (mut u, mut err) = net_url::parse(Arc::new(GoCell::new(Some("https://alice:s3cret@example.com:8443/a/b%20c/../d?x=1&y=two&x=3#frag".to_string()))));
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        return;
    }
    { let __go_print_arg_1 = { let __recv = u.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.hostname(); __result }; let __go_print_arg_2 = { let __recv = u.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.port(); __result }; let __go_print_value = println!("{} {} {} {}", format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).scheme.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).host.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let __go_print_arg_3 = { let __recv = u.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.escaped_path(); __result }; let __go_print_value = println!("{} {} {}", format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).raw_path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_3.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    println!("{} {}", format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).raw_query.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).fragment.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    println!("{}", format!("{}", (*net_url::__go_nil_recv_userinfo_username({ let __field = (*u.lock().unwrap().as_ref().unwrap()).user.clone(); __field }).lock().unwrap().as_ref().unwrap())));
    let (mut pw, mut ok) = net_url::__go_nil_recv_userinfo_password({ let __field = (*u.lock().unwrap().as_ref().unwrap()).user.clone(); __field });
    println!("{} {}", format!("{}", { let __v = (*pw.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok));
    println!("{}", format!("{}", (*{ let __recv = u.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*net_url::__go_nil_recv_u_r_l_redacted(u.clone()).lock().unwrap().as_ref().unwrap())));
    let mut q = { let __recv = u.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.query(); __result };
    let mut keys = Arc::new(GoCell::new(Some({ let mut v: Vec<String> = (0..({ let __named_map_holder = q.clone(); let __named_map_guard = __named_map_holder.lock().unwrap(); let __map_holder = __named_map_guard.as_ref().map(|__v| __v.0.clone()); std::mem::drop(__named_map_guard); __map_holder.as_ref().map(|__map_holder| { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }).unwrap_or(0) }) as usize).map(|_| "".to_string()).collect(); v.truncate((0) as usize); v })));
    for (k, _) in { let __range_holder = { let __named_map_holder = q.clone(); let __named_map_guard = __named_map_holder.lock().unwrap(); let __map_holder = __named_map_guard.as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); std::mem::drop(__named_map_guard); __map_holder }; let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = keys.clone(); let __append_value = k.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *keys.lock().unwrap() = __slice_header; };
    }
    sort::strings(keys.clone());
    { let __range_holder = keys.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for k in __range_values.iter() {
        { let __go_print_arg_4 = { let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some((*k).clone())))); __result }; let __go_print_value = println!("{} {} {}", format!("{}", k), format!("{}", format_slice(&{ let __map = { let __map_holder = { let __named_map = q.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(k)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) })), format!("{}", { let __v = (*__go_print_arg_4.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    } }
    { let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.set(Arc::new(GoCell::new(Some("z".to_string()))), Arc::new(GoCell::new(Some("a b&c".to_string())))); __result };
    { let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some("x".to_string()))), Arc::new(GoCell::new(Some("5".to_string())))); __result };
    { let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.del(Arc::new(GoCell::new(Some("y".to_string())))); __result };
    println!("{} {}", format!("{}", (*{ let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.encode(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = q.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("y".to_string())))); __result }));
    let (mut base, _) = net_url::parse(Arc::new(GoCell::new(Some("http://example.com/dir/page.html".to_string()))));
    for r#ref in &vec!["other.html".to_string(), "../up".to_string(), "/root".to_string(), "?q=1".to_string(), "//cdn.example.org/x".to_string()] {
        let (mut r, _) = net_url::parse(Arc::new(GoCell::new(Some((*r#ref).clone()))));
        println!("{}", format!("{}", { let __text = match { let __pointee = (*{ let __recv = base.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.resolve_reference(r.clone()); __result }.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }));
    }
    println!("{} {}", format!("{}", (*net_url::query_escape(Arc::new(GoCell::new(Some("a b/c?d=e&f".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*net_url::path_escape(Arc::new(GoCell::new(Some("a b/c?d".to_string())))).lock().unwrap().as_ref().unwrap())));
    let (mut s, __tmp_1) = net_url::query_unescape(Arc::new(GoCell::new(Some("a%20b+c%2F".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    println!("{} {}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let (__tmp_0, __tmp_1) = net_url::query_unescape(Arc::new(GoCell::new(Some("bad%zz".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut ee: Arc<GoCell<Option<net_url::r#mod::EscapeError>>> = Arc::new(GoCell::new(Some(net_url::r#mod::EscapeError(Arc::new(GoCell::new(Some(String::new())))))));
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(__as_value) = __as_err.downcast_ref::<net_url::r#mod::EscapeError>() { __as_found = Some(__as_value.clone()); break; } } match __as_found { Some(__as_value) => { *ee.lock().unwrap() = Some(__as_value); true } None => false } }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some((*(*ee.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())));
    { let (__tmp_0, __tmp_1) = net_url::parse(Arc::new(GoCell::new(Some("http://[::1".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut ue: Arc<GoCell<Option<net_url::r#mod::Error>>> = Arc::new(GoCell::new(None));
    if (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<net_url::r#mod::Error>>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<net_url::r#mod::Error>() { __as_found = Some(Arc::new(GoCell::new(Some(__as_value.clone())))); break; } } match __as_found { Some(new_val) => { ue = new_val; true } None => false } }))).lock().unwrap().as_ref().unwrap()) {
        println!("{} {}", format!("{}", (*{ let __field = (*ue.lock().unwrap().as_ref().unwrap()).op.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*ue.lock().unwrap().as_ref().unwrap()).u_r_l.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    }
    let (mut vals, __tmp_1) = net_url::parse_query(Arc::new(GoCell::new(Some("a=1&b=2&a=3&c".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    { let __go_print_arg_5 = { let __recv = vals.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some("b".to_string())))); __result }; let __go_print_arg_6 = { let __recv = vals.clone(); let __recv_ptr: *const net_url::r#mod::Values = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::Values }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("c".to_string())))); __result }; let __go_print_value = println!("{} {} {} {}", format!("{}", format_slice(&{ let __map = { let __map_holder = { let __named_map = vals.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) })), format!("{}", { let __v = (*__go_print_arg_5.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_6), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); __go_print_value };
    let mut u2 = Arc::new(GoCell::new(Some(net_url::r#mod::URL {
        scheme: Arc::new(GoCell::new(Some("https".to_string()))),
        host: Arc::new(GoCell::new(Some("go.dev".to_string()))),
        path: Arc::new(GoCell::new(Some("/doc/a b".to_string()))),
        raw_query: {
            let __recv = net_url::r#mod::Values(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<String>>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(vec!["v 1".to_string(), "v2".to_string()]))))])))));
            let __result = __recv.encode();
            __result
        },
        ..Default::default()
    })));
    println!("{}", format!("{}", { let __text = match { let __pointee = (*u2.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }));
    println!("{} {} {}", format!("{}", (*{ let __recv = u2.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.request_u_r_i(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = u2.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.is_abs(); __result }), format!("{}", (*{
        let __recv = { let __recv = u2.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.join_path(Arc::new(GoCell::new(Some(vec!["x".to_string(), "../y".to_string()])))); __result };
        let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL };
        let __result = unsafe { &*__recv_ptr }.string();
        __result
    }.lock().unwrap().as_ref().unwrap())));
    let (mut m, _) = net_url::parse(Arc::new(GoCell::new(Some("mailto:someone@example.com".to_string()))));
    { let __go_print_arg_7 = { let __recv = m.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.is_abs(); __result }; let __go_print_value = println!("{} {} {}", format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).scheme.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).opaque.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", __go_print_arg_7)); __go_print_value };
    println!("{}", format!("{}", (*net_url::__go_nil_recv_userinfo_string(net_url::user_password(Arc::new(GoCell::new(Some("bob".to_string()))), Arc::new(GoCell::new(Some("p@ss".to_string()))))).lock().unwrap().as_ref().unwrap())));
    let mut refs = Arc::new(GoCell::new(Some(vec!["a?x=1".to_string(), "/b#f".to_string(), "../c?y=2&y=3".to_string()])));
    let mut resolved = Arc::new(GoCell::new(Some(vec!["".to_string(); (({ let __len = (*refs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize])));
    let mut wg = WaitGroup::new();
    { let __range_holder = refs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, r#ref) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        wg.add(1);
        let base_thread = base.clone(); let i_thread = i.clone(); let ref_thread = r#ref.clone(); let resolved_thread = resolved.clone(); let wg_thread = wg.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
        let (mut r, mut err) = net_url::parse(Arc::new(GoCell::new(Some(ref_thread.clone()))));;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        { let __idx = (i_thread) as usize; let __rhs = (*Arc::new(GoCell::new(Some(format!("{}", err.lock().unwrap().as_ref().unwrap())))).lock().unwrap().as_ref().unwrap()).clone(); (*resolved_thread.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    };
        { let __idx = (i_thread) as usize; let __rhs = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*{
                let __recv = { let __recv = base_thread.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.resolve_reference(r.clone()); __result };
                let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL };
                let __result = unsafe { &*__recv_ptr }.string();
                __result
            }.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", " ".to_string()));
            __s.push_str(&format!("{}", (*{
                let __recv = { let __recv = r.clone(); let __recv_ptr: *const net_url::r#mod::URL = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const net_url::r#mod::URL }; let __result = unsafe { &*__recv_ptr }.query(); __result };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).encode();
                __result
            }.lock().unwrap().as_ref().unwrap())));
            __s
        }; (*resolved_thread.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };;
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
    } }
    wg.wait();
    { let __range_holder = resolved.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        println!("{}", format!("{}", s));
    } }
}