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


// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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
fn format_nested_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
fn format_nested_slice_values<T, Inner>(slice: &[Inner]) -> String
where
    Inner: AsRef<[T]>,
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|inner| format_slice_values(inner.as_ref())).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, false)
}

fn format_any_at(value: &(dyn Any + Send + Sync), nested: bool) -> String {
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Circle>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Rect>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Square>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Circle>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Point>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Rect>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Square>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// Runs an append, __store, for elements whose Go copy is not their Clone,
/// such as a struct of cells. When the append moves the slice to a new
/// backing array, the elements it carried over are replaced with __copy of
/// them, so the old array and the new one share nothing.
trait GoSliceAppendCopying<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T);
}

impl<T: Clone> GoSliceAppendCopying<T> for GoSlice<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T) {
        let __before = self.clone();
        let __len = self.len();
        __store(self);
        if !self.shares_backing_with(&__before) {
            for __i in 0..__len.min(self.len()) {
                let __value = __copy(&self.as_slice()[__i]);
                self.as_mut_slice()[__i] = __value;
            }
        }
    }
}

fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Circle>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Rect>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Square>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Circle>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Point>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Rect>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Square>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    if val.is::<Arc<GoCell<Option<Circle>>>>() { return "*main.Circle" }
    if val.is::<Arc<GoCell<Option<Rect>>>>() { return "*main.Rect" }
    if val.is::<Arc<GoCell<Option<Square>>>>() { return "*main.Square" }
    if val.is::<Circle>() { return "main.Circle" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<Point>() { return "main.Point" }
    if val.is::<Rect>() { return "main.Rect" }
    if val.is::<Square>() { return "main.Square" }
    std::any::type_name_of_val(val)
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
pub struct Point {
    pub x: Arc<GoCell<Option<f64>>>,
    pub y: Arc<GoCell<Option<f64>>>,
}

impl Point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for Point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.y.lock().unwrap().as_ref().cloned() }; let __right = { other.y.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Point {}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.x.lock().unwrap().as_ref().cloned() };
            let __right = { other.x.lock().unwrap().as_ref().cloned() };
            let __ord = match (__left, __right) {
                (Some(__left), Some(__right)) => (if __left == 0.0 { 0.0 } else { __left }).total_cmp(&(if __right == 0.0 { 0.0 } else { __right })),
                (__left, __right) => __left.is_some().cmp(&__right.is_some()),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.y.lock().unwrap().as_ref().cloned() };
            let __right = { other.y.lock().unwrap().as_ref().cloned() };
            let __ord = match (__left, __right) {
                (Some(__left), Some(__right)) => (if __left == 0.0 { 0.0 } else { __left }).total_cmp(&(if __right == 0.0 { 0.0 } else { __right })),
                (__left, __right) => __left.is_some().cmp(&__right.is_some()),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


pub trait Shape: std::fmt::Display + Any {
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool;
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

impl Clone for Box<dyn Shape + Send + Sync> {
    fn clone(&self) -> Self {
        Shape::__go_clone_box_shape(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Named {
    pub name: Arc<GoCell<Option<String>>>,
}

impl Named {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for Named {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Named {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Named {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Circle {
    pub named: Arc<GoCell<Option<Named>>>,
    pub center: Arc<GoCell<Option<Point>>>,
    pub r: Arc<GoCell<Option<f64>>>,
}

impl Circle {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.named.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.center.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = { let __guard = self.r.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            named: __go_clone_0_0,
            center: __go_clone_1_0,
            r: __go_clone_2_0,
        }
    }
}


impl Default for Circle {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Named::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Point::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            named: __go_default_0_0,
            center: __go_default_1_0,
            r: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Circle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.named.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.center.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = go_float_string(((*self.r.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
impl PartialEq for Circle {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.named.lock().unwrap().as_ref().cloned() }; let __right = { other.named.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.center.lock().unwrap().as_ref().cloned() }; let __right = { other.center.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.r.lock().unwrap().as_ref().cloned() }; let __right = { other.r.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Rect {
    pub named: Arc<GoCell<Option<Named>>>,
    pub min: Arc<GoCell<Option<Point>>>,
    pub max: Arc<GoCell<Option<Point>>>,
}

impl Rect {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.named.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.min.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_1 = { let __guard = self.max.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            named: __go_clone_0_0,
            min: __go_clone_1_0,
            max: __go_clone_1_1,
        }
    }
}


impl Default for Rect {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Named::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Point::default())));
        let __go_default_1_1 = Arc::new(GoCell::new(Some(Point::default())));
        Self {
            named: __go_default_0_0,
            min: __go_default_1_0,
            max: __go_default_1_1,
        }
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.named.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.min.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.max.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
impl PartialEq for Rect {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.named.lock().unwrap().as_ref().cloned() }; let __right = { other.named.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.min.lock().unwrap().as_ref().cloned() }; let __right = { other.min.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.max.lock().unwrap().as_ref().cloned() }; let __right = { other.max.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Square {
    pub rect: Arc<GoCell<Option<Rect>>>,
}

impl Square {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.rect.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            rect: __go_clone_0_0,
        }
    }
}


impl Default for Square {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Rect::default())));
        Self {
            rect: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.rect.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.rect.lock().unwrap().as_ref().cloned() }; let __right = { other.rect.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Labeler: std::fmt::Display + Any {
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool;
    fn label(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Labeler + Send + Sync> {
    fn clone(&self) -> Self {
        Labeler::__go_clone_box_labeler(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Grid(pub Arc<GoCell<Option<[[i64; 3]; 3]>>>);

impl Default for Grid {
    fn default() -> Self {
        Grid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 3, _>(|_| 0))))))
    }
}

impl Grid {
    pub fn __go_value_clone(&self) -> Self {
        Grid(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Grid {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_nested_slice(&self.0))
    }
}


impl Point {
    pub fn add(&self, q: Arc<GoCell<Option<Point>>>) -> Arc<GoCell<Option<Point>>> {
        Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.x.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))), y: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.y.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))), ..Default::default() })))
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("({},{})", format!("{:.1}", (*self.x.lock().unwrap().as_ref().unwrap())), format!("{:.1}", (*self.y.lock().unwrap().as_ref().unwrap()))))))
    }
}

impl Named {
    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "shape ".to_string(), (*self.name.clone().lock().unwrap().as_ref().unwrap())))));
    }
}

impl Labeler for Named {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        Named::label(self)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Named>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct NamedPtr(pub Arc<GoCell<Option<Named>>>);

impl std::fmt::Display for NamedPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Labeler for NamedPtr {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Named = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Named };
        let __recv = unsafe { &*__recv_ptr };
        Named::label(__recv)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<NamedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Circle {
    pub fn area(&self) -> f64 {
        return {
            let __tmp_x = { let __tmp_x = math::PI as f64; let __tmp_y = (*self.r.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y };
            let __tmp_y = (*self.r.lock().unwrap().as_ref().unwrap());
            __tmp_x * __tmp_y
        };
    }

    pub fn perimeter(&self) -> f64 {
        return { let __tmp_x = 6.283185307179586; let __tmp_y = (*self.r.lock().unwrap().as_ref().unwrap()); __tmp_x * __tmp_y };
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.named.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }
}

impl Labeler for Circle {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        Circle::label(self)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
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

impl Labeler for CirclePtr {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle };
        let __recv = unsafe { &*__recv_ptr };
        Circle::label(__recv)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<CirclePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        Circle::area(self)
    }
    fn perimeter(&self) -> f64 {
        Circle::perimeter(self)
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

impl Shape for CirclePtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle };
        let __recv = unsafe { &*__recv_ptr };
        Circle::area(__recv)
    }
    fn perimeter(&self) -> f64 {
        let __recv_ptr: *const Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Circle };
        let __recv = unsafe { &*__recv_ptr };
        Circle::perimeter(__recv)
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

impl Rect {
    pub fn area(&self) -> f64 {
        return {
            let __tmp_x = ({
                let __tmp_x = (*(*self.max.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
                let __tmp_y = (*(*self.min.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
                __tmp_x - __tmp_y
            });
            let __tmp_y = ({
                let __tmp_x = (*(*self.max.lock().unwrap().as_ref().unwrap()).y.lock().unwrap().as_ref().unwrap());
                let __tmp_y = (*(*self.min.lock().unwrap().as_ref().unwrap()).y.lock().unwrap().as_ref().unwrap());
                __tmp_x - __tmp_y
            });
            __tmp_x * __tmp_y
        };
    }

    pub fn perimeter(&self) -> f64 {
        return {
            let __tmp_x = 2.0;
            let __tmp_y = ({
                let __tmp_x = ({
                    let __tmp_x = (*(*self.max.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
                    let __tmp_y = (*(*self.min.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
                    __tmp_x - __tmp_y
                });
                let __tmp_y = ({
                    let __tmp_x = (*(*self.max.lock().unwrap().as_ref().unwrap()).y.lock().unwrap().as_ref().unwrap());
                    let __tmp_y = (*(*self.min.lock().unwrap().as_ref().unwrap()).y.lock().unwrap().as_ref().unwrap());
                    __tmp_x - __tmp_y
                });
                __tmp_x + __tmp_y
            });
            __tmp_x * __tmp_y
        };
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.named.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }
}

impl Labeler for Rect {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        Rect::label(self)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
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

impl Labeler for RectPtr {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Rect = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect };
        let __recv = unsafe { &*__recv_ptr };
        Rect::label(__recv)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<RectPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        Rect::area(self)
    }
    fn perimeter(&self) -> f64 {
        Rect::perimeter(self)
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

impl Shape for RectPtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Rect = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect };
        let __recv = unsafe { &*__recv_ptr };
        Rect::area(__recv)
    }
    fn perimeter(&self) -> f64 {
        let __recv_ptr: *const Rect = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect };
        let __recv = unsafe { &*__recv_ptr };
        Rect::perimeter(__recv)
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

impl Square {
    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "square ".to_string(), (*(*(*self.rect.lock().unwrap().as_ref().unwrap()).named.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()))));
    }

    pub fn area(&self) -> f64 {
        // Forward to embedded type's method
        let embedded = self.rect.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.area()
    }

    pub fn perimeter(&self) -> f64 {
        // Forward to embedded type's method
        let embedded = self.rect.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.perimeter()
    }
}

impl Labeler for Square {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        Square::label(self)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Square>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct SquarePtr(pub Arc<GoCell<Option<Square>>>);

impl std::fmt::Display for SquarePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Labeler for SquarePtr {
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Square = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Square };
        let __recv = unsafe { &*__recv_ptr };
        Square::label(__recv)
    }
    fn __go_clone_box_labeler(&self) -> Box<dyn Labeler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Labeler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_labeler(&self, other: &(dyn Labeler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<SquarePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        Square::area(self)
    }
    fn perimeter(&self) -> f64 {
        Square::perimeter(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Square>() {
            self == __other
        } else {
            false
        }
    }
}

impl Shape for SquarePtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Square = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Square };
        let __recv = unsafe { &*__recv_ptr };
        Square::area(__recv)
    }
    fn perimeter(&self) -> f64 {
        let __recv_ptr: *const Square = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Square };
        let __recv = unsafe { &*__recv_ptr };
        Square::perimeter(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<SquarePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Grid {
    pub fn transposed(&self) -> Arc<GoCell<Option<Grid>>> {
        let mut t: Arc<GoCell<Option<Grid>>> = Arc::new(GoCell::new(Some(Grid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 3, _>(|_| 0)))))))));
        for __range_index in 0..((3)) {
        let i = __range_index as i64;
        for __range_index in 0..((3)) {
        let j = __range_index as i64;
        { let __seq = { let __named_array = (*t.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __outer_idx = (j) as usize; let __idx = (i) as usize; let __rhs = ({ let __seq_holder = self.0.clone(); let __seq_index = (i) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })[(j) as usize].clone(); (*__seq.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    }
    }
        return { let __owned = t.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
}

pub fn sum__float64(xs: Arc<GoCell<Option<Vec<f64>>>>) -> f64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(0.0)));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn sum__int(xs: Arc<GoCell<Option<Vec<i64>>>>) -> i64 {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut s: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter().copied() {
        { let __rhs = x; let mut guard = s.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    return { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn map_slice___shape__float64(xs: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>>>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>) -> f64 + Send + Sync>>>>) -> Arc<GoCell<Option<Vec<f64>>>> {
    let mut xs = Arc::new(GoCell::new((*xs.lock().unwrap()).clone()));
    let mut out = Arc::new(GoCell::new(Some({ let mut v: Vec<f64> = (0..(({ let __len = (*xs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize).map(|_| 0.0f64).collect(); v.truncate((0) as usize); v })));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = out.clone(); let __append_value = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>) -> f64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                x.clone()
            )
        }; let mut __appended: Vec<f64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *out.lock().unwrap() = __slice_header; };
    } }
    return out.clone();
}

pub fn describe(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_is_nil {
        let s = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("nothing".to_string())));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Square>()).is_some() {
        let s = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<Square>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{} side {}", format!("{}", (*{ let __recv = s.clone(); let __recv_ptr: *const Square = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Square }; let __result = unsafe { &*__recv_ptr }.label(); __result }.lock().unwrap().as_ref().unwrap())), format!("{:.0}", {
    let __tmp_x = (*(*(*(*s.lock().unwrap().as_ref().unwrap()).rect.lock().unwrap().as_ref().unwrap()).max.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
    let __tmp_y = (*(*(*(*s.lock().unwrap().as_ref().unwrap()).rect.lock().unwrap().as_ref().unwrap()).min.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap());
    __tmp_x - __tmp_y
})))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Circle>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Rect>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Square>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<CirclePtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<RectPtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<SquarePtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Circle>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Rect>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Square>>>>()).is_some() {
        let s: Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Circle>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Rect>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Square>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<CirclePtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<RectPtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<SquarePtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Circle>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(CirclePtr(typed_val.clone())) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Rect>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(RectPtr(typed_val.clone())) as Box<dyn Shape + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Square>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(SquarePtr(typed_val.clone())) as Box<dyn Shape + Send + Sync>)))
        } else {
            panic!("type switch interface case condition matched no concrete implementor")
        };
        std::mem::drop(_ts_guard);
        let mut l = Arc::new(GoCell::new(Some("".to_string())));;
        {
        let (mut lb, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Circle>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Named>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rect>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Square>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<CirclePtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<NamedPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<RectPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<SquarePtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Circle>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(CirclePtr(typed_val.clone())) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Named>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(NamedPtr(typed_val.clone())) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Rect>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(RectPtr(typed_val.clone())) as Box<dyn Labeler + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Square>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(SquarePtr(typed_val.clone())) as Box<dyn Labeler + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Labeler + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Labeler + Send + Sync>>)), false)
        }
    });;
        if ok {
            { let new_val = format!("{}{}", (*{ let __recv = (*lb.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap()), " ".to_string()); *l.lock().unwrap() = Some(new_val); };;
        }
    };
        return Arc::new(GoCell::new(Some(format!("{}area {}", format!("{}", { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{:.2}", { let __arg_value = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; __arg_value })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Point>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Point>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>()).is_some() {
        let s: Arc<GoCell<Option<fmt_Stringer>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()) { Arc::new(GoCell::new(Some(typed_val.clone()))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Point>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display(typed_val.clone())))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Point>>>>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display_cell(typed_val.clone())))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_text_cell(typed_val.clone(), strings::builder::Builder::__go_pointer_text)))) } else { Arc::new(GoCell::new(None)) };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", "stringer ".to_string(), (*(*s.lock().unwrap().as_ref().unwrap()).string().lock().unwrap().as_ref().unwrap())))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let s = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("integer {}", { let __text = match s.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))));;
    } else {
        let s = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("other {}", { let __type_name = match s.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }))));;
    }
    }
    unreachable!();
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut shapes = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Box::new(Circle {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("c1".to_string()))), ..Default::default() }))),
        center: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() }))),
        r: Arc::new(GoCell::new(Some(1.0))),
        ..Default::default()
    }) as Box<dyn Shape + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(Rect {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("r1".to_string()))), ..Default::default() }))),
        min: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() }))),
        max: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(2.0))), y: Arc::new(GoCell::new(Some(3.0))), ..Default::default() }))),
        ..Default::default()
    }) as Box<dyn Shape + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(Square { rect: Arc::new(GoCell::new(Some(Rect {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("s1".to_string()))), ..Default::default() }))),
        min: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(1.0))), y: Arc::new(GoCell::new(Some(1.0))), ..Default::default() }))),
        max: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(3.0))), y: Arc::new(GoCell::new(Some(3.0))), ..Default::default() }))),
        ..Default::default()
    }))), ..Default::default() }) as Box<dyn Shape + Send + Sync>)))])));
    let mut areas = map_slice___shape__float64(
        shapes.clone(),
        Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>| -> f64 {
        return { let __tmp_x = math::round(Arc::new(GoCell::new(Some({ let __tmp_x = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let __tmp_y = 100.0; __tmp_x * __tmp_y })))); let __tmp_y = 100.0; __tmp_x / __tmp_y };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>>) -> f64 + Send + Sync>)))
    );
    let mut areas = { let __slice_header = GoSliceHeader::go_slice_header(&areas); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {} {}", format!("{}", format_slice(&areas)), format!("{}", { let __tmp_x = sum__float64(areas.clone()); let __tmp_y = 12.0; __tmp_x > __tmp_y }), format!("{}", sum__int(Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64]))))));
    let shapes_closure_clone = shapes.clone(); { let __sort_target = shapes_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let shapes_closure_clone_closure_clone = shapes_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __tmp_x = {
                let __recv = {
                    let __seq = { let __seq_holder = shapes_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                    __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone()
                };
                let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
                let __result = __recv.perimeter();
                __result
            };
            let __tmp_y = {
                let __recv = {
                    let __seq = { let __seq_holder = shapes_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                    __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone()
                };
                let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
                let __result = __recv.perimeter();
                __result
            };
            __tmp_x < __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    { let __range_holder = shapes.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        println!("{}", format!("{}", (*describe(Arc::new(GoCell::new(Some({ let __iface_holder = s.clone(); let __iface_guard = __iface_holder.lock().unwrap(); let __iface_opt = __iface_guard.as_ref(); match __iface_opt { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__iface) => { let __iface_any = (**__iface).__go_as_any(); if let Some(typed_val) = __iface_any.downcast_ref::<Circle>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<Rect>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<Square>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<CirclePtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<RectPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<SquarePtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else { Box::new((*__iface).clone()) as Box<dyn Any + Send + Sync> } } } })))).lock().unwrap().as_ref().unwrap())));
    } }
    for v in &vec![
        Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
        Box::new(Point { x: Arc::new(GoCell::new(Some(1.0))), y: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(7i64) as Box<dyn Any + Send + Sync>,
        Box::new(8i64) as Box<dyn Any + Send + Sync>,
        Box::new("str".to_string()) as Box<dyn Any + Send + Sync>,
        Box::new(2.5) as Box<dyn Any + Send + Sync>,
    ] {
        println!("{}", format!("{}", (*describe(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref()))))).lock().unwrap().as_ref().unwrap())));
    }
    let mut g = Arc::new(GoCell::new(Some(Grid(Arc::new(GoCell::new(Some([[1i64, 2i64, 3i64], [4i64, 5i64, 6i64], [7i64, 8i64, 9i64]])))))));
    let mut t = { let __recv = g.clone(); let __recv_ptr: *const Grid = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Grid }; let __result = unsafe { &*__recv_ptr }.transposed(); __result };
    let mut g2 = { let __owned = g.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    { let __seq = { let __named_array = (*g2.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __outer_idx = (0) as usize; let __idx = (0) as usize; let __rhs = 100; (*__seq.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    println!("{} {} {} {}", format!("{}", format_slice_values(&{ let __seq_holder = { let __named_array = (*g.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })), format!("{}", format_slice_values(&{ let __seq_holder = { let __named_array = (*t.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })), format!("{}", format_slice_values(&{ let __seq_holder = { let __named_array = (*g2.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })), format!("{}", { let __tmp_x = ({ let __v = (*g.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = (*{ let __recv = t.clone(); let __recv_ptr: *const Grid = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Grid }; let __result = unsafe { &*__recv_ptr }.transposed(); __result }.lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
    let mut visits = Arc::new(GoCell::new(Some(BTreeMap::<Point, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut path = Arc::new(GoCell::new(Some(vec![
        Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() },
        Point { x: Arc::new(GoCell::new(Some(1.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() },
        Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() },
        Point { x: Arc::new(GoCell::new(Some(1.0))), y: Arc::new(GoCell::new(Some(1.0))), ..Default::default() },
        Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))), ..Default::default() },
    ])));
    let mut pos = Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))) })));
    { let __range_holder = path.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        let p = &p.__go_value_clone();
        { let __map_holder = visits.clone(); let __key = (*p).__go_value_clone(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        { let new_val = { let __recv = pos.clone(); let __recv_ptr: *const Point = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Point }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some((*p).__go_value_clone())))); __result }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *pos.lock().unwrap() = __moved_val; };
    } }
    let mut keys: Arc<GoCell<Option<Vec<Point>>>> = Arc::new(GoCell::new(Some({ let mut v: Vec<Point> = (0..(({ let __len = (*visits.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize).map(|_| Default::default()).collect(); v.truncate((0) as usize); v })));
    for (__range_key, _) in { let __range_holder = visits.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let k = __range_key.__go_value_clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = keys.clone(); let __append_value = k.clone(); let mut __appended: Vec<Point> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *keys.lock().unwrap() = __slice_header; };
    }
    let keys_closure_clone = keys.clone(); { let __sort_target = keys_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let keys_closure_clone_closure_clone = keys_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        if {
            let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
            __tmp_x != __tmp_y
        } {
        return {
            let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
            __tmp_x < __tmp_y
        };
    }
        return {
            let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.y.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.y.lock().unwrap().as_ref().unwrap());
            __tmp_x < __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    let mut parts: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    { let __range_holder = keys.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for k in __range_values.iter() {
        let k = &k.__go_value_clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = parts.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}={}", format!("{}", k), format!("{}", { let __map = { let __map_holder = visits.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(k)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *parts.lock().unwrap() = __slice_header; };
    } }
    println!("{} {}", format!("{}", (*strings::join(parts.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*pos.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }));
    let mut byName = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Rect>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(Rect {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }))),
        min: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))) }))),
        max: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(1.0))), y: Arc::new(GoCell::new(Some(1.0))), ..Default::default() }))),
        ..Default::default()
    }))))]))));
    let mut r = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) })));
    { let new_val = 5.0; *(*(*r.lock().unwrap().as_ref().unwrap()).max.lock().unwrap().as_ref().unwrap()).x.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_1 = { let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) }.area(); let __go_print_arg_2 = { let __recv = r.clone(); let __recv_ptr: *const Rect = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Rect }; let __result = unsafe { &*__recv_ptr }.area(); __result }; let __go_print_value = println!("{} {} {} {}", format!("{}", (*{ let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) }.max.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).max.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), { let __text = go_float_string((__go_print_arg_1) as f64, false); __text }, { let __text = go_float_string((__go_print_arg_2) as f64, false); __text }); __go_print_value };
    let mut sq = Arc::new(GoCell::new(Some(Square { rect: Arc::new(GoCell::new(Some(Rect {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("q".to_string()))), ..Default::default() }))),
        min: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))) }))),
        max: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(2.0))), y: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }))),
        ..Default::default()
    }))), ..Default::default() })));
    let mut lb: Arc<GoCell<Option<Box<dyn Labeler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = sq.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Labeler + Send + Sync>)));
    let mut lb2: Arc<GoCell<Option<Box<dyn Labeler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new((*(*sq.lock().unwrap().as_ref().unwrap()).rect.lock().unwrap().as_ref().unwrap()).__go_value_clone()) as Box<dyn Labeler + Send + Sync>)));
    println!("{} {} {} {}", format!("{}", (*{ let __recv = (*lb.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*lb2.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*(*sq.lock().unwrap().as_ref().unwrap()).rect.lock().unwrap().as_ref().unwrap()).named.clone(); let __recv_ptr: *const Named = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Named }; let __result = unsafe { &*__recv_ptr }.label(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = ({ let __v = (*sq.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = Square { rect: Arc::new(GoCell::new(Some(Rect {
        named: Arc::new(GoCell::new(Some(Named { name: Arc::new(GoCell::new(Some("q".to_string()))), ..Default::default() }))),
        min: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(0.0))), y: Arc::new(GoCell::new(Some(0.0))) }))),
        max: Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(2.0))), y: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }))),
        ..Default::default()
    }))), ..Default::default() }; __tmp_x == __tmp_y }));
}

impl GoValueClone for Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Named {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Circle {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Rect {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Square {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
