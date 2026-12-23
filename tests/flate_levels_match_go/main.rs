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

fn main() {
    go_install_panic_exit();
    ::bufio::__go_init_all();
    ::bytes::__go_init_all();
    ::compress_flate::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut texts = Arc::new(GoCell::new(Some(vec!["abcdefghijklmnopqrstuvwxyz".to_string(), { let __v = strings::repeat(Arc::new(GoCell::new(Some("the quick brown fox ".to_string()))), Arc::new(GoCell::new(Some(12)))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = strings::repeat(Arc::new(GoCell::new(Some("the quick brown fox jumps over the lazy dog. ".to_string()))), Arc::new(GoCell::new(Some(40)))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])));
    for level in vec![(-2i64), (-1i64), 0i64, 1i64, 2i64, 3i64, 4i64, 5i64, 6i64, 7i64, 9i64].iter().copied() {
        { let __range_holder = texts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for text in __range_values.iter() {
        let mut out: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
        let (mut w, _) = compress_flate::new_writer(Arc::new(GoCell::new(Some(Box::new(bytes::buffer::BufferPtr(out.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))), Arc::new(GoCell::new(Some(level.clone()))));
        { let __method_args = (Arc::new(GoCell::new(Some((text).as_bytes().to_go_slice()))),); { let __recv = w.clone(); let __recv_ptr: *const compress_flate::deflate::Writer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const compress_flate::deflate::Writer }; let __result = unsafe { &*__recv_ptr }.write(__method_args.0); __result } };
        { let __recv = w.clone(); let __recv_ptr: *const compress_flate::deflate::Writer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const compress_flate::deflate::Writer }; let __result = unsafe { &*__recv_ptr }.close(); __result };
        let mut n = { let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.len(); __result };
        let mut sum = Arc::new(GoCell::new(Some(0i64)));
        { let __range_holder = { let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.bytes(); __result }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for b in __range_values.iter().copied() {
        { let new_val = { let __tmp_x = { let __tmp_x = { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 31; __tmp_x * __tmp_y }; let __tmp_y = (*Arc::new(GoCell::new(Some(b as i64))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *sum.lock().unwrap() = Some(new_val); };
        { let __rhs = 1000003; let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() % __rhs); };
    } }
        let (mut back, mut err) = io::read_all({ let __inner: Option<Box<dyn io::r#mod::Reader + Send + Sync>> = (*compress_flate::new_reader(Arc::new(GoCell::new(Some(Box::new(bytes::buffer::BufferPtr(out.clone().clone())) as Box<dyn io::r#mod::Reader + Send + Sync>)))).lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Reader + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Reader + Send + Sync> }); Arc::new(GoCell::new(__inner)) });
        let mut back = { let __slice_header = GoSliceHeader::go_slice_header(&back); Arc::new(GoCell::new(__slice_header)) };
        println!("{} {} {} {} {} {}", format!("{}", level), format!("{}", text.len()), format!("{}", n), format!("{}", { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((back.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = ((*text).clone()).as_bytes().to_vec(); __bytes_x == __bytes_y }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    } }
    }
}