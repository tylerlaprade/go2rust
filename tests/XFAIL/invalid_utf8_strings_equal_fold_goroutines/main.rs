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
use std::thread;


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

#[derive(Debug)]
pub struct namedString(pub Arc<GoCell<Option<String>>>);

impl Clone for namedString {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        namedString(Arc::new(GoCell::new(__value)))
    }
}

impl Default for namedString {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for namedString {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for namedString {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for namedString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for namedString {}

impl Ord for namedString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for namedString {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for namedString {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for namedString {
    type Output = namedString;
    fn add(self, other: Self) -> namedString {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        namedString(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for namedString {
    type Output = namedString;
    fn add(self, other: String) -> namedString {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        namedString(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for namedString {
    type Output = namedString;
    fn add(self, other: &str) -> namedString {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        namedString(Arc::new(GoCell::new(Some(__joined))))
    }
}


fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut ready = GoChannel::<AnonymousStruct1>::new();
    let ready_thread = ready.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        ready_thread.close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    ready.recv().unwrap_or_default();
    let mut badA = Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some(vec![0xfa as u8]))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap())));
    let mut badB = Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some(vec![0xfb as u8]))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap())));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", { let __v = (*badA.lock().unwrap().as_ref().unwrap()).clone(); __v }, "A".to_string()); __arg_value }))), Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", { let __v = (*badB.lock().unwrap().as_ref().unwrap()).clone(); __v }, "a".to_string()); __arg_value }))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", { let __v = (*badA.lock().unwrap().as_ref().unwrap()).clone(); __v }, "A".to_string()); __arg_value }))), Arc::new(GoCell::new(Some("\u{fffd}a".to_string()))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", { let __v = (*badA.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*badB.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }))), Arc::new(GoCell::new(Some("\u{fffd}".to_string()))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some({ let __arg_value = (*namedString(Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*badA.lock().unwrap().as_ref().unwrap()).clone(); __v }, "Go".to_string()))))).0.lock().unwrap().as_ref().unwrap()).clone(); __arg_value }))), Arc::new(GoCell::new(Some({ let __arg_value = format!("{}{}", { let __v = (*badB.lock().unwrap().as_ref().unwrap()).clone(); __v }, "gO".to_string()); __arg_value }))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some("Apple".to_string()))), Arc::new(GoCell::new(Some("APPLE".to_string()))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some("\u{212a}elvin".to_string()))), Arc::new(GoCell::new(Some("kelvin".to_string()))))));
    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some("\u{df}".to_string()))), Arc::new(GoCell::new(Some("ss".to_string()))))));
    const collision: &'static str = "\u{fdd0}\u{fdd1}fa";

    println!("{}", format!("{}", strings::equal_fold(Arc::new(GoCell::new(Some("\u{fdd0}\u{fdd1}fa".to_string()))), Arc::new(GoCell::new(Some("\u{fdd0}\u{fdd1}FA".to_string()))))));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
