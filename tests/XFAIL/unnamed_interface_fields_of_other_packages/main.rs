#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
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

pub trait nameResolver: std::fmt::Display + Any {
    fn __go_clone_box_name_resolver(&self) -> Box<dyn nameResolver + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_name_resolver(&self, other: &(dyn nameResolver + Send + Sync)) -> bool;
    fn find_name(&self, name: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn nameResolver + Send + Sync> {
    fn clone(&self) -> Self {
        nameResolver::__go_clone_box_name_resolver(self.as_ref())
    }
}

pub trait numberResolver: std::fmt::Display + Any {
    fn __go_clone_box_number_resolver(&self) -> Box<dyn numberResolver + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_number_resolver(&self, other: &(dyn numberResolver + Send + Sync)) -> bool;
    fn find_number(&self, number: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);
}

impl Clone for Box<dyn numberResolver + Send + Sync> {
    fn clone(&self) -> Self {
        numberResolver::__go_clone_box_number_resolver(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct writeOptions {
    pub resolver: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>>,
}

impl writeOptions {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.resolver.clone();
        Self {
            resolver: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for writeOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.resolver.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct table_(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>);

impl Display for table_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_map(&self.0))
    }
}


#[derive(Debug)]
pub struct label_(pub Arc<GoCell<Option<String>>>);

impl Clone for label_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        label_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for label_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for label_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for label_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for label_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for label_ {}

impl Ord for label_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for label_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for label_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for label_ {
    type Output = label_;
    fn add(self, other: Self) -> label_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        label_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for label_ {
    type Output = label_;
    fn add(self, other: String) -> label_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        label_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for label_ {
    type Output = label_;
    fn add(self, other: &str) -> label_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        label_(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone)]
pub struct constant {
    pub value: Arc<GoCell<Option<f64>>>,
}

impl constant {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
        }
    }
}


impl Default for constant {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            value: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for constant {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.value.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct thing(pub Arc<GoCell<Option<i64>>>);

impl Clone for thing {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        thing(Arc::new(GoCell::new(__value)))
    }
}

impl Default for thing {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for thing {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for thing {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for thing {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for thing {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for thing {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<thing> for i64 {
    fn eq(&self, other: &thing) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<thing> for i64 {
    fn partial_cmp(&self, other: &thing) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for thing {
    type Output = thing;
    fn add(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for thing {
    type Output = thing;
    fn add(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<thing> for i64 {
    type Output = thing;
    fn add(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for thing {
    type Output = thing;
    fn sub(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for thing {
    type Output = thing;
    fn sub(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<thing> for i64 {
    type Output = thing;
    fn sub(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for thing {
    type Output = thing;
    fn mul(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for thing {
    type Output = thing;
    fn mul(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<thing> for i64 {
    type Output = thing;
    fn mul(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for thing {
    type Output = thing;
    fn div(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for thing {
    type Output = thing;
    fn div(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<thing> for i64 {
    type Output = thing;
    fn div(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for thing {
    type Output = thing;
    fn neg(self) -> thing {
        thing(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for thing {
    type Output = thing;
    fn rem(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for thing {
    type Output = thing;
    fn rem(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<thing> for i64 {
    type Output = thing;
    fn rem(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for thing {
    type Output = thing;
    fn bitand(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for thing {
    type Output = thing;
    fn bitand(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<thing> for i64 {
    type Output = thing;
    fn bitand(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for thing {
    type Output = thing;
    fn bitor(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for thing {
    type Output = thing;
    fn bitor(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<thing> for i64 {
    type Output = thing;
    fn bitor(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for thing {
    type Output = thing;
    fn bitxor(self, other: Self) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for thing {
    type Output = thing;
    fn bitxor(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<thing> for i64 {
    type Output = thing;
    fn bitxor(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for thing {
    type Output = thing;
    fn not(self) -> thing {
        thing(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for thing {
    type Output = thing;
    fn shl(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for thing {
    type Output = thing;
    fn shl(self, other: i32) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for thing {
    type Output = thing;
    fn shl(self, other: i8) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for thing {
    type Output = thing;
    fn shl(self, other: i16) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for thing {
    type Output = thing;
    fn shl(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for thing {
    type Output = thing;
    fn shl(self, other: u32) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for thing {
    type Output = thing;
    fn shl(self, other: u8) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for thing {
    type Output = thing;
    fn shl(self, other: u16) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for thing {
    type Output = thing;
    fn shl(self, other: u64) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for thing {
    type Output = thing;
    fn shl(self, other: usize) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for thing {
    type Output = thing;
    fn shr(self, other: thing) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for thing {
    type Output = thing;
    fn shr(self, other: i32) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for thing {
    type Output = thing;
    fn shr(self, other: i8) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for thing {
    type Output = thing;
    fn shr(self, other: i16) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for thing {
    type Output = thing;
    fn shr(self, other: i64) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for thing {
    type Output = thing;
    fn shr(self, other: u32) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for thing {
    type Output = thing;
    fn shr(self, other: u8) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for thing {
    type Output = thing;
    fn shr(self, other: u16) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for thing {
    type Output = thing;
    fn shr(self, other: u64) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for thing {
    type Output = thing;
    fn shr(self, other: usize) -> thing {
        thing(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for thing {}

impl Ord for thing {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub trait AnonymousInterface1: nameResolver + numberResolver + std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn find_all(&self) -> Arc<GoCell<Option<Vec<String>>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

impl nameResolver for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn __go_clone_box_name_resolver(&self) -> Box<dyn nameResolver + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn nameResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        nameResolver::__go_as_any(&**self)
    }
    fn __go_eq_name_resolver(&self, other: &(dyn nameResolver + Send + Sync)) -> bool {
        nameResolver::__go_eq_name_resolver(&(**self), other)
    }
    fn find_name(&self, name: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (**self).find_name(name)
    }
}

impl numberResolver for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn __go_clone_box_number_resolver(&self) -> Box<dyn numberResolver + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn numberResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        nameResolver::__go_as_any(&**self)
    }
    fn __go_eq_number_resolver(&self, other: &(dyn numberResolver + Send + Sync)) -> bool {
        numberResolver::__go_eq_number_resolver(&(**self), other)
    }
    fn find_number(&self, number: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        (**self).find_number(number)
    }
}

#[derive(Clone, Default)]
pub struct __options_Boxed__float64 {
    pub source: Arc<GoCell<Option<Unknown>>>,
}

impl __options_Boxed__float64 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.source.clone();
        Self {
            source: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for __options_Boxed__float64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.source.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl table_ {
    pub fn find_name(&self, name: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let (mut n, mut ok) = { let __map = { let __map_holder = self.0.clone().clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(0))), false) } };
        if !ok {
        return (
            0,
            { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("{}{}", "no name ".to_string(), { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v })))))); __arg_value }
        );
    }
        return ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }, Arc::new(GoCell::new(None)));
    }

    pub fn find_number(&self, number: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        for (name, n) in { let __range_holder = self.0.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let n = Arc::new(GoCell::new(Some(n.lock().unwrap().as_ref().unwrap().clone())));
        if { let __tmp_x = (*n.lock().unwrap().as_mut().unwrap()); let __tmp_y = { let __v = (*number.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y } {
        return (
            Arc::new(GoCell::new(Some(format!("{}{}", "found ".to_string(), name)))),
            Arc::new(GoCell::new(None))
        );
    }
    }
        (
            Arc::new(GoCell::new(Some("".to_string()))),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("no number".to_string())))))
        )
    }

    pub fn find_all(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        return Arc::new(GoCell::new(None));
    }
}

impl AnonymousInterface1 for table_ {
    fn find_all(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        table_::find_all(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = nameResolver::__go_as_any(other).downcast_ref::<table_>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct table_Ptr(pub Arc<GoCell<Option<table_>>>);

impl std::fmt::Display for table_Ptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for table_Ptr {
    fn find_all(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let __recv_ptr: *const table_ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const table_ };
        let __recv = unsafe { &*__recv_ptr };
        table_::find_all(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = nameResolver::__go_as_any(other).downcast_ref::<table_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl nameResolver for table_ {
    fn find_name(&self, name: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        table_::find_name(self, name)
    }
    fn __go_clone_box_name_resolver(&self) -> Box<dyn nameResolver + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nameResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_name_resolver(&self, other: &(dyn nameResolver + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<table_>() {
            false
        } else {
            false
        }
    }
}

impl nameResolver for table_Ptr {
    fn find_name(&self, name: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *const table_ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const table_ };
        let __recv = unsafe { &*__recv_ptr };
        table_::find_name(__recv, name)
    }
    fn __go_clone_box_name_resolver(&self) -> Box<dyn nameResolver + Send + Sync> {
        Box::new(self.clone()) as Box<dyn nameResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_name_resolver(&self, other: &(dyn nameResolver + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<table_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl numberResolver for table_ {
    fn find_number(&self, number: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        table_::find_number(self, number)
    }
    fn __go_clone_box_number_resolver(&self) -> Box<dyn numberResolver + Send + Sync> {
        Box::new(self.clone()) as Box<dyn numberResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number_resolver(&self, other: &(dyn numberResolver + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<table_>() {
            false
        } else {
            false
        }
    }
}

impl numberResolver for table_Ptr {
    fn find_number(&self, number: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *const table_ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const table_ };
        let __recv = unsafe { &*__recv_ptr };
        table_::find_number(__recv, number)
    }
    fn __go_clone_box_number_resolver(&self) -> Box<dyn numberResolver + Send + Sync> {
        Box::new(self.clone()) as Box<dyn numberResolver + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number_resolver(&self, other: &(dyn numberResolver + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<table_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl label_ {
    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()).clone())))
    }
}

impl constant {
    pub fn load(&self) -> (f64, bool) {
        return ({ let __arg_value = (*self.value.lock().unwrap().as_ref().unwrap()); __arg_value }, true);
    }
}

impl thing {
    pub fn len(&self) -> i64 {
        (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())
    }

    pub fn close(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "closed ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()))))))
    }

    pub fn accept(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "accepted ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()))))))
    }

    pub fn next(&self) -> i64 {
        return { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y };
    }
}

impl __options_Boxed__float64 {
    pub fn load(&self) -> (f64, bool) {
        (*self.source.lock().unwrap().as_ref().unwrap()).load()
    }
}

fn main() {
    go_install_panic_exit();
    ::unnamed_interface_fields_of_other_packages_options::__go_init_all();

    for t in &vec![table_(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("one".to_string(), Arc::new(GoCell::new(Some(1i64))))]))))), table_(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("two".to_string(), Arc::new(GoCell::new(Some(2i64))))])))))] {
        let mut w = Arc::new(GoCell::new(Some(writeOptions { resolver: Arc::new(GoCell::new(Some(Box::new((*t).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), ..Default::default() })));
        let mut r = Arc::new(GoCell::new(Some(unnamed_interface_fields_of_other_packages_options::r#mod::Read { strict: Arc::new(GoCell::new(Some(true))), resolver: { let __field = (*w.lock().unwrap().as_ref().unwrap()).resolver.clone(); __field }, ..Default::default() })));
        println!("{}", format!("{}", (*{ let __recv = r.clone(); let __recv_ptr: *const unnamed_interface_fields_of_other_packages_options::r#mod::Read = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const unnamed_interface_fields_of_other_packages_options::r#mod::Read }; let __result = unsafe { &*__recv_ptr }.describe(); __result }.lock().unwrap().as_ref().unwrap())));
    }
    println!("{}", format!("{}", (*{
        let __recv = unnamed_interface_fields_of_other_packages_options::r#mod::Read { ..Default::default() };
        let __result = __recv.describe();
        __result
    }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*{
        let __recv = unnamed_interface_fields_of_other_packages_options::r#mod::Pair { first: Arc::new(GoCell::new(Some(label_(Arc::new(GoCell::new(Some("left".to_string()))))))), second: Arc::new(GoCell::new(Some(label_(Arc::new(GoCell::new(Some("right".to_string()))))))), ..Default::default() };
        let __result = __recv.labels();
        __result
    }.lock().unwrap().as_ref().unwrap())));
    for p in &vec![Arc::new(GoCell::new(Some(unnamed_interface_fields_of_other_packages_options::r#mod::Pair { second: Arc::new(GoCell::new(Some(label_(Arc::new(GoCell::new(Some("b".to_string()))))))), first: Arc::new(GoCell::new(Some(label_(Arc::new(GoCell::new(Some("a".to_string()))))))), ..Default::default() })))] {
        println!("{}", format!("{}", (*{ let __recv = p.clone(); let __recv_ptr: *const unnamed_interface_fields_of_other_packages_options::r#mod::Pair = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const unnamed_interface_fields_of_other_packages_options::r#mod::Pair }; let __result = unsafe { &*__recv_ptr }.labels(); __result }.lock().unwrap().as_ref().unwrap())));
    }
    println!("{}", format!("{}", unnamed_interface_fields_of_other_packages_options::total({ let __base = { let __named_slice = unnamed_interface_fields_of_other_packages_options::r#mod::Lengths(Arc::new(GoCell::new(Some(vec![thing(Arc::new(GoCell::new(Some(1 as i64)))), thing(Arc::new(GoCell::new(Some(2 as i64))))])))); __named_slice.0.clone() }; let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push(thing(Arc::new(GoCell::new(Some(3 as i64))))); Arc::new(GoCell::new(Some(unnamed_interface_fields_of_other_packages_options::r#mod::Lengths(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) })));
    println!("{}", format!("{}", (*unnamed_interface_fields_of_other_packages_options::close_all(unnamed_interface_fields_of_other_packages_options::r#mod::Closers(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([("door".to_string(), Arc::new(GoCell::new(Some(thing(Arc::new(GoCell::new(Some(4 as i64))))))))])))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*{ let __f_holder = unnamed_interface_fields_of_other_packages_options::visitor(Arc::new(GoCell::new(Some("visit: ".to_string())))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(thing(Arc::new(GoCell::new(Some(5 as i64)))))))) }.lock().unwrap().as_ref().unwrap())));
    let mut q = unnamed_interface_fields_of_other_packages_options::new_queue();
    { let __send_chan = &q; let __send_value = thing(Arc::new(GoCell::new(Some(6 as i64)))); __send_chan.send(__send_value); }
    println!("{}", format!("{}", unnamed_interface_fields_of_other_packages_options::drain(Arc::new(GoCell::new(Some(q))))));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = {
        let __recv = __options_Boxed__float64 { source: Arc::new(GoCell::new(Some(constant { value: Arc::new(GoCell::new(Some(1.5))), ..Default::default() }))), ..Default::default() };
        let __result = __recv.load();
        __result
    };
    println!("{} {}", { let __text = go_float_string((__go_mv_1_0) as f64, false); __text }, format!("{}", __go_mv_1_1));
}

impl GoValueClone for writeOptions {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for constant {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __options_Boxed__float64 {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
