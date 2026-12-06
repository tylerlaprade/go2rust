#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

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

#[derive(Debug, Clone, Default)]
pub struct Blob(pub Arc<GoCell<Option<Vec<u8>>>>);

impl Display for Blob {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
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

    let mut a = crypto_sha256::sum256(Arc::new(GoCell::new(Some(("a".to_string()).as_bytes().to_go_slice()))));
    let mut b = crypto_sha256::sum256(Arc::new(GoCell::new(Some(("b".to_string()).as_bytes().to_go_slice()))));
    let mut a2 = crypto_sha256::sum256(Arc::new(GoCell::new(Some(("a".to_string()).as_bytes().to_go_slice()))));
    println!("{} {}", format!("{}", bytes::equal(Arc::new(GoCell::new(Some({ let __array_cell = a.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))), Arc::new(GoCell::new(Some({ let __array_cell = b.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))))), format!("{}", bytes::equal(Arc::new(GoCell::new(Some({ let __array_cell = a.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))), Arc::new(GoCell::new(Some({ let __array_cell = a2.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))))));
    let mut x = Arc::new(GoCell::new(Some(vec![0xff as u8, 0x00 as u8, 0x80 as u8])));
    let mut y = Arc::new(GoCell::new(Some(vec![0xff as u8, 0x00 as u8, 0x81 as u8])));
    println!("{} {} {} {}", format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((x.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from((y.lock().unwrap().as_ref().cloned().unwrap_or_default())); __bytes_x == __bytes_y }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((x.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from((y.lock().unwrap().as_ref().cloned().unwrap_or_default())); __bytes_x != __bytes_y }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((x.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from((y.lock().unwrap().as_ref().cloned().unwrap_or_default())); __bytes_x < __bytes_y }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((y.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from((x.lock().unwrap().as_ref().cloned().unwrap_or_default())); __bytes_x >= __bytes_y }));
    let mut p: Arc<GoCell<Option<Blob>>> = Arc::new(GoCell::new(Some(Blob(Arc::new(GoCell::new(Some(vec![0xc3 as u8, 0x28 as u8])))))));let mut q: Arc<GoCell<Option<Blob>>> = Arc::new(GoCell::new(Some(Blob(Arc::new(GoCell::new(Some(vec![0xc3 as u8, 0x28 as u8])))))));
    println!("{} {} {}", format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from({ let __bytes = { let __named_slice = p.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __bytes_guard = __bytes.lock().unwrap(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value }); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from({ let __bytes = { let __named_slice = q.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __bytes_guard = __bytes.lock().unwrap(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value }); __bytes_x == __bytes_y }), format!("{}", bytes::compare(x.clone(), y.clone())), format!("{}", bytes::has_prefix(y.clone(), Arc::new(GoCell::new(Some(vec![0xff as u8]))))));
    println!("{} {} {}", format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((x.lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = ("plain".to_string()).as_bytes().to_vec(); __bytes_x == __bytes_y }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = ("plain".to_string()).as_bytes().to_vec(); let __bytes_y: std::vec::Vec<u8> = std::vec::Vec::from({ let __bytes = { let __named_slice = p.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __bytes_guard = __bytes.lock().unwrap(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value }); __bytes_x != __bytes_y }), format!("{}", { let __bytes_x: std::vec::Vec<u8> = std::vec::Vec::from((Arc::new(GoCell::new(Some(("ok".to_string()).as_bytes().to_go_slice()))).lock().unwrap().as_ref().cloned().unwrap_or_default())); let __bytes_y: std::vec::Vec<u8> = ("ok".to_string()).as_bytes().to_vec(); __bytes_x == __bytes_y }));
}