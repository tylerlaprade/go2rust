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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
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
    ::bytes::__go_init_all();
    ::container_list::__go_init_all();
    ::encoding_ascii85::__go_init_all();
    ::image_color::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::text_scanner::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut r = strings::new_replacer(Arc::new(GoCell::new(Some(vec!["<".to_string(), "&lt;".to_string(), ">".to_string(), "&gt;".to_string(), "a".to_string(), "A".to_string()]))));
    println!("{}", format!("{}", (*{ let __recv = r.clone(); let __recv_ptr: *mut strings::replace::Replacer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::replace::Replacer }; let __result = unsafe { &mut *__recv_ptr }.replace(Arc::new(GoCell::new(Some("<a href> banana </a>".to_string())))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut s: Arc<GoCell<Option<text_scanner::r#mod::Scanner>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __method_args = (Arc::new(GoCell::new(Some(Box::new(strings::reader::ReaderPtr(strings::new_reader(Arc::new(GoCell::new(Some("x := 3.5 + foo(\"str\") // comment".to_string())))).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>))),); { let __recv = s.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.init(__method_args.0); __result } };
    { let new_val = "ex".to_string(); *(*(*s.lock().unwrap().as_ref().unwrap()).position.lock().unwrap().as_ref().unwrap()).filename.lock().unwrap() = Some(new_val); };
    let mut tok = { let __recv = s.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.scan(); __result };
    while { let __tmp_x = tok; let __tmp_y = text_scanner::E_O_F as i32; __tmp_x != __tmp_y } {
        print!("{}:{} ", format!("{}", (*text_scanner::token_string(Arc::new(GoCell::new(Some(tok)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = s.clone(); let __recv_ptr: *mut text_scanner::r#mod::Scanner = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut text_scanner::r#mod::Scanner }; let __result = unsafe { &mut *__recv_ptr }.token_text(); __result }.lock().unwrap().as_ref().unwrap())));
        { let new_val = { let __recv = s.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.scan(); __result }; tok = new_val; };
    }
    println!();
    let mut buf = Arc::new(GoCell::new(Some(vec![0u8; (encoding_ascii85::max_encoded_len(Arc::new(GoCell::new(Some(5))))) as usize])));
    let mut n = encoding_ascii85::encode(buf.clone(), Arc::new(GoCell::new(Some(("hello".to_string()).as_bytes().to_go_slice()))));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some({
        let __seq_holder = buf.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (n) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
    let mut c = Arc::new(GoCell::new(Some(image_color::r#mod::RGBA { r: Arc::new(GoCell::new(Some(255 as u8))), g: Arc::new(GoCell::new(Some(128 as u8))), b: Arc::new(GoCell::new(Some(0 as u8))), a: Arc::new(GoCell::new(Some(255 as u8))), ..Default::default() })));
    let (mut rr, mut g, mut b, mut a) = { let __recv = c.clone(); let __recv_ptr: *const image_color::r#mod::RGBA = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const image_color::r#mod::RGBA }; let __result = unsafe { &*__recv_ptr }.r_g_b_a(); __result };
    let mut gray = Arc::new(GoCell::new(Some(({
        let val = (*image_color::GrayModel.lock().unwrap().as_ref().unwrap()).convert(Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn image_color::r#mod::Color + Send + Sync>)))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn image_color::r#mod::Color + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<image_color::r#mod::Gray>() {
            typed_val.__go_value_clone()
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }))));
    println!("{} {} {} {} {}", format!("{}", rr), format!("{}", g), format!("{}", b), format!("{}", a), format!("{}", (*{ let __field = (*gray.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut l = container_list::new();
    { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_back(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))); __result };
    { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_front(Arc::new(GoCell::new(Some(Box::new(0i64) as Box<dyn Any + Send + Sync>)))); __result };
    { let __recv = l.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.push_back(Arc::new(GoCell::new(Some(Box::new(2i64) as Box<dyn Any + Send + Sync>)))); __result };
    let mut e = { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.front(); __result };
    while { let __nil_result = (*e.lock().unwrap()).is_some(); __nil_result } {
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", { let __text = match (*e.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); let __print_is_string_0 = { let __print_holder = (*e.lock().unwrap().as_ref().unwrap()).value.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_1 = true; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });
        { let new_val = { let __recv = e.clone(); let __recv_ptr: *const container_list::r#mod::Element = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::Element }; let __result = unsafe { &*__recv_ptr }.next(); __result }.clone(); e = new_val; };
    }
    println!("{}", format!("{}", { let __recv = l.clone(); let __recv_ptr: *const container_list::r#mod::List = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const container_list::r#mod::List }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut xs = Arc::new(GoCell::new(Some(vec![1i64, 3i64, 5i64, 7i64, 9i64])));
    let xs_closure_clone = xs.clone(); println!("{} {}", format!("{}", sort::search_ints(xs_closure_clone.clone(), Arc::new(GoCell::new(Some(6))))), format!("{}", sort::search(Arc::new(GoCell::new(Some({ let __arg_value = ({ let __len = (*xs_closure_clone.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value }))), Arc::new(GoCell::new(Some({ let xs_closure_clone_closure_clone = xs_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __tmp_x = { let __seq = { let __seq_holder = xs_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
            let __tmp_y = 7;
            __tmp_x >= __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))))));
    println!("{} {} {}", format!("{}", unicode_utf8::rune_count_in_string(Arc::new(GoCell::new(Some("h\u{e9}llo".to_string()))))), format!("{}", unicode_utf8::valid_string(Arc::new(GoCell::new(Some("ok".to_string()))))), format!("{}", unicode_utf8::rune_len(Arc::new(GoCell::new(Some(('\u{4e16}' as i32)))))));
}