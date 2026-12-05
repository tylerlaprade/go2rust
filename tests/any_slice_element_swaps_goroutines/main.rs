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
use std::thread;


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
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<edge>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn format_any_slice_values(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    let __header = { let guard = slice.lock().unwrap(); (*guard).clone() };
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.iter().map(|v| format_any(v.as_ref())).collect();
        formatted.join(" ")
    } else {
        String::new()
    }
}

fn format_any_slice(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format!("[{}]", format_any_slice_values(slice))
}

fn format_any_variadic(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format_any_slice_values(slice)
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<edge>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

#[allow(dead_code)]
fn go_any_handle_copy(handle: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let __copy = match handle.lock().unwrap().as_ref() {
        None => None,
        Some(value) => match go_any_try_clone(&**value) {
            Some(copy) => Some(copy),
            None => return handle.clone(),
        },
    };
    Arc::new(GoCell::new(__copy))
}

/// Stores Go's copy of source's value in target's cell. A source that no
/// one else holds gives up its value; a value whose type has no copy comes
/// back for the caller to share instead.
#[allow(dead_code)]
fn go_any_store(target: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, source: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Option<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> {
    if Arc::ptr_eq(target, &source) {
        return None;
    }
    let __value = if Arc::strong_count(&source) == 1 {
        source.lock().unwrap().take()
    } else {
        let __copy = match source.lock().unwrap().as_ref() {
            None => None,
            Some(value) => match go_any_try_clone(&**value) {
                Some(copy) => Some(copy),
                None => return Some(source.clone()),
            },
        };
        __copy
    };
    *target.lock().unwrap() = __value;
    None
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
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<edge>() { return "main.edge" }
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

#[derive(Clone, Default)]
pub struct bag(pub Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>);

impl Display for bag {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_any_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct edge {
    pub node: Arc<GoCell<Option<String>>>,
    pub dist: Arc<GoCell<Option<i64>>>,
}

impl edge {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.node.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.dist.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            node: __go_clone_0_0,
            dist: __go_clone_1_0,
        }
    }
}


impl Default for edge {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            node: __go_default_0_0,
            dist: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for edge {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.node.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.dist.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct queue(pub Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>);

impl Display for queue {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_any_slice(&self.0))
    }
}


impl bag {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone();
            let __tmp_y = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone();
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
            let __tmp_0 = { let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            let __tmp_1 = { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }
}

impl sort::r#mod::Interface for bag {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone();
            let __tmp_y = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone();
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
            let __tmp_0 = { let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            let __tmp_1 = { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<bag>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct bagPtr(pub Arc<GoCell<Option<bag>>>);

impl std::fmt::Display for bagPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl sort::r#mod::Interface for bagPtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const bag = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bag };
        let __recv = unsafe { &*__recv_ptr };
        bag::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const bag = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bag };
        let __recv = unsafe { &*__recv_ptr };
        bag::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const bag = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bag };
        let __recv = unsafe { &*__recv_ptr };
        bag::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<bagPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl queue {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*({
        let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __seq_holder = self.0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<edge>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.edge")).__go_value_clone()
    }).dist.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*({
        let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __seq_holder = self.0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<edge>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.edge")).__go_value_clone()
    }).dist.lock().unwrap().as_ref().unwrap());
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
            let __tmp_0 = { let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            let __tmp_1 = { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }

    pub fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        { let new_val = { let __base = self.0.clone(); let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push({ let __any_holder = x.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }); Arc::new(GoCell::new(Some(queue(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; *self = new_val.lock().unwrap().take().unwrap_or_default(); };
    }

    pub fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let mut old = Arc::new(GoCell::new(Some((*self).clone())));
        let mut x = Arc::new(GoCell::new(Some({ let __idx = ({ let __tmp_x = ({ let __slice_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __seq_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })));
        { let new_val = queue(Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = 0; let __high = ({ let __tmp_x = ({ let __slice_holder = { let __named_slice = old.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __max = __source_cap; __seq.reslice3(__low, __high, __max) })))); *self = new_val; };
        return go_any_handle_copy(&x);
    }
}

impl sort::r#mod::Interface for queue {
    fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*({
        let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __seq_holder = self.0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<edge>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.edge")).__go_value_clone()
    }).dist.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*({
        let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
        let __seq_holder = self.0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<edge>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.edge")).__go_value_clone()
    }).dist.lock().unwrap().as_ref().unwrap());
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
            let __tmp_0 = { let __idx = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
            let __tmp_1 = { let __idx = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_holder = __self.0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<queue>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct queuePtr(pub Arc<GoCell<Option<queue>>>);

impl std::fmt::Display for queuePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl container_heap::r#mod::Interface for queuePtr {
    fn pop(&mut self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let __recv_ptr: *mut queue = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut queue };
        let __recv = unsafe { &mut *__recv_ptr };
        queue::pop(__recv)
    }
    fn push(&mut self, x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
        let __recv_ptr: *mut queue = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut queue };
        let __recv = unsafe { &mut *__recv_ptr };
        queue::push(__recv, x)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn container_heap::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn container_heap::r#mod::Interface + Send + Sync>
    }
    fn __go_eq_interface(&self, other: &(dyn container_heap::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<queuePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for queuePtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const queue = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const queue };
        let __recv = unsafe { &*__recv_ptr };
        queue::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const queue = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const queue };
        let __recv = unsafe { &*__recv_ptr };
        queue::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const queue = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const queue };
        let __recv = unsafe { &*__recv_ptr };
        queue::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<queuePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn shortest(graph: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>>>>, from: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
    let mut dist = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([(({ let __v = (*from.lock().unwrap().as_ref().unwrap()).clone(); __v }), Arc::new(GoCell::new(Some(0i64))))]))));
    let mut q = Arc::new(GoCell::new(Some(queue(Arc::new(GoCell::new(Some(Vec::<Box<dyn Any + Send + Sync>>::new())))))));
    container_heap::push(Arc::new(GoCell::new(Some(Box::new(queuePtr(q.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(edge { node: Arc::new(GoCell::new(Some({ let __arg_holder = from.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), dist: Arc::new(GoCell::new(Some(0))), ..Default::default() }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    while { let __tmp_x = { let __recv = q.clone(); let __recv_ptr: *const queue = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const queue }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        let mut cur = Arc::new(GoCell::new(Some(({
        let val = container_heap::pop(Arc::new(GoCell::new(Some(Box::new(queuePtr(q.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>)))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<edge>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "main.edge")).__go_value_clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "main.edge")
        }
    }))));
        if {
            let __tmp_x = (*{ let __field = (*cur.lock().unwrap().as_ref().unwrap()).dist.clone(); __field }.lock().unwrap().as_ref().unwrap());
            let __tmp_y = { let __map = { let __map_holder = dist.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __selector_holder = (*cur.lock().unwrap().as_ref().unwrap()).node.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) };
            __tmp_x > __tmp_y
        } {
        continue
    }
        for (next, w) in { let __range_holder = { let __map = { let __map_holder = graph.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __selector_holder = (*cur.lock().unwrap().as_ref().unwrap()).node.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let w = Arc::new(GoCell::new(Some(w.lock().unwrap().as_ref().unwrap().clone())));
        let mut d = Arc::new(GoCell::new(Some({ let __tmp_x = (*{ let __field = (*cur.lock().unwrap().as_ref().unwrap()).dist.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*w.lock().unwrap().as_mut().unwrap()); __tmp_x + __tmp_y })));
        {
        let (mut old, mut ok) = { let __map = { let __map_holder = dist.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&next)) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(0))), false) } };;
        if !ok || { let __tmp_x = { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*old.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
            { let __map_key = next.clone(); let __map_value = Arc::new(GoCell::new(Some((*d.lock().unwrap().as_ref().unwrap()).clone()))); (*dist.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };;
            container_heap::push(Arc::new(GoCell::new(Some(Box::new(queuePtr(q.clone())) as Box<dyn container_heap::r#mod::Interface + Send + Sync>))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(edge { node: Arc::new(GoCell::new(Some(next.clone()))), dist: Arc::new(GoCell::new(Some({ let __arg_holder = d.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) as Box<dyn Any + Send + Sync>; __arg_value }))));;
        }
    }
    }
    }
    return dist.clone();
}

fn main() {
    go_install_panic_exit();
    ::container_heap::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut xs = Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("two".to_string()) as Box<dyn Any + Send + Sync>, Box::new(3.0) as Box<dyn Any + Send + Sync>])));
    {
        let __go_lhs_sequence_0 = xs.clone();
        let __go_lhs_index_0 = (0) as usize;
        let __go_lhs_sequence_1 = xs.clone();
        let __go_lhs_index_1 = (2) as usize;
        let __tmp_0 = { let __idx = (2) as usize; let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
        let __tmp_1 = { let __idx = (0) as usize; let __seq_holder = xs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    let mut arr = Arc::new(GoCell::new(Some([Box::new(true) as Box<dyn Any + Send + Sync>, Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Box::new(120i32) as Box<dyn Any + Send + Sync>])));
    {
        let __go_lhs_sequence_0 = arr.clone();
        let __go_lhs_index_0 = (0) as usize;
        let __go_lhs_sequence_1 = arr.clone();
        let __go_lhs_index_1 = (1) as usize;
        let __tmp_0 = { let __any_holder = Arc::new(GoCell::new(Some({ let __idx = (1) as usize; let __seq_holder = arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) }))).clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } };
        let __tmp_1 = { let __any_holder = Arc::new(GoCell::new(Some({ let __idx = (0) as usize; let __seq_holder = arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) }))).clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } };
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    println!("{} {}", format!("{}", format_any_slice(&xs)), format!("{}", { let __array_holder = arr.clone(); let __array_guard = __array_holder.lock().unwrap(); let __text = format!("[{}]", __array_guard.as_ref().unwrap().iter().map(|__v| format_any(__v.as_ref())).collect::<std::vec::Vec<_>>().join(" ")); __text }));
    let mut b = Arc::new(GoCell::new(Some(bag(Arc::new(GoCell::new(Some(vec![Box::new("pear".to_string()) as Box<dyn Any + Send + Sync>, Box::new(10i64) as Box<dyn Any + Send + Sync>, Box::new("apple".to_string()) as Box<dyn Any + Send + Sync>, Box::new(2.5) as Box<dyn Any + Send + Sync>, Box::new(false) as Box<dyn Any + Send + Sync>])))))));
    sort::sort(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn sort::r#mod::Interface + Send + Sync>; __arg_value }))));
    println!("{}", format!("{}", format_any_slice(&{ let __named_slice = b.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })));
    let mut graph = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("b".to_string(), Arc::new(GoCell::new(Some(4i64)))), ("c".to_string(), Arc::new(GoCell::new(Some(1i64))))]))))), ("c".to_string(), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("b".to_string(), Arc::new(GoCell::new(Some(2i64)))), ("d".to_string(), Arc::new(GoCell::new(Some(7i64))))]))))), ("b".to_string(), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("d".to_string(), Arc::new(GoCell::new(Some(1i64))))])))))]))));
    let mut result = GoChannel::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::new();
    let graph_thread = graph.clone(); let result_thread = result.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &result_thread; let __send_value = { let __map_handle = shortest(graph_thread.clone(), Arc::new(GoCell::new(Some("a".to_string())))).clone(); __map_handle }; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut d = result.recv().unwrap_or_default();
    println!("{} {} {} {}", format!("{}", { let __map = { let __map_holder = d.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = d.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"b".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = d.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"c".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = d.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"d".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
}

impl GoValueClone for edge {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
