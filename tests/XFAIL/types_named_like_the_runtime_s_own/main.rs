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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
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
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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

pub(crate) const USAGE: &'static str = "usage: named [flags]\n\n\t-v\tsay \"more\"\n\t-q\tsay r\"less\"# and \\n is two characters\n";


pub(crate) const HIDDEN: &'static str = "a tab\tand\na zero\u{200b}width space";


pub const SLICE: &'static str = "a constant";


pub type step_ = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (i64, step_) + Send + Sync>>>>;


pub fn map__int__int(s: Arc<GoCell<Option<Vec<i64>>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<i64>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut out = Arc::new(GoCell::new(Some({ let mut v: Vec<i64> = (0..(({ let __len = (*s.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize).map(|_| 0i64).collect(); v.truncate((0) as usize); v })));
    { let __range_holder = s.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = out.clone(); let __append_value = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(x)))
            )
        }; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *out.lock().unwrap() = __slice_header; };
    } }
    return out.clone();
}

pub fn map__string__string(s: Arc<GoCell<Option<Vec<String>>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut out = Arc::new(GoCell::new(Some({ let mut v: Vec<String> = (0..(({ let __len = (*s.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize).map(|_| "".to_string()).collect(); v.truncate((0) as usize); v })));
    { let __range_holder = s.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = out.clone(); let __append_value = (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some((*x).clone())))
            )
        }.lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *out.lock().unwrap() = __slice_header; };
    } }
    return out.clone();
}

pub fn func(n: Arc<GoCell<Option<i64>>>) -> i64 {
    return { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x * __tmp_y };
}

pub fn first(n: Arc<GoCell<Option<i64>>>) -> (i64, step_) {
    return (
        { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y },
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> (i64, step_) { second(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (i64, step_) + Send + Sync>)))
    );
}

pub fn second(n: Arc<GoCell<Option<i64>>>) -> (i64, step_) {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x > __tmp_y } {
        return ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(None)));
    }
    return (
        { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x * __tmp_y },
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> (i64, step_) { first(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (i64, step_) + Send + Sync>)))
    );
}

pub fn local(n: Arc<GoCell<Option<i64>>>) -> i64 {
    type Map = AnonymousStruct1;
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Map>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(Map { n: Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))))]))));
    return (*{ let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) }.n.lock().unwrap().as_ref().unwrap());
}

pub fn generic__int__string(m: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<String>>>>>>>, k: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, bool) {
    let (mut v, mut ok) = { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v })) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(String::new()))), false) } };
    return ({ let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }, ok);
}

pub fn size(n: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut word: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));

    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x < __tmp_y } {
            return (
                Arc::new(GoCell::new(Some("".to_string()))),
                { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("negative: {}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v })))))); __arg_value }
            );
        } else if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x < __tmp_y } {
            return (Arc::new(GoCell::new(Some("small".to_string()))), Arc::new(GoCell::new(None)));
        } else {
            { let new_val = "large".to_string(); *word.lock().unwrap() = Some(new_val); };
            return (word.clone(), err.clone());
        }
}

pub fn kind(mut x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = x.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "int ".to_string()), format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        if { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "".to_string(); __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some("empty".to_string())));
    } else {
        return { let __owned = x.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    };
    }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
}

pub fn digit(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(["zero".to_string(), String::new(), "two".to_string()]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })))
}

pub fn spelled(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    { let _switch_val = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == (1) {
            return Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some([String::new(), "one".to_string()]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })));
        } else {
            return digit(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        }
    }
}

pub fn late(n: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut out: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut out_defer_captured = out.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut out_defer_captured = out_defer_captured.clone();
        { let mut guard = out_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        {
        { let new_val = n.lock().unwrap().as_ref().unwrap().clone(); *out.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*out.lock().unwrap().as_ref().unwrap());
    }
    }
        {
        { let new_val = -(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v })); *out.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*out.lock().unwrap().as_ref().unwrap());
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
            (*out.lock().unwrap().as_ref().unwrap())
        }
    }
}

pub fn ready(ch: GoChannel<i64>) -> i64 {
    {
    let __go_select_channel_0 = ch.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let v = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut v = Arc::new(GoCell::new(Some(v)));
            return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
        }
        return -(1);
    }
    unreachable!();
    }
}

pub fn bounds(s: Arc<GoCell<Option<Vec<i64>>>>, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut out: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut out_defer_captured = out.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut out_defer_captured = out_defer_captured.clone();
        { let new_val = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *out_defer_captured.lock().unwrap() = __moved_val; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
        { let new_val = Arc::new(GoCell::new(Some(format!("{}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
            let __seq_holder = s.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))))))))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *out.lock().unwrap() = __moved_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return out.clone();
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
            out.clone()
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_named_kit::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    print!("{}", format!("{}", USAGE));
    println!("{} {} {}", format!("{}", USAGE.len()), format!("{}", HIDDEN.len()), format!("{}", strings::count(Arc::new(GoCell::new(Some("a tab\tand\na zero\u{200b}width space".to_string()))), Arc::new(GoCell::new(Some("\n".to_string()))))));
    println!("{} {}", format!("{}", format_slice(&map__int__int(
        Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64]))),
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { func(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)))
    ))), format!("{}", SLICE));
    println!("{}", format!("{}", format_slice(&map__string__string(
        Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()]))),
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { strings::to_upper(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))
    ))));
    let (mut n, mut s) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(GoFuncValue::go_func_value(&(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> (i64, step_) { first(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (i64, step_) + Send + Sync>))))))));
    while { let __nil_result = (*s.lock().unwrap()).is_some(); __nil_result } {
        { let (__tmp_0, __tmp_1) = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> (i64, step_) + Send + Sync> = s.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        }; *n.lock().unwrap() = Some(__tmp_0); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *s.lock().unwrap() = __moved_tmp_1; };
        println!("{} {}", format!("{}", "step".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
    let mut m = Arc::new(GoCell::new(Some(example_com_named_kit::r#mod::Map { of: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<example_com_named_kit::r#mod::Slice>>>>::from([("x".to_string(), Arc::new(GoCell::new(Some(example_com_named_kit::r#mod::Slice(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))))))))])))), ..Default::default() })));
    let mut f: example_com_named_kit::r#mod::Func = Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<example_com_named_kit::r#mod::Slice>>>| -> Arc<GoCell<Option<example_com_named_kit::r#mod::Map>>> {
        Arc::new(GoCell::new(Some(example_com_named_kit::r#mod::Map { of: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<example_com_named_kit::r#mod::Slice>>>>::from([("s".to_string(), Arc::new(GoCell::new(Some({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }.clone()))))])))), ..Default::default() })))
    }) as Arc<dyn Fn(Arc<GoCell<Option<example_com_named_kit::r#mod::Slice>>>) -> Arc<GoCell<Option<example_com_named_kit::r#mod::Map>>> + Send + Sync>)));
    { let __go_print_arg_1 = { let __recv = m.clone(); let __recv_ptr: *const example_com_named_kit::r#mod::Map = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_named_kit::r#mod::Map }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __go_print_arg_2 = {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<example_com_named_kit::r#mod::Slice>>>) -> Arc<GoCell<Option<example_com_named_kit::r#mod::Map>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some({ let __arg_value = example_com_named_kit::r#mod::Slice(Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = { let __map = { let __map_holder = (*m.lock().unwrap().as_ref().unwrap()).of.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"x".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Arc::new(GoCell::new(Some(Default::default())))) }.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = (1) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })))); __arg_value })))
    )
}; let __go_print_arg_3 = example_com_named_kit::sum({ let __slice_header = GoSliceHeader::go_slice_header(&({ let __named_slice = { let __map = { let __map_holder = (*m.lock().unwrap().as_ref().unwrap()).of.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"x".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Arc::new(GoCell::new(Some(Default::default())))) }.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })); Arc::new(GoCell::new(__slice_header)) }); let __go_print_value = println!("{} {} {} {}", format!("{}", { let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_1), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_3)); __go_print_value };
    println!("{}", format!("{}", local(Arc::new(GoCell::new(Some(3))))));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = generic__int__string(
        Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<String>>>>::from([(1i64, Arc::new(GoCell::new(Some("one".to_string()))))])))),
        Arc::new(GoCell::new(Some(1)))
    );
    println!("{} {}", format!("{}", { let __v = (*__go_mv_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_mv_1_1));
    let (mut __go_mv_2_0, mut __go_mv_2_1) = size(Arc::new(GoCell::new(Some(-1))));
    println!("{} {}", format!("{}", { let __v = (*__go_mv_2_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match __go_mv_2_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let (mut __go_mv_3_0, mut __go_mv_3_1) = size(Arc::new(GoCell::new(Some(1))));
    println!("{} {}", format!("{}", { let __v = (*__go_mv_3_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match __go_mv_3_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let (mut __go_mv_4_0, mut __go_mv_4_1) = size(Arc::new(GoCell::new(Some(100))));
    println!("{} {}", format!("{}", { let __v = (*__go_mv_4_0.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match __go_mv_4_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    println!("{} {} {} {}", format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new("".to_string()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new("text".to_string()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(1.5) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", (*spelled(Arc::new(GoCell::new(Some(0)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*spelled(Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*spelled(Arc::new(GoCell::new(Some(2)))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = 6; let __tmp_y = 2; __tmp_x * __tmp_y }));
    println!("{} {}", format!("{}", late(Arc::new(GoCell::new(Some(2))))), format!("{}", late(Arc::new(GoCell::new(Some(-2))))));
    let mut ch = GoChannel::<i64>::new_buffered(1 as usize);
    println!("{}", format!("{}", ready(ch.clone())));
    { let __send_chan = &ch; let __send_value = 7; __send_chan.send(__send_value); }
    println!("{}", format!("{}", ready(ch.clone())));
    let mut s = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut array: Arc<GoCell<Option<[i64; 4]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 4, _>(|_| 0))));
    {
        let _dst_start = (1) as usize;
        let _dst_len = (*array.lock().unwrap().as_ref().unwrap()).len() - _dst_start;
        let _src = { let __copy_src_holder = s.clone(); let __copy_src_guard = __copy_src_holder.lock().unwrap(); __copy_src_guard.as_ref().map(|__s| __s.to_vec()).unwrap_or_default() };
        let _n = std::cmp::min(_dst_len, _src.len());
        for _i in 0.._n {
            (*array.lock().unwrap().as_mut().unwrap())[_dst_start + _i] = _src[_i].clone();
        }
        Arc::new(GoCell::new(Some(_n as i64)))
    };
    let mut word = Arc::new(GoCell::new(Some("h\u{e9}llo".to_string())));
    println!("{} {} {} {} {} {} {} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (2) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", format_slice(&Arc::new(GoCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = (1) as usize; let __high = (2) as usize; let __max = (3) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))), format!("{}", format_slice(&Arc::new(GoCell::new(Some({ let __array_cell = array.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, (3) as usize, 4) }))))), format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = (array.clone()).clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.len()).unwrap_or(0);
        let mut __seq = (*__seq_guard.as_ref().unwrap()).clone();
        std::mem::drop(__seq_guard);
        let __low = (2) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        let _slice = &__seq[__low..__high];
        let mut _v = Vec::with_capacity((__max - __low) as usize);
        _v.extend_from_slice(_slice);
        _v
    }))))), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*word.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; let __high = (3) as usize; __s[__low..__high].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*word.lock().unwrap().as_ref().unwrap()).clone()); let __low = (3) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())));
    let mut low = Arc::new(GoCell::new(Some(1 as u8)));
    println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = s.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = ({ let __v = (*low.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*word.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __v = (*low.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", (*bounds(s.clone(), Arc::new(GoCell::new(Some(2))), Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*bounds(s.clone(), Arc::new(GoCell::new(Some(-1))), Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*bounds(s.clone(), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(9)))).lock().unwrap().as_ref().unwrap())));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub n: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
