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
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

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

#[derive(Clone)]
pub struct lookup {
    pub time: Arc<GoCell<Option<time::r#mod::Time>>>,
}

impl lookup {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.time.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            time: __go_clone_0_0,
        }
    }
}


impl Default for lookup {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            time: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for lookup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}


impl lookup {
    pub fn zed(&self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }

    pub fn add(&self, _arg0: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.add(_arg0)
    }

    pub fn add_date(&self, _arg0: Arc<GoCell<Option<i64>>>, _arg1: Arc<GoCell<Option<i64>>>, _arg2: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.add_date(_arg0, _arg1, _arg2)
    }

    pub fn after(&self, _arg0: Arc<GoCell<Option<time::r#mod::Time>>>) -> bool {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.after(_arg0)
    }

    pub fn append_binary(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.append_binary(_arg0)
    }

    pub fn append_format(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>, _arg1: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.append_format(_arg0, _arg1)
    }

    pub fn append_text(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.append_text(_arg0)
    }

    pub fn before(&self, _arg0: Arc<GoCell<Option<time::r#mod::Time>>>) -> bool {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.before(_arg0)
    }

    pub fn clock(&self) -> (i64, i64, i64) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clock()
    }

    pub fn compare(&self, _arg0: Arc<GoCell<Option<time::r#mod::Time>>>) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.compare(_arg0)
    }

    pub fn date(&self) -> (i64, Arc<GoCell<Option<time::r#mod::Month>>>, i64) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.date()
    }

    pub fn day(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.day()
    }

    pub fn equal(&self, _arg0: Arc<GoCell<Option<time::r#mod::Time>>>) -> bool {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.equal(_arg0)
    }

    pub fn format(&self, _arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.format(_arg0)
    }

    pub fn go_string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_string()
    }

    pub fn gob_decode(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.gob_decode(_arg0)
    }

    pub fn gob_encode(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.gob_encode()
    }

    pub fn hour(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.hour()
    }

    pub fn i_s_o_week(&self) -> (i64, i64) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.i_s_o_week()
    }

    pub fn r#in(&self, _arg0: Arc<GoCell<Option<time::zoneinfo::Location>>>) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#in(_arg0)
    }

    pub fn is_d_s_t(&self) -> bool {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_d_s_t()
    }

    pub fn is_zero(&self) -> bool {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_zero()
    }

    pub fn local(&self) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.local()
    }

    pub fn location(&self) -> Arc<GoCell<Option<time::zoneinfo::Location>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.location()
    }

    pub fn marshal_binary(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.marshal_binary()
    }

    pub fn marshal_j_s_o_n(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.marshal_j_s_o_n()
    }

    pub fn marshal_text(&self) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.marshal_text()
    }

    pub fn minute(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.minute()
    }

    pub fn month(&self) -> Arc<GoCell<Option<time::r#mod::Month>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.month()
    }

    pub fn nanosecond(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nanosecond()
    }

    pub fn round(&self, _arg0: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.round(_arg0)
    }

    pub fn second(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.second()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.string()
    }

    pub fn sub(&self, _arg0: Arc<GoCell<Option<time::r#mod::Time>>>) -> Arc<GoCell<Option<time::r#mod::Duration_>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.sub(_arg0)
    }

    pub fn truncate(&self, _arg0: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.truncate(_arg0)
    }

    pub fn u_t_c(&self) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.u_t_c()
    }

    pub fn unix(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unix()
    }

    pub fn unix_micro(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unix_micro()
    }

    pub fn unix_milli(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unix_milli()
    }

    pub fn unix_nano(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unix_nano()
    }

    pub fn unmarshal_binary(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unmarshal_binary(_arg0)
    }

    pub fn unmarshal_j_s_o_n(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unmarshal_j_s_o_n(_arg0)
    }

    pub fn unmarshal_text(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unmarshal_text(_arg0)
    }

    pub fn weekday(&self) -> Arc<GoCell<Option<time::r#mod::Weekday>>> {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.weekday()
    }

    pub fn year(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.year()
    }

    pub fn year_day(&self) -> i64 {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.year_day()
    }

    pub fn zone(&self) -> (Arc<GoCell<Option<String>>>, i64) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.zone()
    }

    pub fn zone_bounds(&self) -> (Arc<GoCell<Option<time::r#mod::Time>>>, Arc<GoCell<Option<time::r#mod::Time>>>) {
        let embedded = self.time.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.zone_bounds()
    }
}

fn main() {
    go_install_panic_exit();
    ::example_a::__go_init_all();
    ::example_b::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::log::__go_init_all();
    ::log_internal::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand_v2::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut __go_mv_1_0, mut __go_mv_1_1) = {
            let __recv = template::new("x".to_string());
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
                "{{.Year}} {{.Zed 4}} {{(.AddDate 1 0 0).Format \"2006\"}} {{printf \"%T\" .Time.UTC}}\n".to_string(),
            );
            __result
        };
        let mut t = template::must(__go_mv_1_0.clone(), { let __err_source = __go_mv_1_1.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
        println!("{}", format!("{}", { let __text = match { let __recv = t.clone(); let __recv_ptr: *mut template_Template = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut template_Template }; let __result = unsafe { &mut *__recv_ptr }.execute(
            { let __go_arg = os::Stdout().clone(); __go_arg },
            lookup { time: {
                let __recv = time::unix(Arc::new(GoCell::new(Some(0 as i64))), Arc::new(GoCell::new(Some(0 as i64))));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).u_t_c();
                __result
            }, ..Default::default() },
        ); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        { let __go_print_arg_1 = { let __recv_holder = example_a::R.lock().unwrap().as_ref().unwrap().clone(); let __result = (*__recv_holder.lock().unwrap().as_mut().unwrap()).replace(Arc::new(GoCell::new(Some("aa".to_string())))); __result }; let __go_print_value = println!("{} {}", format!("{}", { let __nil_target = example_a::r#mod::T { ..Default::default() }.reader.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
        let mut m: Arc<GoCell<Option<sync_Map>>> = Arc::new(GoCell::new(Some(Default::default())));
        { let __sync_value = (*m.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.store((1 as i64), (2 as i64));
        let (mut __go_mv_2_0, mut __go_mv_2_1) = { let __sync_value = (*m.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.load((1 as i64));
        println!("{} {}", format!("{}", { let __text = match __go_mv_2_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", __go_mv_2_1));
        let mut h = unique::make("x".to_string());
        let mut p = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 100, _>(|_| 0))));
        let mut w = weak::make(p.clone());
        println!("{} {}", format!("{}", (*(*h.lock().unwrap().as_ref().unwrap()).value().lock().unwrap().as_ref().unwrap())), format!("{}", {
            let __left = (*w.lock().unwrap().as_ref().unwrap()).value();
            let __right = p.clone();
            let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
            let __eq = __both_nil || Arc::ptr_eq(&__left, &__right);
            __eq
        }));
        runtime::keep_alive(p.clone());
        let mut r = math_rand_v2::new(Arc::new(GoCell::new(Some(Box::new(math_rand_v2::pcg::PCGPtr(math_rand_v2::new_p_c_g(Arc::new(GoCell::new(Some(1 as u64))), Arc::new(GoCell::new(Some(2 as u64)))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>))));
        println!("{} {}", format!("{}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(1000)))); __result }), format!("{}", format_slice(&{ let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.perm(Arc::new(GoCell::new(Some(5)))); __result })));
        debug::set_g_c_percent(50);
        log::set_flags(Arc::new(GoCell::new(Some(0))));
        log::set_output(Arc::new(GoCell::new(Some({ let __arg_value = Box::new((*os::Stdout().lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>; __arg_value }))));
        __defer_stack.push(Box::new(move || {
        println!("{}", format!("{}", "deferred".to_string()));
    }));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        log::panic(Arc::new(GoCell::new(Some(vec![{ let __arg_value = Box::new({ let __v = Arc::new(GoCell::new(Some(format!("x {}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(((1500 as i64) * time::MILLISECOND) as i64)))))))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }]))));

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

impl GoValueClone for lookup {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
