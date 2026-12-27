#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

pub fn check(name: Arc<GoCell<Option<String>>>, got: Arc<GoCell<Option<u64>>>, onIntel: Arc<GoCell<Option<u64>>>, onArm: Arc<GoCell<Option<u64>>>) {
    let mut want = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<u64>>>>::from([("amd64".to_string(), Arc::new(GoCell::new(Some({ let __v = (*onIntel.lock().unwrap().as_ref().unwrap()).clone(); __v })))), ("arm64".to_string(), Arc::new(GoCell::new(Some({ let __v = (*onArm.lock().unwrap().as_ref().unwrap()).clone(); __v }))))])))).clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&runtime::G_O_A_R_C_H.to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) })));
    if { let __tmp_x = { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*want.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y } {
        println!("{} {}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "has the processor's bits".to_string()));
    } else {
        print!("{}: {}, want {}\n", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format!("{:x}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", format!("{:x}", { let __v = (*want.lock().unwrap().as_ref().unwrap()).clone(); __v })));
    }
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    let (mut zero, mut large) = (Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(1e308))));
    check(
        Arc::new(GoCell::new(Some("0/0".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = math::float64bits(Arc::new(GoCell::new(Some({ let __bin_zero = ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_zero / __bin_zero })))); __arg_value }))),
        Arc::new(GoCell::new(Some(0xfff8000000000000 as u64))),
        Arc::new(GoCell::new(Some(0x7ff8000000000000 as u64)))
    );
    check(
        Arc::new(GoCell::new(Some("infinity minus infinity".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = math::float64bits(Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = { let __v = (*large.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10.0; __tmp_x * __tmp_y }; let __tmp_y = { let __tmp_x = { let __v = (*large.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10.0; __tmp_x * __tmp_y }; __tmp_x - __tmp_y })))); __arg_value }))),
        Arc::new(GoCell::new(Some(0xfff8000000000000 as u64))),
        Arc::new(GoCell::new(Some(0x7ff8000000000000 as u64)))
    );
    check(
        Arc::new(GoCell::new(Some("infinity times 0".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = math::float64bits(Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = { let __v = (*large.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10.0; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y })))); __arg_value }))),
        Arc::new(GoCell::new(Some(0xfff8000000000000 as u64))),
        Arc::new(GoCell::new(Some(0x7ff8000000000000 as u64)))
    );
    let mut narrow: Arc<GoCell<Option<f32>>> = Arc::new(GoCell::new(Some(1e38)));
    check(
        Arc::new(GoCell::new(Some("float32".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = math::float32bits(Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = { let __v = (*narrow.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10.0; __tmp_x * __tmp_y }; let __tmp_y = { let __tmp_x = { let __v = (*narrow.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10.0; __tmp_x * __tmp_y }; __tmp_x - __tmp_y })))) as u64; __arg_value }))),
        Arc::new(GoCell::new(Some(0xffc00000 as u64))),
        Arc::new(GoCell::new(Some(0x7fc00000 as u64)))
    );
    println!("{} {}", format!("{}", "the sign bit is set on Intel only:".to_string()), format!("{}", { let __tmp_x = math::signbit(Arc::new(GoCell::new(Some({ let __bin_zero = ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_zero / __bin_zero })))); let __tmp_y = (true); __tmp_x == __tmp_y }));
}