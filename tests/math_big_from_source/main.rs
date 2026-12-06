#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::fmt::{Display};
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

pub fn fib(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<math_big::int::Int>>> {
    let (mut a, mut b) = (math_big::new_int(Arc::new(GoCell::new(Some(0 as i64)))), math_big::new_int(Arc::new(GoCell::new(Some(1 as i64)))));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        { let __method_args = (a.clone(), b.clone(),); { let __recv = a.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.add(__method_args.0, __method_args.1); __result } };
        {
            let __tmp_0 = b.clone();
            let __tmp_1 = a.clone();
            a = __tmp_0.clone();
            b = __tmp_1.clone();
        };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return a.clone();
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_big::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut f = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.mul_range(
            Arc::new(GoCell::new(Some(1 as i64))),
            Arc::new(GoCell::new(Some(25 as i64))),
        );
        __result
    };
    println!("{} {} {}", format!("{}", (*math_big::__go_nil_recv_int_string(f.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = f.clone(); let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int }; let __result = unsafe { &*__recv_ptr }.sign(); __result }), format!("{}", ({ let __len = (*math_big::__go_nil_recv_int_text(f.clone(), Arc::new(GoCell::new(Some(2)))).lock().unwrap().as_ref().unwrap()).len(); __len })));
    println!("{}", format!("{}", (*math_big::__go_nil_recv_int_string(fib(Arc::new(GoCell::new(Some(100))))).lock().unwrap().as_ref().unwrap())));
    let mut p = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.exp(
            math_big::new_int(Arc::new(GoCell::new(Some(2 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(127 as i64)))),
            Arc::new(GoCell::new(None)),
        );
        __result
    };
    { let __method_args = (
    p.clone(),
    math_big::new_int(Arc::new(GoCell::new(Some(1 as i64)))),); { let __recv = p.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.sub(__method_args.0, __method_args.1); __result } };
    println!("{} {}", format!("{}", (*math_big::__go_nil_recv_int_string(p.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = p.clone(); let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int }; let __result = unsafe { &*__recv_ptr }.probably_prime(Arc::new(GoCell::new(Some(20)))); __result }));
    let (mut x, _) = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.set_string(
            Arc::new(GoCell::new(Some("deadbeefcafebabe1234".to_string()))),
            Arc::new(GoCell::new(Some(16))),
        );
        __result
    };
    println!("{} {} {}", format!("{}", (*math_big::__go_nil_recv_int_string(x.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_text(x.clone(), Arc::new(GoCell::new(Some(16)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_text(x.clone(), Arc::new(GoCell::new(Some(36)))).lock().unwrap().as_ref().unwrap())));
    let mut m = math_big::new_int(Arc::new(GoCell::new(Some(1000000007 as i64))));
    let mut inv = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.mod_inverse(
            math_big::new_int(Arc::new(GoCell::new(Some(12345 as i64)))),
            m.clone(),
        );
        __result
    };
    println!("{} {}", format!("{}", (*math_big::__go_nil_recv_int_string(inv.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.r#mod(
            {
                let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
                let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
                let __result = unsafe { &mut *__recv_ptr }.mul(
                    inv.clone(),
                    math_big::new_int(Arc::new(GoCell::new(Some(12345 as i64)))),
                );
                __result
            },
            m.clone(),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())));
    let mut g = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.g_c_d(
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(None)),
            math_big::new_int(Arc::new(GoCell::new(Some(462 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(1071 as i64)))),
        );
        __result
    };
    println!("{} {}", format!("{}", (*math_big::__go_nil_recv_int_string(g.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.sqrt(
            math_big::new_int(Arc::new(GoCell::new(Some(1000000 as i64)))),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())));
    let mut n = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.neg(
            x.clone(),
        );
        __result
    };
    println!("{} {} {} {} {}", format!("{}", (*math_big::__go_nil_recv_int_string(n.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = n.clone(); let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int }; let __result = unsafe { &*__recv_ptr }.cmp(x.clone()); __result }), format!("{}", {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
            let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
            let __result = unsafe { &mut *__recv_ptr }.abs(
                n.clone(),
            );
            __result
        };
        let __recv_ptr: *const math_big::int::Int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::int::Int };
        let __result = unsafe { &*__recv_ptr }.cmp(
            x.clone(),
        );
        __result
    }), format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.lsh(
            math_big::new_int(Arc::new(GoCell::new(Some(3 as i64)))),
            Arc::new(GoCell::new(Some(70 as u64))),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.rsh(
            x.clone(),
            Arc::new(GoCell::new(Some(40 as u64))),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.and(
            x.clone(),
            math_big::new_int(Arc::new(GoCell::new(Some(0xffff as i64)))),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string({
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.xor(
            math_big::new_int(Arc::new(GoCell::new(Some(12 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(10 as i64)))),
        );
        __result
    }).lock().unwrap().as_ref().unwrap())));
    let (mut q, mut r) = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.quo_rem(
            math_big::new_int(Arc::new(GoCell::new(Some(-17 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(5 as i64)))),
            Arc::new(GoCell::new(Some(math_big::int::Int::default()))),
        );
        __result
    };
    let (mut d, mut md) = {
        let __recv = Arc::new(GoCell::new(Some(math_big::int::Int::default())));
        let __recv_ptr: *mut math_big::int::Int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::int::Int };
        let __result = unsafe { &mut *__recv_ptr }.div_mod(
            math_big::new_int(Arc::new(GoCell::new(Some(-17 as i64)))),
            math_big::new_int(Arc::new(GoCell::new(Some(5 as i64)))),
            Arc::new(GoCell::new(Some(math_big::int::Int::default()))),
        );
        __result
    };
    println!("{} {} {} {}", format!("{}", (*math_big::__go_nil_recv_int_string(q.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string(r.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string(d.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*math_big::__go_nil_recv_int_string(md.clone()).lock().unwrap().as_ref().unwrap())));
    let mut r1 = math_big::new_rat(Arc::new(GoCell::new(Some(3 as i64))), Arc::new(GoCell::new(Some(4 as i64))));
    let mut r2 = math_big::new_rat(Arc::new(GoCell::new(Some(-5 as i64))), Arc::new(GoCell::new(Some(6 as i64))));
    let mut sum = {
        let __recv = Arc::new(GoCell::new(Some(math_big::rat::Rat::default())));
        let __recv_ptr: *mut math_big::rat::Rat = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::rat::Rat };
        let __result = unsafe { &mut *__recv_ptr }.add(
            r1.clone(),
            r2.clone(),
        );
        __result
    };
    let mut prod = {
        let __recv = Arc::new(GoCell::new(Some(math_big::rat::Rat::default())));
        let __recv_ptr: *mut math_big::rat::Rat = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::rat::Rat };
        let __result = unsafe { &mut *__recv_ptr }.mul(
            r1.clone(),
            r2.clone(),
        );
        __result
    };
    println!("{} {} {} {} {}", format!("{}", (*{ let __recv = sum.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = prod.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = sum.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.float_string(Arc::new(GoCell::new(Some(4)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(math_big::rat::Rat::default())));
            let __recv_ptr: *mut math_big::rat::Rat = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::rat::Rat };
            let __result = unsafe { &mut *__recv_ptr }.quo(
                r1.clone(),
                r2.clone(),
            );
            __result
        };
        let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat };
        let __result = unsafe { &*__recv_ptr }.rat_string();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = sum.clone(); let __recv_ptr: *mut math_big::rat::Rat = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::rat::Rat }; let __result = unsafe { &mut *__recv_ptr }.cmp(prod.clone()); __result }));
    let (mut z, mut ok) = {
        let __recv = Arc::new(GoCell::new(Some(math_big::rat::Rat::default())));
        let __recv_ptr: *mut math_big::rat::Rat = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_big::rat::Rat };
        let __result = unsafe { &mut *__recv_ptr }.set_string(
            Arc::new(GoCell::new(Some("22/7".to_string()))),
        );
        __result
    };
    let (mut fl, mut exact) = { let __recv = z.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.float64(); __result };
    println!("{} {} {} {}", format!("{}", (*{ let __recv = z.clone(); let __recv_ptr: *const math_big::rat::Rat = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_big::rat::Rat }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", ok), { let __text = go_float_string((fl) as f64, false); __text }, format!("{}", exact));
    println!("{} {}", format!("{}", { let __text = match { let __pointee = (*x.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match { let __pointee = (*r1.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }));
    print!("{} {} {}\n", format!("{}", { let __text = match { let __pointee = (*p.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match { let __pointee = (*f.lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match { let __pointee = (*math_big::new_int(Arc::new(GoCell::new(Some(42 as i64)))).lock().unwrap()).clone(); __pointee } { Some(__value) => __value.__go_pointer_text(), None => "<nil>".to_string() }; __text }));
}