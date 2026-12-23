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

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::crypto::__go_init_all();
    ::crypto_internal_boring::__go_init_all();
    ::crypto_internal_boring_sig::__go_init_all();
    ::crypto_internal_constanttime::__go_init_all();
    ::crypto_internal_fips140::__go_init_all();
    ::crypto_internal_fips140_alias::__go_init_all();
    ::crypto_internal_fips140_sha512::__go_init_all();
    ::crypto_internal_fips140_subtle::__go_init_all();
    ::crypto_internal_fips140deps_byteorder::__go_init_all();
    ::crypto_internal_fips140deps_godebug::__go_init_all();
    ::crypto_internal_fips140only::__go_init_all();
    ::crypto_md5::__go_init_all();
    ::crypto_sha1::__go_init_all();
    ::crypto_sha512::__go_init_all();
    ::crypto_subtle::__go_init_all();
    ::encoding_hex::__go_init_all();
    ::hash::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut data = Arc::new(GoCell::new(Some(("The quick brown fox jumps over the lazy dog".to_string()).as_bytes().to_go_slice())));
    print!("{}\n", go_format_hex_bytes(&*(crypto_md5::sum(data.clone())).lock().unwrap().as_ref().unwrap(), false));
    print!("{}\n", go_format_hex_bytes(&*(crypto_sha1::sum(data.clone())).lock().unwrap().as_ref().unwrap(), false));
    print!("{}\n", go_format_hex_bytes(&*(crypto_sha512::sum512(data.clone())).lock().unwrap().as_ref().unwrap(), false));
    print!("{}\n", go_format_hex_bytes(&*(crypto_sha512::sum384(data.clone())).lock().unwrap().as_ref().unwrap(), false));
    print!("{}\n", go_format_hex_bytes(&*(crypto_sha512::sum512_256(data.clone())).lock().unwrap().as_ref().unwrap(), false));
    let mut h = crypto_md5::new();
    io::write_string({ let __inner: Option<Box<dyn io::r#mod::Writer + Send + Sync>> = (*h.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Writer + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Writer + Send + Sync> }); Arc::new(GoCell::new(__inner)) }, Arc::new(GoCell::new(Some("part one ".to_string()))));
    io::write_string({ let __inner: Option<Box<dyn io::r#mod::Writer + Send + Sync>> = (*h.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Writer + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Writer + Send + Sync> }); Arc::new(GoCell::new(__inner)) }, Arc::new(GoCell::new(Some("part two".to_string()))));
    println!("{} {} {}", format!("{}", (*encoding_hex::encode_to_string({ let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(Arc::new(GoCell::new(None))); __result }).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.size(); __result }), format!("{}", { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.block_size(); __result }));
    let mut s = crypto_sha1::new();
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 100; __tmp_x < __tmp_y } {
        { let __s = format!("line {}\n", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }); (*s.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    print!("{} {}\n", format!("{}", go_format_hex_bytes(&*({ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(Arc::new(GoCell::new(None))); __result }).lock().unwrap().as_ref().unwrap(), false)), format!("{}", { let __arg_value = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.size(); __result }; __arg_value }));
    let (mut a, mut b) = (crypto_md5::sum(Arc::new(GoCell::new(Some(("x".to_string()).as_bytes().to_go_slice())))), crypto_md5::sum(Arc::new(GoCell::new(Some(("x".to_string()).as_bytes().to_go_slice())))));
    println!("{} {} {}", format!("{}", crypto_subtle::constant_time_compare(Arc::new(GoCell::new(Some({ let __array_cell = a.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 16, 16) }))), Arc::new(GoCell::new(Some({ let __array_cell = b.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 16, 16) }))))), format!("{}", crypto_subtle::constant_time_compare(Arc::new(GoCell::new(Some({ let __array_cell = a.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 16, 16) }))), Arc::new(GoCell::new(Some({
        let __seq_holder = data.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (16) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))))), format!("{}", crypto_subtle::constant_time_byte_eq(Arc::new(GoCell::new(Some(3 as u8))), Arc::new(GoCell::new(Some(3 as u8))))));
}