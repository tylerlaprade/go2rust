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

/// fmt calls no String method on a value it reaches through an unexported
/// field, whichever package declares the value's type: time.Duration,
/// time.Month and time.Weekday print their numbers there.
#[derive(Clone)]
pub struct Server {
    pub addr: Arc<GoCell<Option<String>>>,
    pub timeout__lower: Arc<GoCell<Option<time::r#mod::Duration_>>>,
    pub timeout: Arc<GoCell<Option<time::r#mod::Duration_>>>,
    pub month__lower: Arc<GoCell<Option<time::r#mod::Month>>>,
    pub month: Arc<GoCell<Option<time::r#mod::Month>>>,
    pub day: Arc<GoCell<Option<time::r#mod::Weekday>>>,
    pub backoffs__lower: Arc<GoCell<Option<Vec<time::r#mod::Duration_>>>>,
    pub backoffs: Arc<GoCell<Option<Vec<time::r#mod::Duration_>>>>,
    pub retries: Arc<GoCell<Option<i64>>>,
}

impl Server {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.addr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.timeout__lower.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.timeout.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.month__lower.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = { let __guard = self.month.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_5_0 = { let __guard = self.day.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_6_0 = { let __guard = self.backoffs__lower.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_7_0 = { let __guard = self.backoffs.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_8_0 = { let __guard = self.retries.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            addr: __go_clone_0_0,
            timeout__lower: __go_clone_1_0,
            timeout: __go_clone_2_0,
            month__lower: __go_clone_3_0,
            month: __go_clone_4_0,
            day: __go_clone_5_0,
            backoffs__lower: __go_clone_6_0,
            backoffs: __go_clone_7_0,
            retries: __go_clone_8_0,
        }
    }
}


impl Default for Server {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0)))))));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0)))))));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(0)))))));
        let __go_default_4_0 = Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(0)))))));
        let __go_default_5_0 = Arc::new(GoCell::new(Some(time::r#mod::Weekday(Arc::new(GoCell::new(Some(0)))))));
        let __go_default_6_0 = Arc::new(GoCell::new(None));
        let __go_default_7_0 = Arc::new(GoCell::new(None));
        let __go_default_8_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            addr: __go_default_0_0,
            timeout__lower: __go_default_1_0,
            timeout: __go_default_2_0,
            month__lower: __go_default_3_0,
            month: __go_default_4_0,
            day: __go_default_5_0,
            backoffs__lower: __go_default_6_0,
            backoffs: __go_default_7_0,
            retries: __go_default_8_0,
        }
    }
}

impl std::fmt::Display for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.addr.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.addr.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", { let __hidden = (*self.timeout__lower.lock().unwrap().as_ref().unwrap()).0.clone(); let __hidden_value = (*__hidden.lock().unwrap().as_ref().unwrap()).clone(); format!("{}", __hidden_value) }));
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.timeout.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.timeout.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_3 = go_format_plus(__go_plus, || format!("{}", { let __hidden = (*self.month__lower.lock().unwrap().as_ref().unwrap()).0.clone(); let __hidden_value = (*__hidden.lock().unwrap().as_ref().unwrap()).clone(); format!("{}", __hidden_value) }));
        let __go_fmt_4 = if __go_plus { format!("{:#}", (*self.month.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.month.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_5 = go_format_plus(__go_plus, || format!("{}", { let __hidden = (*self.day.lock().unwrap().as_ref().unwrap()).0.clone(); let __hidden_value = (*__hidden.lock().unwrap().as_ref().unwrap()).clone(); format!("{}", __hidden_value) }));
        let __go_fmt_6 = go_format_plus(__go_plus, || format!("{}", { let __hidden_guard = self.backoffs__lower.lock().unwrap(); let __hidden_items: Vec<String> = __hidden_guard.as_ref().map(|__hidden_seq| __hidden_seq.iter().map(|__hidden_item| { let __hidden = __hidden_item.0.clone(); let __hidden_value = (*__hidden.lock().unwrap().as_ref().unwrap()).clone(); format!("{}", __hidden_value) }).collect()).unwrap_or_default(); format!("[{}]", __hidden_items.join(" ")) }));
        let __go_fmt_7 = go_format_plus(__go_plus, || format!("{}", format_slice(&self.backoffs)));
        let __go_fmt_8 = if __go_plus { format!("{:#}", (*self.retries.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.retries.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{addr:{} timeout:{} Timeout:{} month:{} Month:{} day:{} backoffs:{} Backoffs:{} retries:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5, __go_fmt_6, __go_fmt_7, __go_fmt_8);
        }
        write!(f, "{{{} {} {} {} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5, __go_fmt_6, __go_fmt_7, __go_fmt_8)
    }
}


fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    let mut s = Arc::new(GoCell::new(Some(Server {
        addr: Arc::new(GoCell::new(Some(":80".to_string()))),
        timeout__lower: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((5 as i64 * time::SECOND) as i64))))))),
        timeout: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((1500 as i64 * time::MILLISECOND) as i64))))))),
        month__lower: Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::MARCH as i64))))))),
        month: Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::MARCH as i64))))))),
        day: Arc::new(GoCell::new(Some(time::r#mod::Weekday(Arc::new(GoCell::new(Some(time::FRIDAY as i64))))))),
        backoffs__lower: Arc::new(GoCell::new(Some(vec![time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MILLISECOND as i64)))), time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::MINUTE) as i64))))]))),
        backoffs: Arc::new(GoCell::new(Some(vec![time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64))))]))),
        retries: Arc::new(GoCell::new(Some(3))),
        ..Default::default()
    })));
    print!("{}\n{}\n", format!("{}", go_format_plus(false, || format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }))), format!("{:#}", go_format_plus(true, || format!("{:#}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }))));
    println!("{}", go_format_plus(false, || format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    println!("{} {} {} {}", format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).timeout__lower.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).month__lower.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).day.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __slice_field = (*s.lock().unwrap().as_ref().unwrap()).backoffs__lower.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).backoffs__lower.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }));
    let mut p = s.clone();
    print!("{:#}\n", go_format_plus(true, || format!("{:#}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", Server { addr: Arc::new(GoCell::new(Some(String::new()))), timeout__lower: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0))))))), timeout: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0))))))), month__lower: Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(0))))))), month: Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(0))))))), day: Arc::new(GoCell::new(Some(time::r#mod::Weekday(Arc::new(GoCell::new(Some(0))))))), backoffs__lower: Default::default(), backoffs: Default::default(), retries: Arc::new(GoCell::new(Some(0))) })))))).lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for Server {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
