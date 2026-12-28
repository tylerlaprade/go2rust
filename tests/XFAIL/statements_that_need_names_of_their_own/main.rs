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
use std::thread;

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
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn format_any_slice_values(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    let __header = { let guard = slice.lock().unwrap(); (*guard).clone() };
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.iter().map(|v| format_any(v.as_ref())).collect();
        formatted.join(" ")
    } else {
        String::new()
    }
}

fn format_any_slice(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format!("[{}]", format_any_slice_values(slice))
}

fn format_any_variadic(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format_any_slice_values(slice)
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

#[derive(Debug, Clone)]
pub struct counter {
    pub n: Arc<GoCell<Option<i64>>>,
    pub seen: Arc<GoCell<Option<Vec<String>>>>,
}

impl counter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.seen.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
            seen: __go_clone_1_0,
        }
    }
}


impl Default for counter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            n: __go_default_0_0,
            seen: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for counter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.seen));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait shower: std::fmt::Display + Any {
    fn __go_clone_box_shower(&self) -> Box<dyn shower + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shower(&self, other: &(dyn shower + Send + Sync)) -> bool;
    fn show(&self, label: Arc<GoCell<Option<String>>>);
}

impl Clone for Box<dyn shower + Send + Sync> {
    fn clone(&self) -> Self {
        shower::__go_clone_box_shower(self.as_ref())
    }
}

impl counter {
    pub fn add(&mut self, by: Arc<GoCell<Option<i64>>>) -> i64 {
        { let __target = self.n.clone(); let __rhs = (*by.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn show(&self, label: Arc<GoCell<Option<String>>>) {
        println!("{} {} {}", format!("{}", { let __v = (*label.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*self.n.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice(&self.seen.clone())));
    }

    pub fn closures(&self, times: Arc<GoCell<Option<i64>>>) -> i64 {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut total: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

        let mut __self = self.__go_value_clone();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for c in 0..(({ let __range_len = { let __v = (*times.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        let mut c_defer_captured = __self.clone(); let mut total_defer_captured = total.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut total_defer_captured = total_defer_captured.clone();
        { let __rhs = c_defer_captured; let mut guard = total_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
    }
            let mut c_defer_captured = __self.clone(); let mut total_defer_captured = total.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut c_defer_captured = c_defer_captured.clone();
        let mut total_defer_captured = total_defer_captured.clone();
        { let __rhs = { let __v = c_defer_captured.n.clone(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }; let mut guard = total_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut total_closure_clone = total.clone(); {
                let mut c = Arc::new(GoCell::new(Some("shadow".to_string())));
                let mut c_defer_captured = c.clone(); let mut total_defer_captured = total_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut total_defer_captured = total_defer_captured.clone();
        { let __rhs = ({ let __len = (*c.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64; let mut guard = total_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            }
            let c_closure_clone_state = Arc::new(GoCell::new(Some(__self.clone()))); let c_closure_clone_state_capture = c_closure_clone_state.clone(); let mut c_closure_clone = __self.clone(); let mut total_closure_clone = total.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut c_closure_clone = c_closure_clone.clone();
        let mut total_closure_clone = total_closure_clone.clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = c_closure_clone.seen.clone(); let __append_value = "x".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *c_closure_clone.seen.lock().unwrap() = __slice_header; };
        { let mut guard = total_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        *c_closure_clone_state_capture.lock().unwrap() = Some(c_closure_clone.clone());
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };; __self = { let __guard = c_closure_clone_state.lock().unwrap(); __guard.as_ref().unwrap().clone() };
            for i in 0..((2) as i64) {
        let mut c_closure_clone = __self.clone(); let i_closure_clone = i.clone(); let mut total_closure_clone = total.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut c_closure_clone = c_closure_clone.clone();
        let mut total_closure_clone = total_closure_clone.clone();
        { let __rhs = { let __tmp_x = (*c_closure_clone.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = i_closure_clone; __tmp_x + __tmp_y }; let mut guard = total_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
            {
        { let new_val = { let __tmp_x = { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100; __tmp_x * __tmp_y }; *total.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*total.lock().unwrap().as_ref().unwrap());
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
                (*total.lock().unwrap().as_ref().unwrap())
            }
        }
    }
}

impl shower for counter {
    fn show(&self, label: Arc<GoCell<Option<String>>>) {
        counter::show(self, label)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shower(&self, other: &(dyn shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<counter>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct counterPtr(pub Arc<GoCell<Option<counter>>>);

impl std::fmt::Display for counterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl shower for counterPtr {
    fn show(&self, label: Arc<GoCell<Option<String>>>) {
        let __recv_ptr: *const counter = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const counter };
        let __recv = unsafe { &*__recv_ptr };
        counter::show(__recv, label)
    }
    fn __go_clone_box_shower(&self) -> Box<dyn shower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn shower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shower(&self, other: &(dyn shower + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<counterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn two() -> (i64, Arc<GoCell<Option<String>>>) {
    (2, Arc::new(GoCell::new(Some("two".to_string()))))
}

pub fn three(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<String>>>, c: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut c = Arc::new(GoCell::new((*c.lock().unwrap()).clone()));
    println!("{} {} {}", format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_any_slice(&c)));
    return (
        { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y },
        { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from((*b.lock().unwrap().as_ref().unwrap()).clone()))))); __arg_value }
    );
}

pub fn pass(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<String>>>) {
    println!("{} {} {}", format!("{}", "pass".to_string()), format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn widened() -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    let (mut __go_mv_1_0, mut __go_mv_1_1) = two();
    return (Arc::new(GoCell::new(Some(Box::new(__go_mv_1_0) as Box<dyn Any + Send + Sync>))), { let __arg_value = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = __go_mv_1_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>))); __arg_value });
}

/// Go's variables have the names the translator gives its own.
pub fn crowded(mut r_: Arc<GoCell<Option<i64>>>, mut r1: Arc<GoCell<Option<i64>>>, mut v1: Arc<GoCell<Option<i64>>>, mut v2: Arc<GoCell<Option<i64>>>, mut f1: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut tag1: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut arg1, mut value, mut by, mut old, mut ch1, mut x1, mut p1, mut got1) = (Arc::new(GoCell::new(Some(10i64))), Arc::new(GoCell::new(Some(20i64))), Arc::new(GoCell::new(Some(30i64))), Arc::new(GoCell::new(Some(40i64))), Arc::new(GoCell::new(Some(50i64))), Arc::new(GoCell::new(Some(60i64))), Arc::new(GoCell::new(Some(70i64))), Arc::new(GoCell::new(Some(80i64))));
        let (mut r2, mut v3, mut v4, mut t1, mut t2, mut arg2, mut a1_, mut case1) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))), Arc::new(GoCell::new(Some(3i64))), Arc::new(GoCell::new(Some(4i64))), Arc::new(GoCell::new(Some(5i64))), Arc::new(GoCell::new(Some(6i64))), Arc::new(GoCell::new(Some(7i64))), Arc::new(GoCell::new(Some(8i64))));
        let mut c = Arc::new(GoCell::new(Some(counter { n: Arc::new(GoCell::new(Some(0))), seen: Default::default() })));
        let mut __go_call_arg_1 = Arc::new(GoCell::new(Some({ let __v = (*c.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let __go_call_arg_1_defer_captured = { let __defer_receiver = (*__go_call_arg_1.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; __defer_stack.push(Box::new(move || {
        { let __recv = __go_call_arg_1_defer_captured.clone(); let __recv_ptr: *const counter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const counter }; let __result = unsafe { &*__recv_ptr }.show(Arc::new(GoCell::new(Some("deferred before".to_string())))); __result };
    }));
        __defer_stack.push(Box::new(move || {
        { let (__multi_arg_0, __multi_arg_1) = two(); pass(Arc::new(GoCell::new(Some(__multi_arg_0))), __multi_arg_1) };
    }));
        let r1_defer_captured = r1.clone(); let tag1_defer_captured = tag1.clone(); let __defer_arg_0 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))); __defer_stack.push(Box::new(move || {
        (move |r_: Arc<GoCell<Option<i64>>>| {
        println!("{} {} {} {}", format!("{}", "literal".to_string()), format!("{}", { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r1_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*tag1_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        })(__defer_arg_0);
    }));
        let mut s: Arc<GoCell<Option<Box<dyn shower + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(counterPtr(c.clone())) as Box<dyn shower + Send + Sync>)));
        let s_defer_captured = Arc::new(GoCell::new((*s.lock().unwrap()).clone())); if s_defer_captured.lock().unwrap().is_none() { panic!("runtime error: invalid memory address or nil pointer dereference"); } __defer_stack.push(Box::new(move || {
        { let __recv = (*s_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.show(Arc::new(GoCell::new(Some("through an interface".to_string())))); __result };
    }));
        let mut add = Arc::new(GoCell::new(Some({ let __recv = c.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let __recv_ptr: *mut counter = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut counter }; unsafe { &mut *__recv_ptr }.add(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> })));
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(5)))
            )
        };
        {
            let __tmp_0 = ({ let __v = (*value.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = { let __selector_holder = (*c.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            *(*c.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_0);
            *value.lock().unwrap() = Some(__tmp_1);
        };
        { let (__multi_arg_0, __multi_arg_1) = two(); pass(Arc::new(GoCell::new(Some(__multi_arg_0))), __multi_arg_1) };
        let mut counts = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
        { let __map_holder = counts.clone(); let __key = "a".to_string(); let __rhs = { let __tmp_x = { let __recv = c.clone(); let __recv_ptr: *mut counter = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut counter }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some(1)))); __result }; let __tmp_y = 2; __tmp_x * __tmp_y }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
        { let __map_holder = counts.clone(); let __key = { let __map_key_holder = strings::to_upper(Arc::new(GoCell::new(Some("b".to_string())))).clone(); let __map_key_guard = __map_key_holder.lock().unwrap(); let __cloned = (*__map_key_guard.as_ref().unwrap()).clone(); std::mem::drop(__map_key_guard); __cloned }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        let mut wide: Arc<GoCell<Option<[Box<dyn Any + Send + Sync>; 2]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| Box::new(GoNilAny) as Box<dyn Any + Send + Sync>))));
        { let (__tmp_0, __tmp_1) = two(); { let __idx = (0) as usize; (*wide.lock().unwrap().as_mut().unwrap())[__idx] = __tmp_0; } { let __idx = (1) as usize; (*wide.lock().unwrap().as_mut().unwrap())[__idx] = __tmp_1; } };
        { let __rhs = 1; let mut guard = v1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    { let _switch_val = { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == ({ let __v = (*r1.lock().unwrap().as_ref().unwrap()).clone(); __v }) || _switch_val == (2) {
            { let new_val = 2; *tag1.lock().unwrap() = Some(new_val); };
        } else {
            let mut v1 = Arc::new(GoCell::new(Some("inner".to_string())));
            { let new_val = ({ let __len = (*v1.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64; *tag1.lock().unwrap() = Some(new_val); };
        }
    }
        {
            let (mut v1, mut r_) = (Arc::new(GoCell::new(Some(1000i64))), Arc::new(GoCell::new(Some(2000i64))));
            { let __rhs = { let __tmp_x = { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let mut guard = tag1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        }
        {
        { let new_val = { let __tmp_x = { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x * __tmp_y }; *v2.lock().unwrap() = Some(new_val); };;
        if { let __tmp_x = { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x > __tmp_y } {
            { let mut guard = v2.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); };
        }
    }
        {
    let _ts_subject = Arc::new(GoCell::new(Some(Box::new((*v2.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let __rhs = (*x.lock().unwrap().as_ref().unwrap()); let mut guard = x1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let new_val = ({ let __len = (*x.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64; *x1.lock().unwrap() = Some(new_val); };;
    }
    }
        { let new_val = 0; *r1.lock().unwrap() = Some(new_val); };
    while { let __tmp_x = { let __v = (*r1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x < __tmp_y } {
        '__go_loop_1: {
        let mut r1 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*r1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x * __tmp_y })));
        { let __rhs = (*r1.lock().unwrap().as_ref().unwrap()); let mut guard = f1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        }
        { let mut guard = r1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        while { let __tmp_x = { let __v = (*r1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 6; __tmp_x < __tmp_y } {
        { let mut guard = r1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        let mut done = GoChannel::<i64>::new_buffered(1 as usize);
        let done_thread = done.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some({ let __arg_holder = got1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let __closure = move |got1: Arc<GoCell<Option<i64>>>| {
            { let __send_chan = &done_thread; let __send_value = { let __tmp_x = { let __v = (*got1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x * __tmp_y }; __send_chan.send(__send_value); };
        };
        __closure(__go_arg_0);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        {
    let __go_select_channel_0 = done.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let __go_recv_value_1 = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut __go_recv_value_1 = Arc::new(GoCell::new(Some(__go_recv_value_1)));
            { let new_val = __go_recv_value_1.lock().unwrap().as_ref().unwrap().clone(); *got1.lock().unwrap() = Some(new_val); };
            { let mut guard = got1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
        { let __send_chan = &done; let __send_value = 1; __send_chan.send(__send_value); }
        done.close();
        for _ in done.clone() {
        let mut ch1 = { let __owned = got1.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __rhs = (*ch1.lock().unwrap().as_ref().unwrap()); let mut guard = p1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*f1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*tag1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*arg1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*value.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*by.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*old.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*ch1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*x1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*p1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*got1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", format_map(&counts)), format!("{}", { let __array_holder = wide.clone(); let __array_guard = __array_holder.lock().unwrap(); let __text = format!("[{}]", __array_guard.as_ref().unwrap().iter().map(|__v| format_any(__v.as_ref())).collect::<std::vec::Vec<_>>().join(" ")); __text }));
        println!("{} {} {} {} {} {} {} {}", format!("{}", { let __v = (*r2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v3.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v4.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*t1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*t2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*arg2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*a1_.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*case1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        {
        { let new_val = { let __tmp_x = { let __v = (*tag1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*r_.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *tag1.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (*tag1.lock().unwrap().as_ref().unwrap());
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
            (*tag1.lock().unwrap().as_ref().unwrap())
        }
    }
}

pub fn numbers(r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) {
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    loop {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        } {
        return;
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn searched(limit: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<String>>>) {
    let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_1_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
    let mut __rf_result_1_1: Arc<GoCell<Option<[String; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| String::new()))));
    let mut __rf_done_1_closure_clone = __rf_done_1.clone(); let __rf_result_1_0_closure_clone = __rf_result_1_0.clone(); let __rf_result_1_1_closure_clone = __rf_result_1_1.clone(); let limit_closure_clone = limit.clone(); numbers(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<i64>>>| -> bool {
        let mut __rf_done_1_closure_clone = __rf_done_1_closure_clone.clone();
        let mut n = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x == __tmp_y } {
            return true;
        } else if { let __tmp_x = { let __bin_n = ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_n * __bin_n }; let __tmp_y = { let __v = (*limit_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
            {
                { let (__tmp_0, __tmp_1) = two(); { let __idx = (0) as usize; (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __tmp_0; } { let __idx = (0) as usize; (*__rf_result_1_1_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __tmp_1.lock().unwrap().take().unwrap_or_default(); } };
                { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
                return false;
            }
        }
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x > __tmp_y } {
        return false;
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>))));
    if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return (
            { let __seq = { let __seq_holder = __rf_result_1_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() },
            { let __arg_value = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = __rf_result_1_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))); __arg_value }
        );
    }
    three2(Arc::new(GoCell::new(Some({ let __arg_holder = limit.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn three2(n: Arc<GoCell<Option<i64>>>) -> (i64, Arc<GoCell<Option<String>>>) {
    return ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(Some("none".to_string()))));
}

pub fn jumped(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let mut s: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

    let mut i = Arc::new(GoCell::new(Some(0i64)));
    'again: loop {
        { let __rhs = ({ let __s = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
        {
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); };
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
            continue 'again;;
        }
    }
        {
        let _switch_val = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
        let mut _fallthrough = false;
        let mut _matched = false;
        if !_matched && (_switch_val == 3) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            { let __rhs = ("!".to_string()); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
            _fallthrough = true;
        }
        if !_matched && (_switch_val == 4) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            let (mut i, mut s) = (Arc::new(GoCell::new(Some(0i64))), Arc::new(GoCell::new(Some("hidden".to_string()))));
            {
                let __tmp_0 = &i;
                let __tmp_1 = &s;
            };
        }
        if !_matched || _fallthrough {
            _matched = true;
            _fallthrough = false;
            { let __rhs = ("?".to_string()); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
        }
    }
        return { let __owned = s.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    };
    unreachable!()
}

pub fn sideways(mut items: Arc<GoCell<Option<Vec<String>>>>, picked: Arc<GoCell<Option<[i64; 3]>>>) {
    let mut items = Arc::new(GoCell::new((*items.lock().unwrap()).clone()));
    let mut at = Arc::new(GoCell::new(Some(0i64)));
    let mut at_closure_clone = at.clone(); let mut next = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut at_closure_clone = at_closure_clone.clone();
        { let mut guard = at_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __tmp_x = { let __v = (*at_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
    {
        let __go_lhs_sequence_0 = items.clone();
        let __go_lhs_index_0 = ({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize;
        let __go_lhs_sequence_1 = items.clone();
        let __go_lhs_index_1 = ({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize;
        let __tmp_0 = { let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }) as usize].clone() };
        let __tmp_1 = "last".to_string();
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    { let __idx = ({ let __tmp_x = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; let __tmp_y = 3; __tmp_x % __tmp_y }) as usize; let __rhs = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; let mut __seq_guard = picked.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    { let __idx = ({ let __tmp_x = {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = next.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }; let __tmp_y = 3; __tmp_x % __tmp_y }) as usize; let mut __seq_guard = picked.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] - 1; }
    {
        let __tmp_0 = Arc::new(GoCell::new(Some([{ let __seq = { let __seq_holder = picked.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }, { let __seq = { let __seq_holder = picked.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }, { let __seq = { let __seq_holder = picked.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }])));
        let __tmp_1 = Arc::new(GoCell::new(Some({
            let __seq_holder = items.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = (1) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
        *picked.lock().unwrap() = __tmp_0.lock().unwrap().take();
        *items.lock().unwrap() = __tmp_1.lock().unwrap().take();
    };
    println!("{} {} {}", format!("{}", { let __v = (*at.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&items)), format!("{}", format_slice_values(&{ let __v = (*picked.lock().unwrap().as_ref().unwrap()).clone(); __v })));
}

pub fn endless() -> i64 {
    let mut n = Arc::new(GoCell::new(Some(0i64)));
    loop {
        {
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); };
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x > __tmp_y } {
            return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };;
        }
    }
    }
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        println!("{}", format!("{}", crowded(
            Arc::new(GoCell::new(Some(1))),
            Arc::new(GoCell::new(Some(2))),
            Arc::new(GoCell::new(Some(3))),
            Arc::new(GoCell::new(Some(4))),
            Arc::new(GoCell::new(Some(5)))
        )));
        println!("{}", format!("{}", {
            let __recv = counter { n: Arc::new(GoCell::new(Some(7))), ..Default::default() };
            let __result = __recv.closures(
                Arc::new(GoCell::new(Some(3))),
            );
            __result
        }));
        let (mut __go_mv_2_0, mut __go_mv_2_1) = widened();
        println!("{} {}", format!("{}", { let __text = match __go_mv_2_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match __go_mv_2_1.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
        let (mut __go_mv_3_0, mut __go_mv_3_1) = searched(Arc::new(GoCell::new(Some(3))));
        println!("{} {}", format!("{}", __go_mv_3_0), format!("{}", { let __v = (*__go_mv_3_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        let (mut __go_mv_4_0, mut __go_mv_4_1) = searched(Arc::new(GoCell::new(Some(1000))));
        println!("{} {}", format!("{}", __go_mv_4_0), format!("{}", { let __v = (*__go_mv_4_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        println!("{} {} {}", format!("{}", (*jumped(Arc::new(GoCell::new(Some(3)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*jumped(Arc::new(GoCell::new(Some(4)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*jumped(Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())));
        sideways(
            Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()]))),
            Arc::new(GoCell::new(Some([1i64, 2i64, 3i64])))
        );
        println!("{}", format!("{}", endless()));
        let (mut __go_mv_6_0, mut __go_mv_6_1) = two();
        let (mut __go_mv_5_0, mut __go_mv_5_1) = three(Arc::new(GoCell::new(Some(__go_mv_6_0))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_mv_6_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(None)));
        println!("{} {}", format!("{}", __go_mv_5_0), format!("{}", { let __text = match __go_mv_5_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        let (mut __go_mv_7_0, mut __go_mv_7_1) = two();
        let (_, mut err) = three(Arc::new(GoCell::new(Some(__go_mv_7_0))), Arc::new(GoCell::new(Some({ let __arg_holder = __go_mv_7_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(None)));
        println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", "recovered".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut s: Arc<GoCell<Option<Box<dyn shower + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let mut r1 = Arc::new(GoCell::new(Some("kept".to_string())));
        let r1_defer_captured = r1.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __v = (*r1_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let s_defer_captured = Arc::new(GoCell::new((*s.lock().unwrap()).clone())); if s_defer_captured.lock().unwrap().is_none() { panic!("runtime error: invalid memory address or nil pointer dereference"); } __defer_stack.push(Box::new(move || {
        { let __recv = (*s_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.show(Arc::new(GoCell::new(Some("never".to_string())))); __result };
    }));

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

impl GoValueClone for counter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
