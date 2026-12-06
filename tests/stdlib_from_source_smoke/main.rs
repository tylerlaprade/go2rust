#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
    } else if let Some(v) = value.downcast_ref::<num::Complex<f64>>() {
        go_display_value(v)
    } else if let Some(v) = value.downcast_ref::<num::Complex<f32>>() {
        go_display_value(v)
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
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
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

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    std::any::type_name_of_val(val)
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
    if __name == "num_complex::Complex<f64>" || __name == "num_complex::Complex<f32>" {
        let __single = __name.ends_with("f32>");
        let (__re, __im) = if __single {
            let __parts = unsafe { &*(__value as *const T as *const [f32; 2]) };
            (__parts[0] as f64, __parts[1] as f64)
        } else {
            let __parts = unsafe { &*(__value as *const T as *const [f64; 2]) };
            (__parts[0], __parts[1])
        };
        let __im_text = go_float_string(__im, __single);
        let __plus = if __im_text.starts_with('-') || __im_text.starts_with('+') { "" } else { "+" };
        return format!("({}{}{}i)", go_float_string(__re, __single), __plus, __im_text);
    }
    __value.to_string()
}

fn main() {
    go_install_panic_exit();
    ::container_list::__go_init_all();
    ::container_ring::__go_init_all();
    ::encoding_base64::__go_init_all();
    ::encoding_binary::__go_init_all();
    ::encoding_hex::__go_init_all();
    ::flag::__go_init_all();
    ::hash::__go_init_all();
    ::hash_adler32::__go_init_all();
    ::hash_crc32::__go_init_all();
    ::hash_fnv::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_filepathlite::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_cmplx::__go_init_all();
    ::math_rand::__go_init_all();
    ::path::__go_init_all();
    ::path_filepath::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf16::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut l = container_list::new();
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x <= __tmp_y } {
        { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_back(Arc::new(GoCell::new(Some(Box::new({ let __bin_i = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_i * __bin_i }) as Box<dyn Any + Send + Sync>)))); __result };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_front(Arc::new(GoCell::new(Some(Box::new(0i64) as Box<dyn Any + Send + Sync>)))); __result };
    let mut e = { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.front(); __result };
    while { let __nil_result = (*e.lock().unwrap()).is_some(); __nil_result } {
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", { let __text = match (*e.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); let __print_is_string_0 = { let __print_holder = (*e.lock().unwrap().as_ref().unwrap()).value.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_1 = true; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });
        { let new_val = { let __recv = e.clone(); let __recv_ptr: *const container_list::r#mod::Element = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::Element }; let __result = unsafe { &*__recv_ptr }.next(); __result }.clone(); e = new_val; };
    }
    println!("{}", format!("{}", { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut r = container_ring::new(Arc::new(GoCell::new(Some(4))));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = container_ring::__go_nil_recv_ring_len(r.clone()); __tmp_x < __tmp_y } {
        { let new_val = Box::new({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; *(*r.lock().unwrap().as_ref().unwrap()).value.lock().unwrap() = Some(new_val); };
        { let new_val = { let __recv = r.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.next(); __result }.clone(); r = new_val; };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let mut sum = Arc::new(GoCell::new(Some(0i64)));
    let mut sum_closure_clone = sum.clone(); container_ring::__go_nil_recv_ring_r_do(r.clone(), Arc::new(GoCell::new(Some(Arc::new(move |v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| {
        let mut sum_closure_clone = sum_closure_clone.clone();
        { let __rhs = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }); let mut guard = sum_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync>))));
    println!("{}", format!("{}", { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut data = Arc::new(GoCell::new(Some(("go2rust".to_string()).as_bytes().to_go_slice())));
    let mut enc = { let __recv_holder = encoding_base64::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.encode_to_string(data.clone()); __result };
    let (mut dec, mut err) = { let __recv_holder = encoding_base64::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.decode_string(Arc::new(GoCell::new(Some({ let __arg_holder = enc.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    let mut dec = { let __slice_header = GoSliceHeader::go_slice_header(&dec); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {} {} {}", format!("{}", { let __v = (*enc.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((dec.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*encoding_hex::encode_to_string(Arc::new(GoCell::new(Some({
        let __seq_holder = data.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (3) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    })))).lock().unwrap().as_ref().unwrap())));
    let mut buf = Arc::new(GoCell::new(Some(vec![0u8; (8) as usize])));
    { let mut __recv_value = (*encoding_binary::LittleEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint32(buf.clone(), Arc::new(GoCell::new(Some(0xdeadbeef as u32)))); __result };
    { let mut __recv_value = (*encoding_binary::BigEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint16(
        Arc::new(GoCell::new(Some({
            let __seq_holder = buf.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = (4) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))),
        Arc::new(GoCell::new(Some(0x1234 as u16))),
    ); __result };
    println!("{} {}", format!("{}", (*encoding_hex::encode_to_string(buf.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let mut __recv_value = (*encoding_binary::LittleEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.uint32(buf.clone()); __result }));
    let mut h = hash_fnv::new32a();
    { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn hash::r#mod::Hash32 + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn hash::r#mod::Hash32 + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.write(data.clone()); __result };
    println!("{} {} {}", format!("{}", { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum32(); __result }), format!("{}", hash_crc32::checksum_i_e_e_e(data.clone())), format!("{}", hash_adler32::checksum(data.clone())));
    let mut fs = flag::new_flag_set(Arc::new(GoCell::new(Some("tool".to_string()))), Arc::new(GoCell::new(Some(flag::r#mod::ErrorHandling(Arc::new(GoCell::new(Some(flag::CONTINUE_ON_ERROR as i64))))))));
    let mut n = { let __recv = fs.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.int(Arc::new(GoCell::new(Some("n".to_string()))), Arc::new(GoCell::new(Some(3))), Arc::new(GoCell::new(Some("count".to_string())))); __result };
    let mut name = { let __recv = fs.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.string(Arc::new(GoCell::new(Some("name".to_string()))), Arc::new(GoCell::new(Some("x".to_string()))), Arc::new(GoCell::new(Some("name".to_string())))); __result };
    let mut verbose = { let __recv = fs.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.bool(Arc::new(GoCell::new(Some("v".to_string()))), Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some("verbose".to_string())))); __result };
    { let __rhs_holder = { let __recv = fs.clone(); let __recv_ptr: *mut flag::r#mod::FlagSet = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut flag::r#mod::FlagSet }; let __result = unsafe { &mut *__recv_ptr }.parse(Arc::new(GoCell::new(Some(vec!["-n".to_string(), "7".to_string(), "-v".to_string(), "--name=rust".to_string(), "rest".to_string(), "args".to_string()])))); __result }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    { let __go_print_arg_1 = { let __recv = fs.clone(); let __recv_ptr: *const flag::r#mod::FlagSet = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const flag::r#mod::FlagSet }; let __result = unsafe { &*__recv_ptr }.args(); __result };
let mut __go_print_arg_1 = { let __slice_header = GoSliceHeader::go_slice_header(&__go_print_arg_1); Arc::new(GoCell::new(__slice_header)) }; let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*verbose.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&__go_print_arg_1)), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); __go_print_value };
    let mut c = math_cmplx::sqrt(Arc::new(GoCell::new(Some(num::Complex::<f64>::new((-4.0) as f64, 0.0 as f64)))));
    println!("{} {}", format!("{}", { let __complex = { let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __im = go_float_string(__complex.im as f64, false); format!("({}{}{}i)", go_float_string(__complex.re as f64, false), if __im.starts_with('-') || __im.starts_with('+') { "" } else { "+" }, __im) }), { let __text = go_float_string((math_cmplx::abs(Arc::new(GoCell::new(Some(num::Complex::<f64>::new(3.0 as f64, 4.0 as f64)))))) as f64, false); __text });
    let mut rng = math_rand::new(math_rand::new_source(Arc::new(GoCell::new(Some(42 as i64)))).clone());
    println!("{} {} {}", format!("{}", { let __recv = rng.clone(); let __recv_ptr: *const math_rand::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.intn(Arc::new(GoCell::new(Some(100)))); __result }), format!("{}", { let __recv = rng.clone(); let __recv_ptr: *const math_rand::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.intn(Arc::new(GoCell::new(Some(100)))); __result }), format!("{}", { let __tmp_x = { let __recv = rng.clone(); let __recv_ptr: *const math_rand::r#mod::Rand = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const math_rand::r#mod::Rand }; let __result = unsafe { &*__recv_ptr }.float64(); __result }; let __tmp_y = 1.0; __tmp_x < __tmp_y }));
    println!("{} {} {} {}", format!("{}", (*path::join(Arc::new(GoCell::new(Some(vec!["a".to_string(), "b/../c".to_string(), "d".to_string()])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*path::ext(Arc::new(GoCell::new(Some("x.tar.gz".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*path_filepath::base(Arc::new(GoCell::new(Some("/tmp/dir/file.txt".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*path_filepath::dir(Arc::new(GoCell::new(Some("a/b/c".to_string())))).lock().unwrap().as_ref().unwrap())));
    let mut units = unicode_utf16::encode(Arc::new(GoCell::new(Some(("h\u{e9}llo\u{1f600}".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>()))));
    let mut units = { let __slice_header = GoSliceHeader::go_slice_header(&units); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {}", format!("{}", ({ let __len = (*units.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*Arc::new(GoCell::new(Some({ let __rune_slice_holder = unicode_utf16::decode(units.clone()).clone(); let __rune_slice_guard = __rune_slice_holder.lock().unwrap(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).lock().unwrap().as_ref().unwrap())));
}