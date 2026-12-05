#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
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

/// Each of these looks up the local time zone or loads one, through syscall:
/// the TZ variable, then the zone files. The output does not depend on what
/// the local zone is.
fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    let mut start = time::now();
    let mut stamp = { let __recv = start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("2006-01-02 15:04:05".to_string())))); __result };
    println!("{} {} {}", format!("{}", ({ let __len = (*stamp.lock().unwrap().as_ref().unwrap()).len(); __len })), format!("{}", {
        let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64))));
        __tmp_x < __tmp_y
    }), format!("{}", {
        let __left = { let __recv = start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.location(); __result };
        let __right = { let __global_ptr = (*time::Local.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }));
    let (mut t, mut err) = time::parse(Arc::new(GoCell::new(Some("2006-01-02T15:04:05Z07:00".to_string()))), Arc::new(GoCell::new(Some("2023-12-31T23:59:59+02:00".to_string()))));
    let (_, mut offset) = { let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.zone(); __result };
    println!("{} {} {} {}", format!("{}", (*{ let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.u_t_c(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", offset), format!("{}", { let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.unix(); __result }));
    let mut instant = time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::MARCH as i64))))))), Arc::new(GoCell::new(Some(10))), Arc::new(GoCell::new(Some(6))), Arc::new(GoCell::new(Some(30))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr });
    for name in &vec!["UTC".to_string(), "Asia/Kolkata".to_string(), "America/New_York".to_string(), "Europe/London".to_string(), "Nowhere/City".to_string()] {
        let (mut loc, mut err) = time::load_location(Arc::new(GoCell::new(Some((*name).clone()))));
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        continue
    }
        let mut local = { let __recv = instant.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.r#in(loc.clone()); __result };
        let (mut zone, mut off) = { let __recv = local.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.zone(); __result };
        print!("{} {} {} {}\n", format!("{:<16}", { let __text = match { let __pointee = (*loc.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __recv = local.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("Mon Jan 2 15:04".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*zone.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __tmp_x = off; let __tmp_y = 60; __tmp_x / __tmp_y }));
    }
    let mut fixed = time::fixed_zone(Arc::new(GoCell::new(Some("XST".to_string()))), Arc::new(GoCell::new(Some(-12600))));
    println!("{}", format!("{}", (*{
        let __recv = { let __recv = instant.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.r#in(fixed.clone()); __result };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).format(
            Arc::new(GoCell::new(Some("Mon, 02 Jan 2006 15:04:05 -0700".to_string()))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap())));
    let mut d = {
        let __recv = time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::NOVEMBER as i64))))))), Arc::new(GoCell::new(Some(3))), Arc::new(GoCell::new(Some(12))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr });
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).sub(
            time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::NOVEMBER as i64))))))), Arc::new(GoCell::new(Some(2))), Arc::new(GoCell::new(Some(12))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }),
        );
        __result
    };
    println!("{}", format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}