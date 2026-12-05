#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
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

pub fn local__string(v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn local__int(v: Arc<GoCell<Option<i64>>>) -> i64 {
    return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

fn main() {
    go_install_panic_exit();
    ::example_com_genericcallresultsprintgoroutines_dep::__go_init_all();

    let mut done = GoChannel::<String>::new_buffered(1 as usize);
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = "started".to_string(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", done.recv().unwrap_or_default()));
    println!("{} {}", format!("{}", (*__dep__pick__string(Arc::new(GoCell::new(Some("qualified".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*__dep__pick__string(Arc::new(GoCell::new(Some("inferred".to_string())))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*local__string(Arc::new(GoCell::new(Some("local".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", local__int(Arc::new(GoCell::new(Some(3))))));
    println!("{} {}", format!("{}", (*__dep__join__string__int(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some(12))), Arc::new(GoCell::new(Some("-".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*__dep__join__string__string(Arc::new(GoCell::new(Some("b".to_string()))), Arc::new(GoCell::new(Some("c".to_string()))), Arc::new(GoCell::new(Some("+".to_string())))).lock().unwrap().as_ref().unwrap())));
    print!("{}|{}\n", format!("{}", (*__dep__pick__string(Arc::new(GoCell::new(Some("formatted".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*__dep__join__int__int(Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some(2))), Arc::new(GoCell::new(Some(":".to_string())))).lock().unwrap().as_ref().unwrap())));
}

pub fn __dep__pick__string(v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn __dep__join__string__int(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<i64>>>, sep: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", { let __v = (*sep.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

pub fn __dep__join__string__string(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<String>>>, sep: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", { let __v = (*sep.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

pub fn __dep__join__int__int(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>, sep: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", { let __v = (*sep.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s.push_str(&format!("{}", (*__dep_to_string(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

pub fn __dep_to_string(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&(dyn Any + Send + Sync)> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &(dyn Any + Send + Sync);
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &(dyn Any + Send + Sync);
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return { let __owned = x.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let mut x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        if { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some("0".to_string())));
    };
        let mut digits = Arc::new(GoCell::new(Some("".to_string())));;
        while { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = format!("{}{}", (*Arc::new(GoCell::new(Some({ let __code = ((({ let __tmp_x = 48i64; let __tmp_y = { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x % __tmp_y }; __tmp_x + __tmp_y })) as i32) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap()), { let __v = (*digits.lock().unwrap().as_ref().unwrap()).clone(); __v }); *digits.lock().unwrap() = Some(new_val); };
        { let __rhs = 10; let mut guard = x.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() / __rhs); };
    };
        return { let __owned = digits.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };;
    }
    }
    Arc::new(GoCell::new(Some("?".to_string())))
}