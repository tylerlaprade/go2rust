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

#[derive(Debug, Clone)]
pub struct Tree__int {
    pub root: Arc<GoCell<Option<node__int>>>,
    pub size: Arc<GoCell<Option<i64>>>,
}

impl Tree__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.root.clone();
        let __go_clone_1_0 = { let __guard = self.size.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            root: __go_clone_0_0,
            size: __go_clone_1_0,
        }
    }
}


impl Default for Tree__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            root: __go_default_0_0,
            size: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Tree__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.root.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.size.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.size.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{root:{} size:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Tree__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.root.lock().unwrap().is_some(); let __right_some = other.root.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.root, &other.root)) }
                && { let __left = { self.size.lock().unwrap().as_ref().cloned() }; let __right = { other.size.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Tree__string {
    pub root: Arc<GoCell<Option<node__string>>>,
    pub size: Arc<GoCell<Option<i64>>>,
}

impl Tree__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.root.clone();
        let __go_clone_1_0 = { let __guard = self.size.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            root: __go_clone_0_0,
            size: __go_clone_1_0,
        }
    }
}


impl Default for Tree__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            root: __go_default_0_0,
            size: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Tree__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.root.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.size.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.size.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{root:{} size:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Tree__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.root.lock().unwrap().is_some(); let __right_some = other.root.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.root, &other.root)) }
                && { let __left = { self.size.lock().unwrap().as_ref().cloned() }; let __right = { other.size.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct node__int {
    pub val: Arc<GoCell<Option<i64>>>,
    pub left: Arc<GoCell<Option<node__int>>>,
    pub right: Arc<GoCell<Option<node__int>>>,
}

impl node__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.val.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.left.clone();
        let __go_clone_1_1 = self.right.clone();
        Self {
            val: __go_clone_0_0,
            left: __go_clone_1_0,
            right: __go_clone_1_1,
        }
    }
}


impl Default for node__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_1_1 = Arc::new(GoCell::new(None));
        Self {
            val: __go_default_0_0,
            left: __go_default_1_0,
            right: __go_default_1_1,
        }
    }
}

impl std::fmt::Display for node__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.val.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.val.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.left.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        let __go_fmt_2 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.right.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        if __go_plus {
            return write!(f, "{{val:{} left:{} right:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2);
        }
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
impl PartialEq for node__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.val.lock().unwrap().as_ref().cloned() }; let __right = { other.val.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.left.lock().unwrap().is_some(); let __right_some = other.left.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.left, &other.left)) }
                && { let __left_some = self.right.lock().unwrap().is_some(); let __right_some = other.right.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.right, &other.right)) }
        )
    }
}


#[derive(Debug, Clone)]
pub struct node__string {
    pub val: Arc<GoCell<Option<String>>>,
    pub left: Arc<GoCell<Option<node__string>>>,
    pub right: Arc<GoCell<Option<node__string>>>,
}

impl node__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.val.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.left.clone();
        let __go_clone_1_1 = self.right.clone();
        Self {
            val: __go_clone_0_0,
            left: __go_clone_1_0,
            right: __go_clone_1_1,
        }
    }
}


impl Default for node__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_1_1 = Arc::new(GoCell::new(None));
        Self {
            val: __go_default_0_0,
            left: __go_default_1_0,
            right: __go_default_1_1,
        }
    }
}

impl std::fmt::Display for node__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.val.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.val.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.left.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        let __go_fmt_2 = go_format_plus(__go_plus, || format!("{}", { let __guard = self.right.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } }));
        if __go_plus {
            return write!(f, "{{val:{} left:{} right:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2);
        }
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
impl PartialEq for node__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.val.lock().unwrap().as_ref().cloned() }; let __right = { other.val.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.left.lock().unwrap().is_some(); let __right_some = other.left.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.left, &other.left)) }
                && { let __left_some = self.right.lock().unwrap().is_some(); let __right_some = other.right.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.right, &other.right)) }
        )
    }
}


pub trait Shape: std::fmt::Display + Any {
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool;
    fn area(&self) -> f64;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Shape + Send + Sync> {
    fn clone(&self) -> Self {
        Shape::__go_clone_box_shape(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Rect {
    pub w: Arc<GoCell<Option<f64>>>,
    pub h: Arc<GoCell<Option<f64>>>,
}

impl Rect {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.w.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.h.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            w: __go_clone_0_0,
            h: __go_clone_0_1,
        }
    }
}


impl Default for Rect {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            w: __go_default_0_0,
            h: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_float_string(((*self.w.lock().unwrap().as_ref().unwrap())) as f64, false);
        let __go_fmt_1 = go_float_string(((*self.h.lock().unwrap().as_ref().unwrap())) as f64, false);
        if __go_plus {
            return write!(f, "{{W:{} H:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Rect {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.w.lock().unwrap().as_ref().cloned() }; let __right = { other.w.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.h.lock().unwrap().as_ref().cloned() }; let __right = { other.h.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Circle {
    pub r: Arc<GoCell<Option<f64>>>,
}

impl Circle {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            r: __go_clone_0_0,
        }
    }
}


impl Default for Circle {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            r: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Circle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_float_string(((*self.r.lock().unwrap().as_ref().unwrap())) as f64, false);
        if __go_plus {
            return write!(f, "{{R:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Circle {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r.lock().unwrap().as_ref().cloned() }; let __right = { other.r.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Stringish: std::fmt::Display + Any {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool;
}

impl Clone for Box<dyn Stringish + Send + Sync> {
    fn clone(&self) -> Self {
        Stringish::__go_clone_box_stringish(self.as_ref())
    }
}

impl Stringish for i8 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for i16 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for i32 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for i64 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for isize {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for u8 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for u16 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for u32 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for u64 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for usize {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for f32 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for f64 {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Stringish for String {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Debug)]
pub struct Color(pub Arc<GoCell<Option<String>>>);

impl Clone for Color {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Color(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Color {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Color {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Color {}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Color {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Color {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Color {
    type Output = Color;
    fn add(self, other: Self) -> Color {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Color(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Color {
    type Output = Color;
    fn add(self, other: String) -> Color {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Color(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Color {
    type Output = Color;
    fn add(self, other: &str) -> Color {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Color(Arc::new(GoCell::new(Some(__joined))))
    }
}


pub trait Number: std::fmt::Display + Any {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool;
}

impl Clone for Box<dyn Number + Send + Sync> {
    fn clone(&self) -> Self {
        Number::__go_clone_box_number(self.as_ref())
    }
}

impl Number for i8 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i16 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for i64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for isize {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u8 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u16 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for u64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for usize {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for f32 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for f64 {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl Number for String {
    fn __go_clone_box_number(&self) -> Box<dyn Number + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Number + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_number(&self, other: &(dyn Number + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct Pair__int__string {
    pub first: Arc<GoCell<Option<i64>>>,
    pub second: Arc<GoCell<Option<String>>>,
}

impl Pair__int__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for Pair__int__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__int__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.first.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.first.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.second.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.second.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{First:{} Second:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Pair__int__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.first.lock().unwrap().as_ref().cloned() }; let __right = { other.first.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.second.lock().unwrap().as_ref().cloned() }; let __right = { other.second.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Pair__Color__bool {
    pub first: Arc<GoCell<Option<Color>>>,
    pub second: Arc<GoCell<Option<bool>>>,
}

impl Pair__Color__bool {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for Pair__Color__bool {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Color(Arc::new(GoCell::new(Some(String::new())))))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(false)));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Pair__Color__bool {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.first.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.first.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.second.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.second.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{First:{} Second:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Pair__Color__bool {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.first.lock().unwrap().as_ref().cloned() }; let __right = { other.first.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.second.lock().unwrap().as_ref().cloned() }; let __right = { other.second.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


impl Tree__int {
    pub fn insert(&mut self, v: Arc<GoCell<Option<i64>>>) -> bool {
        let mut p = Arc::new(GoCell::new(Some(self.root.clone())));
        while { let __nil_result = (*(*p.lock().unwrap().as_mut().unwrap()).lock().unwrap()).is_some(); __nil_result } {
        let mut c = __cmp__compare__int(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __selector_holder = (*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).val.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))));
    if { let __tmp_x = c; let __tmp_y = 0; __tmp_x < __tmp_y } {
            { let new_val = Arc::new(GoCell::new(Some((*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).left.clone()))).clone(); p = new_val; };
        } else if { let __tmp_x = c; let __tmp_y = 0; __tmp_x > __tmp_y } {
            { let new_val = Arc::new(GoCell::new(Some((*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).right.clone()))).clone(); p = new_val; };
        } else {
            return false;
        }
    }
        { let new_val = Arc::new(GoCell::new(Some(node__int { val: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone(); let __dst = p.clone(); let __dst_guard = __dst.lock().unwrap(); *__dst_guard.as_ref().unwrap().lock().unwrap() = (*new_val.lock().unwrap()).clone(); };
        { let __target = self.size.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        true
    }

    pub fn walk(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>) {
        let mut walk: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> () + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let f_closure_clone = f.clone(); let walk_closure_clone = walk.clone(); { let __func_lit_target = walk_closure_clone.clone(); let new_val = { let walk_closure_clone_closure_clone = walk_closure_clone.clone(); Arc::new(move |n: Arc<GoCell<Option<node__int>>>| {
        if { let __nil_result = (*n.lock().unwrap()).is_none(); __nil_result } {
        return;
    }
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> () + Send + Sync> = walk_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = (*n.lock().unwrap().as_ref().unwrap()).left.clone(); __field }
            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __selector_holder = (*n.lock().unwrap().as_ref().unwrap()).val.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))
            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> () + Send + Sync> = walk_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = (*n.lock().unwrap().as_ref().unwrap()).right.clone(); __field }
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> () + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> () + Send + Sync> = walk.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = self.root.clone(); __field }
            )
        };
    }

    pub fn height(&self) -> i64 {
        let mut h: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> i64 + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let h_closure_clone = h.clone(); { let __func_lit_target = h_closure_clone.clone(); let new_val = { let h_closure_clone_closure_clone = h_closure_clone.clone(); Arc::new(move |n: Arc<GoCell<Option<node__int>>>| -> i64 {
        if { let __nil_result = (*n.lock().unwrap()).is_none(); __nil_result } {
        return 0;
    }
        return {
            let __tmp_x = 1;
            let __tmp_y =
                std::cmp::max(({
    let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> i64 + Send + Sync> = h_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        { let __field = (*n.lock().unwrap().as_ref().unwrap()).left.clone(); __field }
    )
} as i64), ({
    let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> i64 + Send + Sync> = h_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        { let __field = (*n.lock().unwrap().as_ref().unwrap()).right.clone(); __field }
    )
} as i64));
            __tmp_x + __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> i64 + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
        return {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__int>>>) -> i64 + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = self.root.clone(); __field }
            )
        };
    }
}

impl Tree__string {
    pub fn insert(&mut self, v: Arc<GoCell<Option<String>>>) -> bool {
        let mut p = Arc::new(GoCell::new(Some(self.root.clone())));
        while { let __nil_result = (*(*p.lock().unwrap().as_mut().unwrap()).lock().unwrap()).is_some(); __nil_result } {
        let mut c = __cmp__compare__string(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __selector_holder = (*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).val.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))));
    if { let __tmp_x = c; let __tmp_y = 0; __tmp_x < __tmp_y } {
            { let new_val = Arc::new(GoCell::new(Some((*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).left.clone()))).clone(); p = new_val; };
        } else if { let __tmp_x = c; let __tmp_y = 0; __tmp_x > __tmp_y } {
            { let new_val = Arc::new(GoCell::new(Some((*((*p.lock().unwrap().as_mut().unwrap())).lock().unwrap().as_ref().unwrap()).right.clone()))).clone(); p = new_val; };
        } else {
            return false;
        }
    }
        { let new_val = Arc::new(GoCell::new(Some(node__string { val: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone(); let __dst = p.clone(); let __dst_guard = __dst.lock().unwrap(); *__dst_guard.as_ref().unwrap().lock().unwrap() = (*new_val.lock().unwrap()).clone(); };
        { let __target = self.size.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        true
    }

    pub fn walk(&self, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync>>>>) {
        let mut walk: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> () + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let f_closure_clone = f.clone(); let walk_closure_clone = walk.clone(); { let __func_lit_target = walk_closure_clone.clone(); let new_val = { let walk_closure_clone_closure_clone = walk_closure_clone.clone(); Arc::new(move |n: Arc<GoCell<Option<node__string>>>| {
        if { let __nil_result = (*n.lock().unwrap()).is_none(); __nil_result } {
        return;
    }
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> () + Send + Sync> = walk_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = (*n.lock().unwrap().as_ref().unwrap()).left.clone(); __field }
            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __selector_holder = (*n.lock().unwrap().as_ref().unwrap()).val.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))
            )
        };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> () + Send + Sync> = walk_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = (*n.lock().unwrap().as_ref().unwrap()).right.clone(); __field }
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> () + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> () + Send + Sync> = walk.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = self.root.clone(); __field }
            )
        };
    }

    pub fn height(&self) -> i64 {
        let mut h: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> i64 + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let h_closure_clone = h.clone(); { let __func_lit_target = h_closure_clone.clone(); let new_val = { let h_closure_clone_closure_clone = h_closure_clone.clone(); Arc::new(move |n: Arc<GoCell<Option<node__string>>>| -> i64 {
        if { let __nil_result = (*n.lock().unwrap()).is_none(); __nil_result } {
        return 0;
    }
        return {
            let __tmp_x = 1;
            let __tmp_y =
                std::cmp::max(({
    let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> i64 + Send + Sync> = h_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        { let __field = (*n.lock().unwrap().as_ref().unwrap()).left.clone(); __field }
    )
} as i64), ({
    let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> i64 + Send + Sync> = h_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        { let __field = (*n.lock().unwrap().as_ref().unwrap()).right.clone(); __field }
    )
} as i64));
            __tmp_x + __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> i64 + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
        return {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node__string>>>) -> i64 + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __field = self.root.clone(); __field }
            )
        };
    }
}

impl Rect {
    pub fn area(&self) -> f64 {
        return { let __tmp_x = (*self.w.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*self.h.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y };
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("rect".to_string())))
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        Rect::area(self)
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Rect::name(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Rect>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct RectPtr(pub Arc<GoCell<Option<Rect>>>);

impl std::fmt::Display for RectPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Shape for RectPtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Rect = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect };
        let __recv = unsafe { &*__recv_ptr };
        Rect::area(__recv)
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Rect = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect };
        let __recv = unsafe { &*__recv_ptr };
        Rect::name(__recv)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<RectPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Circle {
    pub fn area(&self) -> f64 {
        return {
            let __tmp_x = { let __tmp_x = 3.0; let __tmp_y = (*self.r.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y };
            let __tmp_y = (*self.r.lock().unwrap().as_ref().unwrap());
            __tmp_x * __tmp_y
        };
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("circle".to_string())))
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        Circle::area(self)
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Circle::name(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Circle>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct CirclePtr(pub Arc<GoCell<Option<Circle>>>);

impl std::fmt::Display for CirclePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Shape for CirclePtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle };
        let __recv = unsafe { &*__recv_ptr };
        Circle::area(__recv)
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle };
        let __recv = unsafe { &*__recv_ptr };
        Circle::name(__recv)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<CirclePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Color {
}

impl Stringish for Color {
    fn __go_clone_box_stringish(&self) -> Box<dyn Stringish + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Stringish + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_stringish(&self, other: &(dyn Stringish + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Color>() {
            self == __other
        } else {
            false
        }
    }
}

pub fn largest___rect(shapes: Arc<GoCell<Option<Vec<Rect>>>>) -> (Arc<GoCell<Option<Rect>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut shapes = Arc::new(GoCell::new((*shapes.lock().unwrap()).clone()));
    let mut best: Arc<GoCell<Option<Rect>>> = Arc::new(GoCell::new(Some(Default::default())));
    if { let __tmp_x = (({ let __len = (*shapes.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (
            { let __owned = best.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) },
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("no shapes".to_string())))))
        );
    }
    { let new_val = { let __seq = { let __seq_holder = shapes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.__go_value_clone(); *best.lock().unwrap() = Some(new_val); };
    for s in &{
        let __seq_holder = shapes.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3(__low, __high, __max)
    } {
        let s = &s.__go_value_clone();
        if { let __tmp_x = s.area(); let __tmp_y = { let __recv = best.clone(); let __recv_ptr: *const Rect = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect }; let __result = unsafe { &*__recv_ptr }.area(); __result }; __tmp_x > __tmp_y } {
        { let new_val = (*s).__go_value_clone(); *best.lock().unwrap() = Some(new_val); };
    }
    }
    return ({ let __owned = best.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) }, Arc::new(GoCell::new(None)));
}

pub fn largest___shape(shapes: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut shapes = Arc::new(GoCell::new((*shapes.lock().unwrap()).clone()));
    let mut best: Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>> = Arc::new(GoCell::new(None));
    if { let __tmp_x = (({ let __len = (*shapes.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (
            { let __iface_value = best.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) },
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("no shapes".to_string())))))
        );
    }
    { let __iface_handle = { let __seq = { let __seq_holder = shapes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *best.lock().unwrap() = __iface_value; };
    for s in &{
        let __seq_holder = shapes.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3(__low, __high, __max)
    } {
        if { let __tmp_x = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let __tmp_y = { let __recv = (*best.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; __tmp_x > __tmp_y } {
        { let __iface_handle = s.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *best.lock().unwrap() = __iface_value; };
    }
    }
    return ({ let __iface_value = best.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) }, Arc::new(GoCell::new(None)));
}

pub fn largest___circle(shapes: Arc<GoCell<Option<Vec<Circle>>>>) -> (Arc<GoCell<Option<Circle>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut shapes = Arc::new(GoCell::new((*shapes.lock().unwrap()).clone()));
    let mut best: Arc<GoCell<Option<Circle>>> = Arc::new(GoCell::new(Some(Default::default())));
    if { let __tmp_x = (({ let __len = (*shapes.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (
            { let __owned = best.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) },
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("no shapes".to_string())))))
        );
    }
    { let new_val = { let __seq = { let __seq_holder = shapes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.__go_value_clone(); *best.lock().unwrap() = Some(new_val); };
    for s in &{
        let __seq_holder = shapes.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = __seq.len();
        let __max = __source_cap;
        __seq.reslice3(__low, __high, __max)
    } {
        let s = &s.__go_value_clone();
        if { let __tmp_x = s.area(); let __tmp_y = { let __recv = best.clone(); let __recv_ptr: *const Circle = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle }; let __result = unsafe { &*__recv_ptr }.area(); __result }; __tmp_x > __tmp_y } {
        { let new_val = (*s).__go_value_clone(); *best.lock().unwrap() = Some(new_val); };
    }
    }
    return ({ let __owned = best.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) }, Arc::new(GoCell::new(None)));
}

pub fn join_all___color(xs: Arc<GoCell<Option<Vec<Color>>>>, sep: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut parts = Arc::new(GoCell::new(Some(vec!["".to_string(); (({ let __len = (*xs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize])));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, x) in __range_values.iter().cloned().enumerate() {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_value = (*x.0.lock().unwrap().as_ref().unwrap()).clone(); __arg_value })))).lock().unwrap().as_ref().unwrap()).clone(); (*parts.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } }
    return strings::join(parts.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = sep.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
}

pub fn join_all__string(xs: Arc<GoCell<Option<Vec<String>>>>, sep: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut parts = Arc::new(GoCell::new(Some(vec!["".to_string(); (({ let __len = (*xs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize])));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, x) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*strings::to_upper(Arc::new(GoCell::new(Some(x.to_string())))).lock().unwrap().as_ref().unwrap()).clone(); (*parts.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } }
    return strings::join(parts.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = sep.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
}

pub fn sum_map__string__int(m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> i64 {
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    for (_, v) in { let __range_holder = m.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let v = Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone())));
        { let __rhs = (*v.lock().unwrap().as_ref().unwrap()); let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    return { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn sum_map__int__float64(m: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<f64>>>>>>>) -> f64 {
    let mut s: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(0.0)));
    for (_, v) in { let __range_holder = m.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let v = Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone())));
        { let __rhs = (*v.lock().unwrap().as_ref().unwrap()); let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    return { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn zip__int__string(r#as: Arc<GoCell<Option<Vec<i64>>>>, bs: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<Vec<Pair__int__string>>>> {
    let mut r#as = Arc::new(GoCell::new((*r#as.lock().unwrap()).clone()));
    let mut bs = Arc::new(GoCell::new((*bs.lock().unwrap()).clone()));
    let mut n = Arc::new(GoCell::new(Some(std::cmp::min((({ let __len = (*r#as.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64), (({ let __len = (*bs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)))));
    let mut out: Arc<GoCell<Option<Vec<Pair__int__string>>>> = Arc::new(GoCell::new(Some((0..({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize).map(|_| Default::default()).collect::<Vec<Pair__int__string>>())));
    for i in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __idx = (i) as usize; let __rhs = Pair__int__string { first: Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = r#as.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }))), second: Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = bs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }))), ..Default::default() }; (*out.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    return out.clone();
}

pub fn zip___color__bool(r#as: Arc<GoCell<Option<Vec<Color>>>>, bs: Arc<GoCell<Option<Vec<bool>>>>) -> Arc<GoCell<Option<Vec<Pair__Color__bool>>>> {
    let mut r#as = Arc::new(GoCell::new((*r#as.lock().unwrap()).clone()));
    let mut bs = Arc::new(GoCell::new((*bs.lock().unwrap()).clone()));
    let mut n = Arc::new(GoCell::new(Some(std::cmp::min((({ let __len = (*r#as.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64), (({ let __len = (*bs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)))));
    let mut out: Arc<GoCell<Option<Vec<Pair__Color__bool>>>> = Arc::new(GoCell::new(Some((0..({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize).map(|_| Default::default()).collect::<Vec<Pair__Color__bool>>())));
    for i in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __idx = (i) as usize; let __rhs = Pair__Color__bool { first: Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = r#as.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }))), second: Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = bs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }))), ..Default::default() }; (*out.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    return out.clone();
}

fn main() {
    go_install_panic_exit();
    ::cmp::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut t: Arc<GoCell<Option<Tree__int>>> = Arc::new(GoCell::new(Some(Default::default())));
    for v in vec![5i64, 3i64, 8i64, 1i64, 4i64, 7i64, 9i64, 3i64].iter().copied() {
        { let __recv = t.clone(); let __recv_ptr: *mut Tree__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Tree__int }; let __result = unsafe { &mut *__recv_ptr }.insert(Arc::new(GoCell::new(Some(v.clone())))); __result };
    }
    let mut vals: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    let mut vals_closure_clone = vals.clone(); { let __recv = t.clone(); let __recv_ptr: *const Tree__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Tree__int }; let __result = unsafe { &*__recv_ptr }.walk(
        Arc::new(GoCell::new(Some(Arc::new(move |v: Arc<GoCell<Option<i64>>>| {
        let mut vals_closure_clone = vals_closure_clone.clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = vals_closure_clone.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *vals_closure_clone.lock().unwrap() = __slice_header; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))),
    ); __result };
    { let __go_print_arg_1 = strings::join(vals.clone(), Arc::new(GoCell::new(Some(",".to_string())))); let __go_print_arg_2 = { let __recv = t.clone(); let __recv_ptr: *const Tree__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Tree__int }; let __result = unsafe { &*__recv_ptr }.height(); __result }; let __go_print_value = println!("{} {} {}", format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*t.lock().unwrap().as_ref().unwrap()).size.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_2)); __go_print_value };
    let mut ts: Arc<GoCell<Option<Tree__string>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __range_holder = strings::fields(Arc::new(GoCell::new(Some("pear apple fig apple".to_string())))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter() {
        { let __recv = ts.clone(); let __recv_ptr: *mut Tree__string = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Tree__string }; let __result = unsafe { &mut *__recv_ptr }.insert(Arc::new(GoCell::new(Some((*w).clone())))); __result };
    } }
    { let __recv = ts.clone(); let __recv_ptr: *const Tree__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Tree__string }; let __result = unsafe { &*__recv_ptr }.walk(
        Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| {
        print!("{}{}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync>))),
    ); __result };
    println!("{}", format!("{}", (*{ let __field = (*ts.lock().unwrap().as_ref().unwrap()).size.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut rects = Arc::new(GoCell::new(Some(vec![Rect { w: Arc::new(GoCell::new(Some(1.0))), h: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }, Rect { w: Arc::new(GoCell::new(Some(3.0))), h: Arc::new(GoCell::new(Some(4.0))), ..Default::default() }, Rect { w: Arc::new(GoCell::new(Some(2.0))), h: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }])));
    let (mut r, mut err) = largest___rect(rects.clone());
    println!("{} {}", go_format_plus(false, || format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut shapes = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Box::new(Rect { w: Arc::new(GoCell::new(Some(1.0))), h: Arc::new(GoCell::new(Some(1.0))), ..Default::default() }) as Box<dyn Shape + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(Circle { r: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }) as Box<dyn Shape + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(Rect { w: Arc::new(GoCell::new(Some(3.0))), h: Arc::new(GoCell::new(Some(3.0))), ..Default::default() }) as Box<dyn Shape + Send + Sync>)))])));
    let (mut s, _) = largest___shape(shapes.clone());
    println!("{} {}", format!("{}", (*{ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(({ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }) as f64, false); __text });
    { let (__tmp_0, __tmp_1) = largest___circle(Arc::new(GoCell::new(Some(Vec::<Circle>::new())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    println!("{} {}", format!("{}", (*join_all___color(
        Arc::new(GoCell::new(Some(vec![Color(Arc::new(GoCell::new(Some("red".to_string())))), Color(Arc::new(GoCell::new(Some("blue".to_string()))))]))),
        Arc::new(GoCell::new(Some("+".to_string())))
    ).lock().unwrap().as_ref().unwrap())), format!("{}", (*join_all__string(
        Arc::new(GoCell::new(Some(vec!["a".to_string()]))),
        Arc::new(GoCell::new(Some("-".to_string())))
    ).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", sum_map__string__int(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64)))), ("b".to_string(), Arc::new(GoCell::new(Some(2i64))))])))))), { let __text = go_float_string((sum_map__int__float64(Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<f64>>>>::from([(1i64, Arc::new(GoCell::new(Some(1.5)))), (2i64, Arc::new(GoCell::new(Some(2.25))))])))))) as f64, false); __text });
    println!("{}", go_format_plus(false, || format!("{}", format_slice(&zip__int__string(
        Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64]))),
        Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()])))
    )))));
    print!("{:#}\n", go_format_plus(true, || format_slice(&zip___color__bool(
        Arc::new(GoCell::new(Some(vec![Color(Arc::new(GoCell::new(Some("x".to_string()))))]))),
        Arc::new(GoCell::new(Some(vec![true])))
    ))));
}

pub fn __cmp__compare__int(x: Arc<GoCell<Option<i64>>>, y: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut xNaN = __cmp_is_na_n__int(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    let mut yNaN = __cmp_is_na_n__int(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    if xNaN {
        if yNaN {
        return 0;
    }
        return -(1);
    }
    if yNaN {
        return 1;
    }
    if { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        return -(1);
    }
    if { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y } {
        return 1;
    }
    0
}

pub fn __cmp__compare__string(x: Arc<GoCell<Option<String>>>, y: Arc<GoCell<Option<String>>>) -> i64 {
    let mut xNaN = __cmp_is_na_n__string(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    let mut yNaN = __cmp_is_na_n__string(Arc::new(GoCell::new(Some({ let __arg_holder = y.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    if xNaN {
        if yNaN {
        return 0;
    }
        return -(1);
    }
    if yNaN {
        return 1;
    }
    if { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x < __tmp_y } {
        return -(1);
    }
    if { let __tmp_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x > __tmp_y } {
        return 1;
    }
    0
}

pub fn __cmp_is_na_n__int(x: Arc<GoCell<Option<i64>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x != __bin_x };
}

pub fn __cmp_is_na_n__string(x: Arc<GoCell<Option<String>>>) -> bool {
    return { let __bin_x = ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_x != __bin_x };
}

impl GoValueClone for Tree__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Tree__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for node__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for node__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Rect {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Circle {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__int__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Pair__Color__bool {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
