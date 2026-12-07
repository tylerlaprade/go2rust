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

pub fn atoi(s: Arc<GoCell<Option<String>>>) -> i64 {
    let mut n = Arc::new(GoCell::new(Some(0i64)));
    for (_, __range_c) in { let __range_string = (*s.lock().unwrap().as_ref().unwrap()).clone(); __range_string }.char_indices() {
        let c = __range_c as i32;
        { let new_val = { let __tmp_x = { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = (*Arc::new(GoCell::new(Some((({ let __tmp_x = c; let __tmp_y = ('0' as i32); __tmp_x - __tmp_y })) as i64))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *n.lock().unwrap() = Some(new_val); };
    }
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn caesar(s: Arc<GoCell<Option<String>>>, k: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let mut b: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    for (_, __range_c) in { let __range_string = (*s.lock().unwrap().as_ref().unwrap()).clone(); __range_string }.char_indices() {
        let c = __range_c as i32;
        if { let __tmp_x = c; let __tmp_y = ('a' as i32); __tmp_x >= __tmp_y } && { let __tmp_x = c; let __tmp_y = ('z' as i32); __tmp_x <= __tmp_y } {
            { let __recv = b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_rune(Arc::new(GoCell::new(Some({ let __tmp_x = ('a' as i32); let __tmp_y = { let __tmp_x = ({ let __tmp_x = { let __tmp_x = c; let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }; let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __v = (*k.lock().unwrap().as_ref().unwrap()); __v }) as i32))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }); let __tmp_y = 26 as i32; __tmp_x % __tmp_y }; __tmp_x + __tmp_y })))); __result };
        } else if { let __tmp_x = c; let __tmp_y = ('A' as i32); __tmp_x >= __tmp_y } && { let __tmp_x = c; let __tmp_y = ('Z' as i32); __tmp_x <= __tmp_y } {
            { let __recv = b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_rune(Arc::new(GoCell::new(Some({ let __tmp_x = ('A' as i32); let __tmp_y = { let __tmp_x = ({ let __tmp_x = { let __tmp_x = c; let __tmp_y = ('A' as i32); __tmp_x - __tmp_y }; let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __v = (*k.lock().unwrap().as_ref().unwrap()); __v }) as i32))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }); let __tmp_y = 26 as i32; __tmp_x % __tmp_y }; __tmp_x + __tmp_y })))); __result };
        } else {
            { let __recv = b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_rune(Arc::new(GoCell::new(Some(c)))); __result };
        }
    }
    return { let __recv = b.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result };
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

    let mut started = GoChannel::<bool>::new();
    let started_thread = started.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &started_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    started.recv().unwrap_or_default();
    println!("{}", format!("{}", { let __tmp_x = atoi(Arc::new(GoCell::new(Some("4096".to_string())))); let __tmp_y = 1; __tmp_x + __tmp_y }));
    println!("{} {}", format!("{}", (*caesar(Arc::new(GoCell::new(Some("Hello, World!".to_string()))), Arc::new(GoCell::new(Some(3)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*caesar(Arc::new(GoCell::new(Some("xyz".to_string()))), Arc::new(GoCell::new(Some(2)))).lock().unwrap().as_ref().unwrap())));
    let mut counts = Arc::new(GoCell::new(Some([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])));
    for (_, __range_c) in "banana".to_string().char_indices() {
        let c = __range_c as i32;
        { let __idx = ({ let __tmp_x = c; let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }) as usize; let mut __seq_guard = counts.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }
    println!("{} {} {}", format!("{}", { let __seq = { let __seq_holder = counts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = counts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = counts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(13) as usize].clone() }));
    for (__range_index, __range_c) in "az".to_string().char_indices() {
        let i = __range_index as i64;
        let c = __range_c as i32;
        let mut up = Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = c; let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }; let __tmp_y = ('A' as i32); __tmp_x + __tmp_y })));
        let mut next = Arc::new(GoCell::new(Some({ let __tmp_x = c; let __tmp_y = 1 as i32; __tmp_x + __tmp_y })));
        println!("{} {} {} {} {} {}", format!("{}", i), format!("{}", (*Arc::new(GoCell::new(Some({ let __code = (({ let __v = (*up.lock().unwrap().as_ref().unwrap()); __v })) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some({ let __code = (({ let __v = (*next.lock().unwrap().as_ref().unwrap()); __v })) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = c; let __tmp_y = 2 as i32; __tmp_x * __tmp_y }), format!("{}", { let __tmp_x = c; let __tmp_y = 0x20 as i32; __tmp_x | __tmp_y }), format!("{}", { let __tmp_x = c; let __tmp_y = 0x20 as i32; __tmp_x & ! __tmp_y }));
    }
}