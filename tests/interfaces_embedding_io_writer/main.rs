#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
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

pub trait LevelWriter: io::r#mod::Writer + std::fmt::Display + Any {
    fn __go_clone_box_level_writer(&self) -> Box<dyn LevelWriter + Send + Sync>;
    fn __go_eq_level_writer(&self, other: &(dyn LevelWriter + Send + Sync)) -> bool;
    fn level(&self) -> i64;
}

impl Clone for Box<dyn LevelWriter + Send + Sync> {
    fn clone(&self) -> Self {
        LevelWriter::__go_clone_box_level_writer(self.as_ref())
    }
}

impl io::r#mod::Writer for Box<dyn LevelWriter + Send + Sync> {
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        io::r#mod::Writer::__go_eq_writer(&(**self), other)
    }
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (**self).write(p)
    }
}

pub trait Sink: LevelWriter + std::fmt::Display + Any {
    fn __go_clone_box_sink(&self) -> Box<dyn Sink + Send + Sync>;
    fn __go_eq_sink(&self, other: &(dyn Sink + Send + Sync)) -> bool;
    fn flush(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Sink + Send + Sync> {
    fn clone(&self) -> Self {
        Sink::__go_clone_box_sink(self.as_ref())
    }
}

impl LevelWriter for Box<dyn Sink + Send + Sync> {
    fn __go_clone_box_level_writer(&self) -> Box<dyn LevelWriter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn LevelWriter + Send + Sync>
    }
    fn __go_eq_level_writer(&self, other: &(dyn LevelWriter + Send + Sync)) -> bool {
        LevelWriter::__go_eq_level_writer(&(**self), other)
    }
    fn level(&self) -> i64 {
        (**self).level()
    }
}

impl io::r#mod::Writer for Box<dyn Sink + Send + Sync> {
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        io::r#mod::Writer::__go_eq_writer(&(**self), other)
    }
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (**self).write(p)
    }
}

#[derive(Clone)]
pub struct memSink {
    pub sb: Arc<GoCell<Option<strings::builder::Builder>>>,
    pub level: Arc<GoCell<Option<i64>>>,
}

impl memSink {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.sb.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.level.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            sb: __go_clone_0_0,
            level: __go_clone_1_0,
        }
    }
}


impl Default for memSink {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            sb: __go_default_0_0,
            level: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for memSink {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.sb.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.level.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug)]
pub struct byteCount(pub Arc<GoCell<Option<i64>>>);

impl Clone for byteCount {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        byteCount(Arc::new(GoCell::new(__value)))
    }
}

impl Default for byteCount {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for byteCount {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for byteCount {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for byteCount {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for byteCount {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for byteCount {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<byteCount> for i64 {
    fn eq(&self, other: &byteCount) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<byteCount> for i64 {
    fn partial_cmp(&self, other: &byteCount) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for byteCount {
    type Output = byteCount;
    fn add(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for byteCount {
    type Output = byteCount;
    fn add(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<byteCount> for i64 {
    type Output = byteCount;
    fn add(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for byteCount {
    type Output = byteCount;
    fn sub(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for byteCount {
    type Output = byteCount;
    fn sub(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<byteCount> for i64 {
    type Output = byteCount;
    fn sub(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for byteCount {
    type Output = byteCount;
    fn mul(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for byteCount {
    type Output = byteCount;
    fn mul(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<byteCount> for i64 {
    type Output = byteCount;
    fn mul(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for byteCount {
    type Output = byteCount;
    fn div(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for byteCount {
    type Output = byteCount;
    fn div(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<byteCount> for i64 {
    type Output = byteCount;
    fn div(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for byteCount {
    type Output = byteCount;
    fn neg(self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for byteCount {
    type Output = byteCount;
    fn rem(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for byteCount {
    type Output = byteCount;
    fn rem(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<byteCount> for i64 {
    type Output = byteCount;
    fn rem(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for byteCount {
    type Output = byteCount;
    fn bitand(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for byteCount {
    type Output = byteCount;
    fn bitand(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<byteCount> for i64 {
    type Output = byteCount;
    fn bitand(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for byteCount {
    type Output = byteCount;
    fn bitor(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for byteCount {
    type Output = byteCount;
    fn bitor(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<byteCount> for i64 {
    type Output = byteCount;
    fn bitor(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for byteCount {
    type Output = byteCount;
    fn bitxor(self, other: Self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for byteCount {
    type Output = byteCount;
    fn bitxor(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<byteCount> for i64 {
    type Output = byteCount;
    fn bitxor(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for byteCount {
    type Output = byteCount;
    fn not(self) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for byteCount {
    type Output = byteCount;
    fn shl(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for byteCount {
    type Output = byteCount;
    fn shl(self, other: i32) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for byteCount {
    type Output = byteCount;
    fn shl(self, other: i8) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for byteCount {
    type Output = byteCount;
    fn shl(self, other: i16) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for byteCount {
    type Output = byteCount;
    fn shl(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for byteCount {
    type Output = byteCount;
    fn shl(self, other: u32) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for byteCount {
    type Output = byteCount;
    fn shl(self, other: u8) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for byteCount {
    type Output = byteCount;
    fn shl(self, other: u16) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for byteCount {
    type Output = byteCount;
    fn shl(self, other: u64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for byteCount {
    type Output = byteCount;
    fn shl(self, other: usize) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for byteCount {
    type Output = byteCount;
    fn shr(self, other: byteCount) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for byteCount {
    type Output = byteCount;
    fn shr(self, other: i32) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for byteCount {
    type Output = byteCount;
    fn shr(self, other: i8) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for byteCount {
    type Output = byteCount;
    fn shr(self, other: i16) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for byteCount {
    type Output = byteCount;
    fn shr(self, other: i64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for byteCount {
    type Output = byteCount;
    fn shr(self, other: u32) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for byteCount {
    type Output = byteCount;
    fn shr(self, other: u8) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for byteCount {
    type Output = byteCount;
    fn shr(self, other: u16) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for byteCount {
    type Output = byteCount;
    fn shr(self, other: u64) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for byteCount {
    type Output = byteCount;
    fn shr(self, other: usize) -> byteCount {
        byteCount(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for byteCount {}

impl Ord for byteCount {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, Default)]
pub struct lineRec {
    pub lines: Arc<GoCell<Option<Vec<String>>>>,
}

impl lineRec {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.lines.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            lines: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for lineRec {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.lines));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait Named: sort::r#mod::Interface + std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync>;
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool;
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Named + Send + Sync> {
    fn clone(&self) -> Self {
        Named::__go_clone_box_named(self.as_ref())
    }
}

impl sort::r#mod::Interface for Box<dyn Named + Send + Sync> {
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        sort::r#mod::Interface::__go_eq_interface(&(**self), other)
    }
    fn len(&self) -> i64 {
        (**self).len()
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        (**self).less(i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        (**self).swap(i, j)
    }
}

#[derive(Debug, Clone, Default)]
pub struct people(pub Arc<GoCell<Option<Vec<String>>>>);

impl Display for people {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub trait Roster: Named + std::fmt::Display + Any {
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync>;
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool;
    fn title(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Roster + Send + Sync> {
    fn clone(&self) -> Self {
        Roster::__go_clone_box_roster(self.as_ref())
    }
}

impl Named for Box<dyn Roster + Send + Sync> {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        Named::__go_eq_named(&(**self), other)
    }
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        (**self).name(i)
    }
}

impl sort::r#mod::Interface for Box<dyn Roster + Send + Sync> {
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        sort::r#mod::Interface::__go_eq_interface(&(**self), other)
    }
    fn len(&self) -> i64 {
        (**self).len()
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        (**self).less(i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        (**self).swap(i, j)
    }
}

#[derive(Debug, Clone, Default)]
pub struct team(pub Arc<GoCell<Option<Vec<String>>>>);

impl Display for team {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


impl memSink {
    pub fn write(&self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut p = Arc::new(GoCell::new((*p.lock().unwrap()).clone()));
        return { let __recv = self.sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write(p.clone()); __result };
    }

    pub fn level(&self) -> i64 {
        return (*self.level.lock().unwrap().as_ref().unwrap());
    }

    pub fn flush(&self) -> Arc<GoCell<Option<String>>> {
        let mut s = { let __recv = self.sb.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result };
        { let __recv = self.sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.reset(); __result };
        return { let __owned = s.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
}

#[derive(Clone)]
pub struct memSinkPtr(pub Arc<GoCell<Option<memSink>>>);

impl std::fmt::Display for memSinkPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl LevelWriter for memSinkPtr {
    fn level(&self) -> i64 {
        let __recv_ptr: *const memSink = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const memSink };
        let __recv = unsafe { &*__recv_ptr };
        memSink::level(__recv)
    }
    fn __go_clone_box_level_writer(&self) -> Box<dyn LevelWriter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn LevelWriter + Send + Sync>
    }
    fn __go_eq_level_writer(&self, other: &(dyn LevelWriter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<memSinkPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Sink for memSinkPtr {
    fn flush(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const memSink = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const memSink };
        let __recv = unsafe { &*__recv_ptr };
        memSink::flush(__recv)
    }
    fn __go_clone_box_sink(&self) -> Box<dyn Sink + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Sink + Send + Sync>
    }
    fn __go_eq_sink(&self, other: &(dyn Sink + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<memSinkPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl io::r#mod::Writer for memSinkPtr {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut memSink = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut memSink };
        let __recv = unsafe { &mut *__recv_ptr };
        memSink::write(__recv, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<memSinkPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl byteCount {
    pub fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut p = Arc::new(GoCell::new((*p.lock().unwrap()).clone()));
        { let __rhs = (*(byteCount(Arc::new(GoCell::new(Some(({ let __len = (*p.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))))).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + __rhs); };
        return (
            { let __arg_value = ({ let __len = (*p.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value },
            Arc::new(GoCell::new(None))
        );
    }
}

#[derive(Clone)]
pub struct byteCountPtr(pub Arc<GoCell<Option<byteCount>>>);

impl std::fmt::Display for byteCountPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl io::r#mod::Writer for byteCountPtr {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut byteCount = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut byteCount };
        let __recv = unsafe { &mut *__recv_ptr };
        byteCount::write(__recv, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byteCountPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl lineRec {
    pub fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut p = Arc::new(GoCell::new((*p.lock().unwrap()).clone()));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.lines.clone(); let __append_value = (*strings::trim_right(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((p.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value }))), Arc::new(GoCell::new(Some("\n".to_string())))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.lines.lock().unwrap() = __slice_header; };
        return (
            { let __arg_value = ({ let __len = (*p.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value },
            Arc::new(GoCell::new(None))
        );
    }
}

#[derive(Clone)]
pub struct lineRecPtr(pub Arc<GoCell<Option<lineRec>>>);

impl std::fmt::Display for lineRecPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl io::r#mod::Writer for lineRecPtr {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut lineRec = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut lineRec };
        let __recv = unsafe { &mut *__recv_ptr };
        lineRec::write(__recv, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<lineRecPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl people {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            __tmp_x < __tmp_y
        };
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }

    pub fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some({ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })))
    }
}

impl Named for people {
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        people::name(self, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<people>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct peoplePtr(pub Arc<GoCell<Option<people>>>);

impl std::fmt::Display for peoplePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Named for peoplePtr {
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const people = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const people };
        let __recv = unsafe { &*__recv_ptr };
        people::name(__recv, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<peoplePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for people {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            __tmp_x < __tmp_y
        };
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<people>() {
            false
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for peoplePtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const people = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const people };
        let __recv = unsafe { &*__recv_ptr };
        people::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const people = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const people };
        let __recv = unsafe { &*__recv_ptr };
        people::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const people = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const people };
        let __recv = unsafe { &*__recv_ptr };
        people::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<peoplePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl team {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            __tmp_x < __tmp_y
        };
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }

    pub fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some({ let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })))
    }

    pub fn title(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("team".to_string())))
    }
}

impl Named for team {
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        team::name(self, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct teamPtr(pub Arc<GoCell<Option<team>>>);

impl std::fmt::Display for teamPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Named for teamPtr {
    fn name(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::name(__recv, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Roster for team {
    fn title(&self) -> Arc<GoCell<Option<String>>> {
        team::title(self)
    }
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Roster + Send + Sync>
    }
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

impl Roster for teamPtr {
    fn title(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::title(__recv)
    }
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Roster + Send + Sync>
    }
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for team {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            __tmp_x < __tmp_y
        };
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for teamPtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn log_to(w: Arc<GoCell<Option<Box<dyn LevelWriter + Send + Sync>>>>, msg: Arc<GoCell<Option<String>>>) {
    { let __s = format!("[{}] {}\n", format!("{}", { let __arg_value = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.level(); __result }; __arg_value }), format!("{}", { let __v = (*msg.lock().unwrap().as_ref().unwrap()).clone(); __v })); (*w.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
}

pub fn new_counter() -> Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>> {
    let mut b: Arc<GoCell<Option<byteCount>>> = Arc::new(GoCell::new(Some(byteCount(Arc::new(GoCell::new(Some(0)))))));
    return Arc::new(GoCell::new(Some(Box::new(byteCountPtr(b.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>)));
}

pub fn new_recorder() -> Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>> {
    let mut r: Arc<GoCell<Option<lineRec>>> = Arc::new(GoCell::new(Some(Default::default())));
    return Arc::new(GoCell::new(Some(Box::new(lineRecPtr(r.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>)));
}

fn main() {
    go_install_panic_exit();
    ::bufio::__go_init_all();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut s: Arc<GoCell<Option<Box<dyn Sink + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(memSinkPtr(Arc::new(GoCell::new(Some(memSink { level: Arc::new(GoCell::new(Some(2))), ..Default::default() }))).clone())) as Box<dyn Sink + Send + Sync>)));
    log_to({ let __inner: Option<Box<dyn LevelWriter + Send + Sync>> = (*s.lock().unwrap()).clone().map(|__v| -> Box<dyn LevelWriter + Send + Sync> { __v }); Arc::new(GoCell::new(__inner)) }, Arc::new(GoCell::new(Some("hello".to_string()))));
    io::write_string({ let __inner: Option<Box<dyn io::r#mod::Writer + Send + Sync>> = (*s.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Writer + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Writer + Send + Sync> }); Arc::new(GoCell::new(__inner)) }, Arc::new(GoCell::new(Some("raw\n".to_string()))));
    let mut w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>> = { let __inner: Option<Box<dyn io::r#mod::Writer + Send + Sync>> = (*s.lock().unwrap()).clone().map(|__v| -> Box<dyn io::r#mod::Writer + Send + Sync> { Box::new(__v) as Box<dyn io::r#mod::Writer + Send + Sync> }); Arc::new(GoCell::new(__inner)) };
    { let __s = format!("{}", format!("{}", "end".to_string())); (*w.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    println!("{}", format!("{}", (*{ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.flush(); __result }.lock().unwrap().as_ref().unwrap())));
    let mut c = new_counter();
    { let __s = format!("{}-{}", format!("{}", 12345), format!("{}", "abc".to_string())); (*c.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    let mut bw = bufio::new_writer(c.clone());
    { let __recv = bw.clone(); let __recv_ptr: *mut bufio::r#mod::Writer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut bufio::r#mod::Writer }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some("buffered".to_string())))); __result };
    { let __recv = bw.clone(); let __recv_ptr: *mut bufio::r#mod::Writer = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut bufio::r#mod::Writer }; let __result = unsafe { &mut *__recv_ptr }.flush(); __result };
    println!("{}", format!("{}", { let __v = (*({
        let val = c.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn io::r#mod::Writer + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<byteCountPtr>() {
                typed_val.0.clone()
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut rec = new_recorder();
    { let __s = format!("{}\n", format!("{}", "first".to_string())); (*rec.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    { let __s = format!("{}\n", format!("{}", "second".to_string())); (*rec.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    {
        let (mut lr, mut ok) = ({
        let val = rec.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn io::r#mod::Writer + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<lineRecPtr>() {
                (typed_val.0.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<lineRec>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<lineRec>)), false)
        }
    });;
        if ok {
            println!("{} {}", format!("{}", ({ let __len = ({ let __len_target = { let __field = (*lr.lock().unwrap().as_ref().unwrap()).lines.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", { let __slice_field = (*lr.lock().unwrap().as_ref().unwrap()).lines.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*lr.lock().unwrap().as_ref().unwrap()).lines.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }));;
        }
    }
    let mut r: Arc<GoCell<Option<Box<dyn Roster + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(team(Arc::new(GoCell::new(Some(vec!["cy".to_string(), "al".to_string(), "bo".to_string()]))))) as Box<dyn Roster + Send + Sync>)));
    sort::sort({ let __inner: Option<Box<dyn sort::r#mod::Interface + Send + Sync>> = (*r.lock().unwrap()).clone().map(|__v| -> Box<dyn sort::r#mod::Interface + Send + Sync> { Box::new(__v) as Box<dyn sort::r#mod::Interface + Send + Sync> }); Arc::new(GoCell::new(__inner)) });
    println!("{} {} {} {}", format!("{}", (*{ let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.title(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.len(); __result }), format!("{}", (*{ let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name(Arc::new(GoCell::new(Some(0)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name(Arc::new(GoCell::new(Some(2)))); __result }.lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for memSink {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for lineRec {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
