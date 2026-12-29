#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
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

#[derive(Debug)]
pub struct celsius(pub Arc<GoCell<Option<f64>>>);

impl Clone for celsius {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        celsius(Arc::new(GoCell::new(__value)))
    }
}

impl Default for celsius {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for celsius {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for celsius {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for celsius {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for celsius {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for celsius {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<celsius> for f64 {
    fn eq(&self, other: &celsius) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<celsius> for f64 {
    fn partial_cmp(&self, other: &celsius) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for celsius {
    type Output = celsius;
    fn add(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for celsius {
    type Output = celsius;
    fn add(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<celsius> for f64 {
    type Output = celsius;
    fn add(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for celsius {
    type Output = celsius;
    fn sub(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for celsius {
    type Output = celsius;
    fn sub(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<celsius> for f64 {
    type Output = celsius;
    fn sub(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for celsius {
    type Output = celsius;
    fn mul(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for celsius {
    type Output = celsius;
    fn mul(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<celsius> for f64 {
    type Output = celsius;
    fn mul(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for celsius {
    type Output = celsius;
    fn div(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for celsius {
    type Output = celsius;
    fn div(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<celsius> for f64 {
    type Output = celsius;
    fn div(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for celsius {
    type Output = celsius;
    fn neg(self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct reading(pub Arc<GoCell<Option<f32>>>);

impl Clone for reading {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        reading(Arc::new(GoCell::new(__value)))
    }
}

impl Default for reading {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for reading {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, true))
    }
}

impl PartialEq for reading {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f32> for reading {
    fn eq(&self, other: &f32) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for reading {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f32> for reading {
    fn partial_cmp(&self, other: &f32) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<reading> for f32 {
    fn eq(&self, other: &reading) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<reading> for f32 {
    fn partial_cmp(&self, other: &reading) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for reading {
    type Output = reading;
    fn add(self, other: Self) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f32> for reading {
    type Output = reading;
    fn add(self, other: f32) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<reading> for f32 {
    type Output = reading;
    fn add(self, other: reading) -> reading {
        reading(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for reading {
    type Output = reading;
    fn sub(self, other: Self) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f32> for reading {
    type Output = reading;
    fn sub(self, other: f32) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<reading> for f32 {
    type Output = reading;
    fn sub(self, other: reading) -> reading {
        reading(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for reading {
    type Output = reading;
    fn mul(self, other: Self) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f32> for reading {
    type Output = reading;
    fn mul(self, other: f32) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<reading> for f32 {
    type Output = reading;
    fn mul(self, other: reading) -> reading {
        reading(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for reading {
    type Output = reading;
    fn div(self, other: Self) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f32> for reading {
    type Output = reading;
    fn div(self, other: f32) -> reading {
        reading(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<reading> for f32 {
    type Output = reading;
    fn div(self, other: reading) -> reading {
        reading(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for reading {
    type Output = reading;
    fn neg(self) -> reading {
        reading(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


pub(crate) struct GoGlobalMapSync<T> {
    slot: std::sync::Mutex<std::sync::Arc<GoCell<Option<T>>>>,
}
// A lock of the map, which keeps the map's handle while it is held.
pub(crate) struct GoGlobalMapGuard<T: 'static> {
    guard: GoCellGuard<'static, Option<T>>,
    _handle: std::sync::Arc<GoCell<Option<T>>>,
}
impl<T: 'static> std::ops::Deref for GoGlobalMapGuard<T> {
    type Target = Option<T>;
    fn deref(&self) -> &Option<T> { &self.guard }
}
impl<T: 'static> std::ops::DerefMut for GoGlobalMapGuard<T> {
    fn deref_mut(&mut self) -> &mut Option<T> { &mut self.guard }
}
impl<T: 'static> GoGlobalMapSync<T> {
    pub(crate) fn new() -> Self {
        Self { slot: std::sync::Mutex::new(std::sync::Arc::new(GoCell::new(None))) }
    }
    pub(crate) fn clone(&self) -> std::sync::Arc<GoCell<Option<T>>> {
        self.slot.lock().unwrap().clone()
    }
    // Assigning a map to the variable makes it that map's handle.
    pub(crate) fn set(&self, handle: std::sync::Arc<GoCell<Option<T>>>) {
        *self.slot.lock().unwrap() = handle;
    }
    pub(crate) fn lock(&self) -> std::sync::LockResult<GoGlobalMapGuard<T>> {
        let handle = self.clone();
        // The guard keeps the handle, and is dropped before it.
        let mutex: &'static GoCell<Option<T>> = unsafe { &*std::sync::Arc::as_ptr(&handle) };
        match mutex.lock() {
            Ok(guard) => Ok(GoGlobalMapGuard { guard, _handle: handle }),
            Err(poisoned) => Err(std::sync::PoisonError::new(GoGlobalMapGuard { guard: poisoned.into_inner(), _handle: handle })),
        }
    }
}

pub(crate) static values_1: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<u64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static names: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *values_1.lock().unwrap() = None;
    *names.lock().unwrap() = Some(Vec::nil());
    {
        let mut __go_map = BTreeMap::<String, Arc<GoCell<Option<u64>>>>::new();
        __go_map.insert("zero".to_string(), Arc::new(GoCell::new(Some(0))));
        __go_map.insert("minus zero".to_string(), Arc::new(GoCell::new(Some((9223372036854775808u64)))));
        __go_map.insert("five".to_string(), Arc::new(GoCell::new(Some(0x4014000000000000))));
        __go_map.insert("infinity".to_string(), Arc::new(GoCell::new(Some(0x7ff0000000000000))));
        __go_map.insert("minus infinity".to_string(), Arc::new(GoCell::new(Some(0xfff0000000000000))));
        __go_map.insert("quiet".to_string(), Arc::new(GoCell::new(Some(0x7ff8000000000004))));
        __go_map.insert("minus quiet".to_string(), Arc::new(GoCell::new(Some(0xfff8000000000008))));
        __go_map.insert("signaling".to_string(), Arc::new(GoCell::new(Some(0x7ff0000000000003))));
        __go_map.insert("minus signaling".to_string(), Arc::new(GoCell::new(Some(0xfff0000000000010))));
        *values_1.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_slice = Vec::<String>::with_capacity(9);
        __go_slice.push("zero".to_string());
        __go_slice.push("minus zero".to_string());
        __go_slice.push("five".to_string());
        __go_slice.push("infinity".to_string());
        __go_slice.push("minus infinity".to_string());
        __go_slice.push("quiet".to_string());
        __go_slice.push("minus quiet".to_string());
        __go_slice.push("signaling".to_string());
        __go_slice.push("minus signaling".to_string());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *names.lock().unwrap() = Some(__go_slice);
    }
}


pub fn hash(sum: Arc<GoCell<Option<u64>>>, bits: Arc<GoCell<Option<u64>>>) -> u64 {
    return { let __tmp_x = ({ let __tmp_x = { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*bits.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x ^ __tmp_y }); let __tmp_y = 1099511628211 as u64; __tmp_x * __tmp_y };
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    __go_init_all();
    let mut builtin: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));let mut library: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));let mut single: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));let mut named: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(0)));
    { let __range_holder = names.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for i in __range_values.iter() {
        { let __range_holder = names.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for j in __range_values.iter() {
        let (mut x, mut y) = ({ let __tuple_value = math::float64frombits(Arc::new(GoCell::new(Some({ let __arg_value = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(i)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; __arg_value })))); __tuple_value }, { let __tuple_value = math::float64frombits(Arc::new(GoCell::new(Some({ let __arg_value = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(j)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; __arg_value })))); __tuple_value });
        if { let __tmp_x = x; let __tmp_y = x; __tmp_x == __tmp_y } && { let __tmp_x = y; let __tmp_y = y; __tmp_x == __tmp_y } {
        print!("{}, {}: {} {} {} {}\n", format!("{}", i), format!("{}", j), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some({ let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))))), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some({ let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } })))))), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some(math::min(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y)))))))))), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some(math::max(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y)))))))))));
    }
        for v in vec![{ let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } }, { let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } }, { let __l = { let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } }; let __r = (1.0 as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } }].iter().copied() {
        { let new_val = { let __call_arg1 = Arc::new(GoCell::new(Some(math::float64bits(Arc::new(GoCell::new(Some(v.clone()))))))); hash(
    Arc::new(GoCell::new(Some({ let __arg_holder = builtin.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) }; *builtin.lock().unwrap() = Some(new_val); };
    }
        { let new_val = hash(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __call_arg1 = Arc::new(GoCell::new(Some(math::float64bits(Arc::new(GoCell::new(Some(math::min(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y))))))))))); hash(
    Arc::new(GoCell::new(Some({ let __arg_holder = library.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) }; __arg_value }))),
            Arc::new(GoCell::new(Some(math::float64bits(Arc::new(GoCell::new(Some(math::max(Arc::new(GoCell::new(Some(x))), Arc::new(GoCell::new(Some(y)))))))))))
        ); *library.lock().unwrap() = Some(new_val); };
        { let new_val = hash(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __call_arg1 = Arc::new(GoCell::new(Some({ let __arg_value = math::float64bits(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_float = *celsius(Arc::new(GoCell::new(Some({ let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))).0.lock().unwrap().as_ref().unwrap(); __named_float } as f64; __arg_value })))); __arg_value }))); hash(
    Arc::new(GoCell::new(Some({ let __arg_holder = named.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) }; __arg_value }))),
            Arc::new(GoCell::new(Some({ let __arg_value = math::float64bits(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_float = *celsius(Arc::new(GoCell::new(Some({ let __l = (x as f64); let __r = (y as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } })))).0.lock().unwrap().as_ref().unwrap(); __named_float } as f64; __arg_value })))); __arg_value })))
        ); *named.lock().unwrap() = Some(new_val); };
        let (mut a, mut b) = ({ let __tuple_value = math::float32frombits(Arc::new(GoCell::new(Some({ let __arg_value = (({ let __tmp_x = { let __tmp_x = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(i)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 32; __tmp_x >> __tmp_y }; let __tmp_y = { let __tmp_x = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(i)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 0xff as u64; __tmp_x & __tmp_y }; __tmp_x | __tmp_y })) as u32; __arg_value })))); __tuple_value }, { let __tuple_value = math::float32frombits(Arc::new(GoCell::new(Some({ let __arg_value = (({ let __tmp_x = { let __tmp_x = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(j)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 32; __tmp_x >> __tmp_y }; let __tmp_y = { let __tmp_x = { let __map = { let __map_holder = values_1.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(j)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 0xff as u64; __tmp_x & __tmp_y }; __tmp_x | __tmp_y })) as u32; __arg_value })))); __tuple_value });
        { let new_val = hash(
            Arc::new(GoCell::new(Some({ let __arg_value = { let __call_arg1 = Arc::new(GoCell::new(Some(math::float32bits(Arc::new(GoCell::new(Some({ let __l = (a as f32); let __r = (b as f32); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))) as u64))); hash(
    Arc::new(GoCell::new(Some({ let __arg_holder = single.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) }; __arg_value }))),
            Arc::new(GoCell::new(Some(math::float32bits(Arc::new(GoCell::new(Some({ let __l = (a as f32); let __r = (b as f32); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r > __l || (__r == __l && __r.is_sign_positive()) { __r } else { __l } })))) as u64)))
        ); *single.lock().unwrap() = Some(new_val); };
        { let new_val = { let __call_arg1 = Arc::new(GoCell::new(Some({ let __arg_value = math::float32bits(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_float = *reading(Arc::new(GoCell::new(Some({ let __l = (a as f32); let __r = (b as f32); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))).0.lock().unwrap().as_ref().unwrap(); __named_float } as f32; __arg_value })))) as u64; __arg_value }))); hash(
    Arc::new(GoCell::new(Some({ let __arg_holder = single.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) }; *single.lock().unwrap() = Some(new_val); };
    } }
    } }
    let mut n = math::float64frombits(Arc::new(GoCell::new(Some(0x7ff0000000000003 as u64))));
    let mut got = Arc::new(GoCell::new(Some(format!("{} {} {} {} {} {}", format!("{}", format!("{:x}", { let __v = (*builtin.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", format!("{:x}", { let __v = (*library.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", format!("{:x}", { let __v = (*single.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", format!("{:x}", { let __v = (*named.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some({ let __l = (0.0 as f64); let __r = (n as f64); if __l.is_nan() || __r.is_nan() { __l + __r } else if __r < __l || (__r == __l && __r.is_sign_negative()) { __r } else { __l } })))))), format!("{}", format!("{:x}", math::float64bits(Arc::new(GoCell::new(Some(math::min(Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(n))))))))))))));
    let mut want = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("arm64".to_string(), Arc::new(GoCell::new(Some("3e68bddf612ebd1e 1f684dbfe7a24164 a5323878a5752c62 f52170b003ef0118 7ff8000000000003 7ff8000000000003".to_string())))), ("amd64".to_string(), Arc::new(GoCell::new(Some("16a8b588ad1b9d8b 8c189bd7ef53e88 e7dd51c6c7379d8b 62d1331d604a936e 7ff0000000000003 7ff8000000000001".to_string()))))]))));
    if { let __tmp_x = ({ let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = { let __map = { let __map_holder = want.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&runtime::G_O_A_R_C_H.to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }; __tmp_x != __tmp_y } {
        println!("{} {}", format!("{}", runtime::G_O_A_R_C_H), format!("{}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
