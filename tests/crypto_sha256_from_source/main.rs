#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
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

fn go_format_hex_bytes(data: &[u8], upper: bool) -> String {
    let table = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut out = String::with_capacity(data.len() * 2);
    for b in data {
        out.push(table[(b >> 4) as usize] as char);
        out.push(table[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn digest(h: Arc<GoCell<Option<Box<dyn hash::r#mod::Hash_ + Send + Sync>>>>, parts: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut parts = Arc::new(GoCell::new((*parts.lock().unwrap()).clone()));
    { let __range_holder = parts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        { let __method_args = (Arc::new(GoCell::new(Some((p).as_bytes().to_go_slice()))),); { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.write(__method_args.0); __result } };
    } }
    encoding_hex::encode_to_string({ let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(Arc::new(GoCell::new(None))); __result })
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::crypto::__go_init_all();
    ::crypto_internal_boring::__go_init_all();
    ::crypto_internal_boring_sig::__go_init_all();
    ::crypto_internal_fips140::__go_init_all();
    ::crypto_internal_fips140_sha256::__go_init_all();
    ::crypto_internal_fips140deps_byteorder::__go_init_all();
    ::crypto_internal_fips140deps_godebug::__go_init_all();
    ::crypto_sha256::__go_init_all();
    ::encoding_hex::__go_init_all();
    ::hash::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut sum = crypto_sha256::sum256(Arc::new(GoCell::new(Some(("hello".to_string()).as_bytes().to_go_slice()))));
    println!("{} {} {}", format!("{}", (*encoding_hex::encode_to_string(Arc::new(GoCell::new(Some({ let __array_cell = sum.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) })))).lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = (*sum.lock().unwrap().as_ref().unwrap()).len(); __len })), format!("{}", { let __seq = { let __seq_holder = sum.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    print!("{}\n", go_format_hex_bytes(&*(crypto_sha256::sum224(Arc::new(GoCell::new(Some(("hello".to_string()).as_bytes().to_go_slice()))))).lock().unwrap().as_ref().unwrap(), false));
    println!("{}", format!("{}", {
        let __tmp_x = (*digest(crypto_sha256::new().clone(), Arc::new(GoCell::new(Some(vec!["hel".to_string(), "lo".to_string()])))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = (*encoding_hex::encode_to_string(Arc::new(GoCell::new(Some({ let __array_cell = sum.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) })))).lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }));
    println!("{}", format!("{}", (*digest(crypto_sha256::new224().clone(), Arc::new(GoCell::new(Some(vec!["hello".to_string()])))).lock().unwrap().as_ref().unwrap())));
    let mut h = crypto_sha256::new();
    println!("{} {} {} {}", format!("{}", { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.size(); __result }), format!("{}", { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.block_size(); __result }), format!("{}", crypto_sha256::SIZE), format!("{}", crypto_sha256::BLOCK_SIZE));
    { let __method_args = (Arc::new(GoCell::new(Some(("abc".to_string()).as_bytes().to_go_slice()))),); { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.write(__method_args.0); __result } };
    print!("{}\n", go_format_hex_bytes(&*({ let __method_args = (Arc::new(GoCell::new(Some(("prefix:".to_string()).as_bytes().to_go_slice()))),); { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(__method_args.0); __result } }).lock().unwrap().as_ref().unwrap(), false));
    { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.reset(); __result };
    print!("{}\n", go_format_hex_bytes(&*({ let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(Arc::new(GoCell::new(None))); __result }).lock().unwrap().as_ref().unwrap(), false));
    let mut big = Arc::new(GoCell::new(Some(vec![0u8; (1000) as usize])));
    for __range_index in 0..(({ let __range_holder = big.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*Arc::new(GoCell::new(Some(i as u8))).lock().unwrap().as_ref().unwrap()).clone(); (*big.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    let mut a = crypto_sha256::sum256(big.clone());
    let mut b = crypto_sha256::sum256(Arc::new(GoCell::new(Some({
        let __seq_holder = big.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (999) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))));
    print!("{}\n", go_format_hex_bytes(&*a.lock().unwrap().as_ref().unwrap(), false));
    println!("{} {}", format!("{}", { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*crypto_sha256::sum256(big.clone()).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
}