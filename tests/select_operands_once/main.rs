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

pub fn channel(label: Arc<GoCell<Option<String>>>, ch: GoChannel<i64>) -> GoChannel<i64> {
    println!("{}", format!("{}", { let __v = (*label.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    ch.clone()
}

pub fn value() -> i64 {
    println!("{}", format!("{}", "value".to_string()));
    9
}

fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    let mut ready = GoChannel::<i64>::new_buffered(1 as usize);
    { let __send_chan = &ready; let __send_value = 4; __send_chan.send(__send_value); }
    let mut full = GoChannel::<i64>::new_buffered(1 as usize);
    { let __send_chan = &full; let __send_value = 1; __send_chan.send(__send_value); }
    {
    let __go_select_channel_0 = channel(Arc::new(GoCell::new(Some("receive".to_string()))), ready.clone()).clone();
    let __go_select_channel_1 = channel(Arc::new(GoCell::new(Some("send".to_string()))), full.clone()).clone();
    let mut __go_select_value_1 = Some(value());
    let mut __go_select_offer: u64 = 0;
    loop {
        if __go_select_offer != 0 && !__go_select_channel_1.withdraw_select_offer(std::mem::replace(&mut __go_select_offer, 0), &mut __go_select_value_1) {
            println!("{}", format!("{}", "unexpected send".to_string()));
            break;
        }
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let n = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut n = Arc::new(GoCell::new(Some(n)));
            println!("{}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            break;
        }
        if __go_select_channel_1.try_send_select(&mut __go_select_value_1) {
            println!("{}", format!("{}", "unexpected send".to_string()));
            break;
        }
        __go_select_offer = __go_select_channel_1.offer_select_send(&mut __go_select_value_1);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
    {
    let __go_select_channel_0 = channel(Arc::new(GoCell::new(Some("full".to_string()))), full.clone()).clone();
    let mut __go_select_value_0 = Some(value());
    loop {
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            println!("{}", format!("{}", "unexpected send".to_string()));
            break;
        }
        println!("{}", format!("{}", "default".to_string()));
        break;
    }
    }
    let mut target = GoChannel::<i64>::new_buffered(1 as usize);
    {
    let __go_select_channel_0 = channel(Arc::new(GoCell::new(Some("target".to_string()))), target.clone()).clone();
    let mut __go_select_value_0 = Some(value());
    let mut __go_select_offer: u64 = 0;
    loop {
        if __go_select_offer != 0 && !__go_select_channel_0.withdraw_select_offer(std::mem::replace(&mut __go_select_offer, 0), &mut __go_select_value_0) {
            println!("{}", format!("{}", target.recv().unwrap_or_default()));
            break;
        }
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            println!("{}", format!("{}", target.recv().unwrap_or_default()));
            break;
        }
        __go_select_offer = __go_select_channel_0.offer_select_send(&mut __go_select_value_0);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
    let mut stringsCh = GoChannel::<String>::new_buffered(1 as usize);
    { let __send_chan = &stringsCh; let __send_value = "old".to_string(); __send_chan.send(__send_value); }
    let stringsCh_thread = stringsCh.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((3 as i64 * time::MILLISECOND) as i64))))))));;
        stringsCh_thread.recv().unwrap_or_default();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    {
    let __go_select_channel_0 = stringsCh.clone();
    let mut __go_select_value_0 = Some("new".to_string());
    let mut __go_select_offer: u64 = 0;
    loop {
        if __go_select_offer != 0 && !__go_select_channel_0.withdraw_select_offer(std::mem::replace(&mut __go_select_offer, 0), &mut __go_select_value_0) {
            break;
        }
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            break;
        }
        __go_select_offer = __go_select_channel_0.offer_select_send(&mut __go_select_value_0);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
    println!("{}", format!("{}", stringsCh.recv().unwrap_or_default()));
}