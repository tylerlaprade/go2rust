#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
use std::any::Any;
use std::sync::{Arc};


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

fn go_runtime_print_float(__value: f64) -> String {
    if __value != __value {
        return "NaN".to_string();
    }
    if __value + __value == __value && __value > 0.0 {
        return "+Inf".to_string();
    }
    if __value + __value == __value && __value < 0.0 {
        return "-Inf".to_string();
    }
    const __DIGITS: usize = 7;
    let mut __buf = [0u8; __DIGITS + 7];
    __buf[0] = b'+';
    let mut __e: i32 = 0;
    let mut __v = __value;
    if __v == 0.0 {
        if 1.0 / __v < 0.0 {
            __buf[0] = b'-';
        }
    } else {
        if __v < 0.0 {
            __v = -__v;
            __buf[0] = b'-';
        }
        while __v >= 10.0 {
            __e += 1;
            __v /= 10.0;
        }
        while __v < 1.0 {
            __e -= 1;
            __v *= 10.0;
        }
        let mut __h = 5.0;
        for _ in 0..__DIGITS {
            __h /= 10.0;
        }
        __v += __h;
        if __v >= 10.0 {
            __e += 1;
            __v /= 10.0;
        }
    }
    for __i in 0..__DIGITS {
        let __s = __v as i64;
        __buf[__i + 2] = (__s as u8).wrapping_add(b'0');
        __v -= __s as f64;
        __v *= 10.0;
    }
    __buf[1] = __buf[2];
    __buf[2] = b'.';
    __buf[__DIGITS + 2] = b'e';
    __buf[__DIGITS + 3] = b'+';
    if __e < 0 {
        __e = -__e;
        __buf[__DIGITS + 3] = b'-';
    }
    __buf[__DIGITS + 4] = (__e / 100) as u8 + b'0';
    __buf[__DIGITS + 5] = ((__e / 10) % 10) as u8 + b'0';
    __buf[__DIGITS + 6] = (__e % 10) as u8 + b'0';
    String::from_utf8_lossy(&__buf).into_owned()
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    let mut vals = Arc::new(GoCell::new(Some(vec![
        0.0,
        1.0,
        (-1.0),
        0.1,
        0.3333333333333333,
        0.6666666666666666,
        123456789.0,
        9.9999999,
        99999995.0,
        1e-300,
        5e-324,
        1.7976931348623157e308,
        0.5,
        1234.5678,
    ])));
    { let __range_holder = vals.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for v in __range_values.iter().copied() {
        {
            let __go_print_arg_0 = { let __text = go_runtime_print_float((v) as f64); __text };
            eprintln!("{}", __go_print_arg_0)
        };
    } }
    let mut negZero = math::copysign(Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(-1.0))));
    {
            let __go_print_arg_0 = { let __text = go_runtime_print_float((negZero) as f64); __text };
            let __go_print_arg_1 = { let __text = go_runtime_print_float((math::na_n()) as f64); __text };
            let __go_print_arg_2 = { let __text = go_runtime_print_float((math::inf(Arc::new(GoCell::new(Some(1))))) as f64); __text };
            let __go_print_arg_3 = { let __text = go_runtime_print_float((math::inf(Arc::new(GoCell::new(Some(-1))))) as f64); __text };
            eprintln!("{} {} {} {}", __go_print_arg_0, __go_print_arg_1, __go_print_arg_2, __go_print_arg_3)
        };
    let mut f: Arc<GoCell<Option<f32>>> = Arc::new(GoCell::new(Some(1.1)));
    let mut c64: Arc<GoCell<Option<num::Complex<f32>>>> = Arc::new(GoCell::new(Some(num::Complex::new(1.5 as f32, -(2) as f32))));
    {
            let __go_print_arg_0 = { let __text = go_runtime_print_float(({ let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64); __text };
            let __go_print_arg_1 = { let __complex = ({ let __v = (*c64.lock().unwrap().as_ref().unwrap()); __v }); format!("({}{}i)", go_runtime_print_float(__complex.re as f64), go_runtime_print_float(__complex.im as f64)) };
            let __go_print_arg_2 = { let __text = go_runtime_print_float((3.25) as f64); __text };
            eprintln!("{} {} {}", __go_print_arg_0, __go_print_arg_1, __go_print_arg_2)
        };
}