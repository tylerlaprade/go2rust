#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand_v2::__go_init_all();

    let mut r = math_rand_v2::new(Arc::new(GoCell::new(Some(Box::new(math_rand_v2::pcg::PCGPtr(math_rand_v2::new_p_c_g(Arc::new(GoCell::new(Some(1 as u64))), Arc::new(GoCell::new(Some(2 as u64)))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>))));
    println!("{} {} {} {} {}", format!("{}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(100)))); __result }), format!("{}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int64_n(Arc::new(GoCell::new(Some(((1 as i64) << (40 as i64)) as i64)))); __result }), format!("{}", { let __recv = r.clone(); let __recv_ptr: *mut math_rand_v2::r#mod::Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_rand_v2::r#mod::Rand }; let __result = unsafe { &mut *__recv_ptr }.uint64(); __result }), format!("{}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.uint32(); __result }), format!("{}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int32_n(Arc::new(GoCell::new(Some(7 as i32)))); __result }));
    print!("{} {} {} {}\n", format!("{:.6}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.float64(); __result }), format!("{:.6}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.float32(); __result }), format!("{:.6}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.norm_float64(); __result }), format!("{:.6}", { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.exp_float64(); __result }));
    println!("{}", format!("{}", format_slice(&{ let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.perm(Arc::new(GoCell::new(Some(6)))); __result })));
    let mut words = Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string(), "e".to_string()])));
    let words_closure_clone = words.clone(); { let __method_args = (
    Arc::new(GoCell::new(Some(({ let __len = (*words_closure_clone.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))),
    Arc::new(GoCell::new(Some({ let words_closure_clone_closure_clone = words_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| {
        {
            let __go_lhs_sequence_0 = words_closure_clone_closure_clone.clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = words_closure_clone_closure_clone.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = words_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_1 = { let __seq = { let __seq_holder = words_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),); { let __recv = r.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.shuffle(__method_args.0, __method_args.1); __result } };
    println!("{}", format!("{}", format_slice(&words)));
    let mut c = math_rand_v2::new(Arc::new(GoCell::new(Some(Box::new(math_rand_v2::chacha8::ChaCha8Ptr(math_rand_v2::new_cha_cha8(Arc::new(GoCell::new(Some([1 as u8, 2 as u8, 3 as u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>))));
    println!("{} {} {}", format!("{}", { let __recv = c.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int_n(Arc::new(GoCell::new(Some(1000)))); __result }), format!("{}", { let __recv = c.clone(); let __recv_ptr: *const math_rand_v2::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand_v2::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.int64_n(Arc::new(GoCell::new(Some(((1 as i64) << (40 as i64)) as i64)))); __result }), format!("{}", { let __recv = c.clone(); let __recv_ptr: *mut math_rand_v2::r#mod::Rand = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_rand_v2::r#mod::Rand }; let __result = unsafe { &mut *__recv_ptr }.uint64(); __result }));
    let mut seq = math_rand_v2::new_cha_cha8(Arc::new(GoCell::new(Some([9 as u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))));
    let mut buf = Arc::new(GoCell::new(Some(vec![0u8; (12) as usize])));
    let (mut n, mut err) = { let __recv = seq.clone(); let __recv_ptr: *mut math_rand_v2::chacha8::ChaCha8 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_rand_v2::chacha8::ChaCha8 }; let __result = unsafe { &mut *__recv_ptr }.read(buf.clone()); __result };
    println!("{} {} {}", format!("{}", n), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", format_slice(&buf)));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 40; __tmp_x < __tmp_y } {
        { let __recv = seq.clone(); let __recv_ptr: *mut math_rand_v2::chacha8::ChaCha8 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_rand_v2::chacha8::ChaCha8 }; let __result = unsafe { &mut *__recv_ptr }.uint64(); __result };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    println!("{}", format!("{}", { let __recv = seq.clone(); let __recv_ptr: *mut math_rand_v2::chacha8::ChaCha8 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut math_rand_v2::chacha8::ChaCha8 }; let __result = unsafe { &mut *__recv_ptr }.uint64(); __result }));
    let mut z = math_rand_v2::new_zipf(math_rand_v2::new(Arc::new(GoCell::new(Some(Box::new(math_rand_v2::pcg::PCGPtr(math_rand_v2::new_p_c_g(Arc::new(GoCell::new(Some(3 as u64))), Arc::new(GoCell::new(Some(4 as u64)))).clone())) as Box<dyn math_rand_v2::r#mod::Source + Send + Sync>)))), Arc::new(GoCell::new(Some(1.5))), Arc::new(GoCell::new(Some(2.0))), Arc::new(GoCell::new(Some(20 as u64))));
    println!("{} {} {}", format!("{}", math_rand_v2::__go_nil_recv_zipf_uint64(z.clone())), format!("{}", math_rand_v2::__go_nil_recv_zipf_uint64(z.clone())), format!("{}", math_rand_v2::__go_nil_recv_zipf_uint64(z.clone())));
    let mut inRange = Arc::new(GoCell::new(Some(true)));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100; __tmp_x < __tmp_y } {
        let mut s = math_rand_v2::n::<i32>((*Arc::new(GoCell::new(Some(50 as i32))).lock().unwrap().as_ref().unwrap()).clone());
        let mut d = math_rand_v2::n::<u8>((*Arc::new(GoCell::new(Some(200 as u8))).lock().unwrap().as_ref().unwrap()).clone());
        let mut x = math_rand_v2::int_n(Arc::new(GoCell::new(Some(10))));
        let mut f = math_rand_v2::float64();
        if {
            let __go_cond_0 = {
                let __go_cond_1 = {
                    let __go_cond_2 = {
                        let __go_cond_3 = {
                            let __go_cond_4 = {
                                let __go_cond_5 = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0 as i32; __tmp_x < __tmp_y };
                                if __go_cond_5 {
                                    true
                                } else {
                                    let __go_cond_6 = { let __tmp_x = { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50 as i32; __tmp_x >= __tmp_y };
                                    __go_cond_6
                                }
                            };
                            if __go_cond_4 {
                                true
                            } else {
                                let __go_cond_7 = { let __tmp_x = { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 200 as u8; __tmp_x >= __tmp_y };
                                __go_cond_7
                            }
                        };
                        if __go_cond_3 {
                            true
                        } else {
                            let __go_cond_8 = { let __tmp_x = x; let __tmp_y = 0; __tmp_x < __tmp_y };
                            __go_cond_8
                        }
                    };
                    if __go_cond_2 {
                        true
                    } else {
                        let __go_cond_9 = { let __tmp_x = x; let __tmp_y = 10; __tmp_x >= __tmp_y };
                        __go_cond_9
                    }
                };
                if __go_cond_1 {
                    true
                } else {
                    let __go_cond_10 = { let __tmp_x = f; let __tmp_y = 0.0; __tmp_x < __tmp_y };
                    __go_cond_10
                }
            };
            if __go_cond_0 {
                true
            } else {
                let __go_cond_11 = { let __tmp_x = f; let __tmp_y = 1.0; __tmp_x >= __tmp_y };
                __go_cond_11
            }
        } {
        { let new_val = false; *inRange.lock().unwrap() = Some(new_val); };
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let mut p = math_rand_v2::perm(Arc::new(GoCell::new(Some(4))));
    let mut p = { let __slice_header = GoSliceHeader::go_slice_header(&p); Arc::new(GoCell::new(__slice_header)) };
    let mut sum = Arc::new(GoCell::new(Some(0i64)));
    { let __range_holder = p.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for v in __range_values.iter().copied() {
        { let __rhs = v; let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    println!("{} {} {}", format!("{}", { let __v = (*inRange.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*p.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}