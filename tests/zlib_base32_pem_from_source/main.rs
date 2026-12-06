#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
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

pub fn zlib_round_trip() {
    let mut text = strings::repeat(Arc::new(GoCell::new(Some("zlib wraps deflate with an adler-32 checksum. ".to_string()))), Arc::new(GoCell::new(Some(20))));
    let mut buf: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
    let (mut zw, mut err) = compress_zlib::new_writer_level(Arc::new(GoCell::new(Some(Box::new(bytes::buffer::BufferPtr(buf.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))), Arc::new(GoCell::new(Some(compress_zlib::BEST_COMPRESSION))));
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "writer:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        return;
    }
    { let __method_args = (Arc::new(GoCell::new(Some(({ let __v = (*text.lock().unwrap().as_ref().unwrap()).clone(); __v }).as_bytes().to_go_slice()))),); { let __recv = zw.clone(); let __recv_ptr: *mut compress_zlib::writer::Writer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut compress_zlib::writer::Writer }; let __result = unsafe { &mut *__recv_ptr }.write(__method_args.0); __result } };
    { let __recv = zw.clone(); let __recv_ptr: *mut compress_zlib::writer::Writer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut compress_zlib::writer::Writer }; let __result = unsafe { &mut *__recv_ptr }.close(); __result };
    print!("zlib: {} -> {} bytes, header {}, trailer {}\n", format!("{}", ({ let __len = (*text.lock().unwrap().as_ref().unwrap()).len(); __len })), format!("{}", { let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.len(); __result }), format!("{}", go_format_hex_bytes(&*(Arc::new(GoCell::new(Some({
    let __seq_holder = { let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.bytes(); __result }.clone();
    let __seq_guard = __seq_holder.lock().unwrap();
    let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
    let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
    std::mem::drop(__seq_guard);
    let __low = 0;
    let __high = (2) as usize;
    let __max = __source_cap;
    __seq.reslice3_zeroed(__low, __high, __max)
})))).lock().unwrap().as_ref().unwrap(), false)), format!("{}", go_format_hex_bytes(&*(Arc::new(GoCell::new(Some({
    let __seq_holder = { let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.bytes(); __result }.clone();
    let __seq_guard = __seq_holder.lock().unwrap();
    let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
    let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
    std::mem::drop(__seq_guard);
    let __low = ({ let __tmp_x = { let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __tmp_y = 4; __tmp_x - __tmp_y }) as usize;
    let __high = __seq.len();
    let __max = __source_cap;
    __seq.reslice3_zeroed(__low, __high, __max)
})))).lock().unwrap().as_ref().unwrap(), false)));
    let (mut zr, __tmp_1) = compress_zlib::new_reader(Arc::new(GoCell::new(Some({ let __arg_value = Box::new(bytes::reader::ReaderPtr(bytes::new_reader({ let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.bytes(); __result }).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>; __arg_value })))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "reader:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        return;
    }
    let (mut out, __tmp_1) = io::read_all({ let __inner: Option<Box<dyn io::r#mod::Reader + Send + Sync>> = (*zr.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Reader + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Reader + Send + Sync> }); Arc::new(GoCell::new(__inner)) }); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {} {}", format!("{}", "zlib same:".to_string()), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = ((*text.lock().unwrap().as_ref().unwrap()).clone()).as_bytes().to_vec(); __bytes_x == __bytes_y }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let __recv = zr.clone(); let __recv_ptr: *mut Box<dyn io::r#mod::ReadCloser + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn io::r#mod::ReadCloser + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.close(); __result };
    let mut bad = { let __append_target = Arc::new(GoCell::new(None)).clone(); let __append_values: Vec<_> = { let __slice_holder = { let __recv = buf.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.bytes(); __result }.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let __idx = ({ let __tmp_x = (({ let __len = (*bad.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __rhs = 0xff as u8; let mut __seq_guard = bad.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] ^ __rhs; };
    { let (__tmp_0, __tmp_1) = compress_zlib::new_reader(Arc::new(GoCell::new(Some(Box::new(bytes::reader::ReaderPtr(bytes::new_reader(bad.clone()).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>)))); let __moved_tmp_0 = { let mut __guard = __tmp_0.lock().unwrap(); __guard.take() }; *zr.lock().unwrap() = __moved_tmp_0; };
    { let (__tmp_0, __tmp_1) = io::read_all({ let __inner: Option<Box<dyn io::r#mod::Reader + Send + Sync>> = (*zr.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Reader + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Reader + Send + Sync> }); Arc::new(GoCell::new(__inner)) }); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{} {}", format!("{}", "bad checksum:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let (__tmp_0, __tmp_1) = compress_zlib::new_reader(Arc::new(GoCell::new(Some(Box::new(strings::reader::ReaderPtr(strings::new_reader(Arc::new(GoCell::new(Some("xx".to_string())))).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>)))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{} {}", format!("{}", "bad header:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
}

pub fn base32s() {
    let mut msg = Arc::new(GoCell::new(Some(("base32 of some bytes!".to_string()).as_bytes().to_go_slice())));
    let mut std = { let __recv_holder = encoding_base32::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.encode_to_string(msg.clone()); __result };
    let mut hex = { let __recv_holder = encoding_base32::HexEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.encode_to_string(msg.clone()); __result };
    let mut raw = {
        let __recv = { let __recv_holder = encoding_base32::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.with_padding(Arc::new(GoCell::new(Some(encoding_base32::NO_PADDING as i32)))); __result };
        let __recv_ptr: *const encoding_base32::r#mod::Encoding = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const encoding_base32::r#mod::Encoding };
        let __result = unsafe { &*__recv_ptr }.encode_to_string(
            msg.clone(),
        );
        __result
    };
    println!("{}", format!("{}", { let __v = (*std.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{}", format!("{}", { let __v = (*hex.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{}", format!("{}", { let __v = (*raw.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let (mut back, mut err) = { let __recv_holder = encoding_base32::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.decode_string(Arc::new(GoCell::new(Some({ let __arg_holder = std.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    let mut back = { let __slice_header = GoSliceHeader::go_slice_header(&back); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((back.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let (__tmp_0, __tmp_1) = { let __recv_holder = encoding_base32::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.decode_string(Arc::new(GoCell::new(Some("NOT*VALID".to_string())))); __result }; let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{} {}", format!("{}", "decode error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut custom = {
        let __recv = encoding_base32::new_encoding(Arc::new(GoCell::new(Some("ybndrfg8ejkmcpqxot1uwisza345h769".to_string()))));
        let __recv_ptr: *const encoding_base32::r#mod::Encoding = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const encoding_base32::r#mod::Encoding };
        let __result = unsafe { &*__recv_ptr }.with_padding(
            Arc::new(GoCell::new(Some(encoding_base32::NO_PADDING as i32))),
        );
        __result
    };
    println!("{}", format!("{}", (*{ let __method_args = (Arc::new(GoCell::new(Some(("zbase32".to_string()).as_bytes().to_go_slice()))),); { let __recv = custom.clone(); let __recv_ptr: *const encoding_base32::r#mod::Encoding = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const encoding_base32::r#mod::Encoding }; let __result = unsafe { &*__recv_ptr }.encode_to_string(__method_args.0); __result } }.lock().unwrap().as_ref().unwrap())));
}

pub fn pems() {
    let mut block = Arc::new(GoCell::new(Some(encoding_pem::r#mod::Block {
        r#type: Arc::new(GoCell::new(Some("TEST DATA".to_string()))),
        headers: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("Proc-Type".to_string(), Arc::new(GoCell::new(Some("4,ENCRYPTED".to_string())))), ("Comment".to_string(), Arc::new(GoCell::new(Some("made in a test".to_string()))))])))),
        bytes: bytes::repeat(Arc::new(GoCell::new(Some(vec![0 as u8, 1 as u8, 2 as u8, 3 as u8, 250 as u8, 251 as u8, 252 as u8, 253 as u8]))), Arc::new(GoCell::new(Some(10)))),
        ..Default::default()
    })));
    let mut encoded = encoding_pem::encode_to_memory(block.clone());
    let mut encoded = { let __slice_header = GoSliceHeader::go_slice_header(&encoded); Arc::new(GoCell::new(__slice_header)) };
    print!("{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((encoded.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
    let mut input = { let __append_target = Arc::new(GoCell::new(Some(("leading text\n".to_string()).as_bytes().to_go_slice()))).clone(); let __append_values: Vec<_> = { let __slice_holder = encoded.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = input.clone(); let __append_values: Vec<_> = { let __slice_holder = Arc::new(GoCell::new(Some(("trailing text\n".to_string()).as_bytes().to_go_slice()))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *input.lock().unwrap() = __slice_header; };
    let (mut decoded, mut rest) = encoding_pem::decode(input.clone());
    let mut rest = { let __slice_header = GoSliceHeader::go_slice_header(&rest); Arc::new(GoCell::new(__slice_header)) };
    { let __go_print_arg_1 = Arc::new(GoCell::new(Some(({ let __len = ({ let __len_target = { let __field = (*decoded.lock().unwrap().as_ref().unwrap()).bytes.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64))); let __go_print_arg_2 = bytes::equal({ let __field = (*decoded.lock().unwrap().as_ref().unwrap()).bytes.clone(); __field }, { let __field = (*block.lock().unwrap().as_ref().unwrap()).bytes.clone(); __field }); let __go_print_value = println!("{} {} {} {} {}", format!("{}", (*{ let __field = (*decoded.lock().unwrap().as_ref().unwrap()).r#type.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_2), format!("{}", { let __map = { let __map_holder = (*decoded.lock().unwrap().as_ref().unwrap()).headers.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"Comment".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((rest.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap()))); __go_print_value };
    let (mut none, __tmp_1) = encoding_pem::decode(Arc::new(GoCell::new(Some(("no pem here".to_string()).as_bytes().to_go_slice())))); let __moved_tmp_1 = (*__tmp_1.lock().unwrap()).clone(); *rest.lock().unwrap() = __moved_tmp_1;;
    println!("{} {}", format!("{}", { let __nil_result = (*none.lock().unwrap()).is_none(); __nil_result }), format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((rest.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
}

fn main() {
    go_install_panic_exit();
    ::bufio::__go_init_all();
    ::bytes::__go_init_all();
    ::compress_flate::__go_init_all();
    ::compress_zlib::__go_init_all();
    ::encoding_base32::__go_init_all();
    ::encoding_base64::__go_init_all();
    ::encoding_binary::__go_init_all();
    ::encoding_pem::__go_init_all();
    ::hash::__go_init_all();
    ::hash_adler32::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    zlib_round_trip();
    base32s();
    pems();
}