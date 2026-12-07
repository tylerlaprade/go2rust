#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display};
use std::sync::{Arc};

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

fn main() {
    go_install_panic_exit();
    ::example_com_eventbus_events::__go_init_all();
    ::example_com_eventbus_handlers::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut bus = example_com_eventbus_events::new_bus();
    let mut c = example_com_eventbus_handlers::new_counter();
    let mut lim = Arc::new(GoCell::new(Some(example_com_eventbus_handlers::r#mod::Limiter { max: Arc::new(GoCell::new(Some(10))), ..Default::default() })));
    let mut calls = Arc::new(GoCell::new(Some(0i64)));
    let mut calls_closure_clone = calls.clone(); let mut f = Arc::new(GoCell::new(Some(Arc::new(move |topic: Arc<GoCell<Option<String>>>, data: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let mut calls_closure_clone = calls_closure_clone.clone();
        { let mut guard = calls_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)));
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.subscribe(Arc::new(GoCell::new(Some("orders".to_string()))), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Box::new(example_com_eventbus_handlers::r#mod::CounterPtr(c.clone())) as Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(example_com_eventbus_handlers::r#mod::LimiterPtr(lim.clone())) as Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>)))])))); __result };
    { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.subscribe(Arc::new(GoCell::new(Some("refunds".to_string()))), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Box::new(example_com_eventbus_handlers::r#mod::CounterPtr(c.clone())) as Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(example_com_eventbus_handlers::r#mod::FuncAsexample_com_eventbus_events_mod_Handler(Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })))) as Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>; __arg_value })))])))); __result };
    let mut h: Arc<GoCell<Option<Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(example_com_eventbus_handlers::r#mod::LimiterPtr(lim.clone())) as Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>)));
    { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.subscribe(Arc::new(GoCell::new(Some("audit".to_string()))), Arc::new(GoCell::new(Some(vec![h.clone()])))); __result };
    println!("{}", format!("{}", { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.publish(
        Arc::new(GoCell::new(Some("orders".to_string()))),
        Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("apples".to_string(), Arc::new(GoCell::new(Some(3i64)))), ("pears".to_string(), Arc::new(GoCell::new(Some(2i64))))])))),
    ); __result }));
    println!("{}", format!("{}", { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.publish(
        Arc::new(GoCell::new(Some("orders".to_string()))),
        Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("apples".to_string(), Arc::new(GoCell::new(Some(9i64)))), ("plums".to_string(), Arc::new(GoCell::new(Some(4i64))))])))),
    ); __result }));
    println!("{}", format!("{}", { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.publish(
        Arc::new(GoCell::new(Some("refunds".to_string()))),
        Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("apples".to_string(), Arc::new(GoCell::new(Some((-1i64)))))])))),
    ); __result }));
    println!("{}", format!("{}", { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.publish(
        Arc::new(GoCell::new(Some("audit".to_string()))),
        Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("x".to_string(), Arc::new(GoCell::new(Some(11i64))))])))),
    ); __result }));
    println!("{}", format!("{}", { let __recv = bus.clone(); let __recv_ptr: *mut example_com_eventbus_events::r#mod::Bus = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &mut *__recv_ptr }.publish(Arc::new(GoCell::new(Some("nobody".to_string()))), Arc::new(GoCell::new(None))); __result }));
    println!("{} {} {}", format!("{}", format_map(&(*c.lock().unwrap().as_ref().unwrap()).counts)), format!("{}", (*{ let __field = (*lim.lock().unwrap().as_ref().unwrap()).seen.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*calls.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let __range_holder = (*(*c.lock().unwrap().as_ref().unwrap()).logger.lock().unwrap().as_ref().unwrap()).lines.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for line in __range_values.iter() {
        println!("{}", format!("{}", line));
    } }
    { let __range_holder = { let __recv = bus.clone(); let __recv_ptr: *const example_com_eventbus_events::r#mod::Bus = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &*__recv_ptr }.errors(); __result }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for err in __range_values.iter().cloned() {
        println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    } }
    println!("{}", format!("{}", format_slice(&{ let __recv = bus.clone(); let __recv_ptr: *const example_com_eventbus_events::r#mod::Bus = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_eventbus_events::r#mod::Bus }; let __result = unsafe { &*__recv_ptr }.topics(); __result })));
    {
    let _ts_subject = h.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().is_none();
    let _ts_owned = _ts_guard.as_ref().cloned();
    std::mem::drop(_ts_guard);
    let _ts_val: Option<&dyn Any> = _ts_owned.as_ref().map(|__v| {
        let __any = __v.as_ref().__go_as_any();
        if let Some(__boxed) = __any.downcast_ref::<Box<dyn example_com_eventbus_events::r#mod::Handler + Send + Sync>>() {
            __boxed.as_ref().__go_as_any()
        } else {
            __any
        }
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<example_com_eventbus_handlers::r#mod::CounterPtr>()).is_some() {
        let v = _ts_val.and_then(|__v| __v.downcast_ref::<example_com_eventbus_handlers::r#mod::CounterPtr>()).unwrap().0.clone();
        println!("{} {}", format!("{}", "counter".to_string()), format!("{}", (*example_com_eventbus_handlers::__go_nil_recv_counter_name(v.clone()).lock().unwrap().as_ref().unwrap())));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<example_com_eventbus_handlers::r#mod::LimiterPtr>()).is_some() {
        let v = _ts_val.and_then(|__v| __v.downcast_ref::<example_com_eventbus_handlers::r#mod::LimiterPtr>()).unwrap().0.clone();
        println!("{} {}", format!("{}", "limiter".to_string()), format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).max.clone(); __field }.lock().unwrap().as_ref().unwrap())));;
    }
    }
}