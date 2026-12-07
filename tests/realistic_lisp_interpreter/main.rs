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


// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
}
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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, false)
}

// Prints a value held inside the one being printed: a struct's interface
// field, an element of a []interface{}.
fn format_any_nested(value: &(dyn Any + Send + Sync)) -> String {
    format_any_at(value, true)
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Lambda>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<List>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Symbol>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn format_any_slice_values(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>, format_value: fn(&(dyn Any + Send + Sync)) -> String) -> String {
    let __header = { let guard = slice.lock().unwrap(); (*guard).clone() };
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.iter().map(|v| format_value(v.as_ref())).collect();
        formatted.join(" ")
    } else {
        String::new()
    }
}

fn format_any_slice(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format!("[{}]", format_any_slice_values(slice, format_any_nested))
}

fn format_any_variadic(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format_any_slice_values(slice, format_any)
}

fn format_any_map<K: Display + Ord + Clone>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>) -> String {
    // The entries are taken out first, so a value's String method that
    // reads this map does not wait on the lock printing it holds.
    let entries = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<std::vec::Vec<_>>()) };
    if let Some(entries) = entries {
        let formatted: Vec<String> = entries
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry; one with no copy prints in place.
                let copied = { let v_guard = v.lock().unwrap(); v_guard.as_ref().map(|val| go_any_try_clone(val.as_ref())) };
                match copied {
                    Some(Some(val)) => format!("{}:{}", go_display_value(k), format_any_nested(val.as_ref())),
                    Some(None) => {
                        let v_guard = v.lock().unwrap();
                        match v_guard.as_ref() {
                            Some(val) => format!("{}:{}", go_display_value(k), format_any_nested(val.as_ref())),
                            None => format!("{}:<nil>", go_display_value(k)),
                        }
                    }
                    None => format!("{}:<nil>", go_display_value(k)),
                }
            })
            .collect();
        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// Go's append for a []any, whose elements have no Clone: in place while
/// the slice has room, else into a new backing array holding __copy of the
/// elements, so a full slice that shares its array with another one leaves
/// that array as it was. An element __copy has no copy for, such as a
/// channel or a function, leaves the append to GoSliceAppendBoxed.
trait GoSliceAppendInterfaces<T> {
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>);
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>);
}

impl<T> GoSliceAppendInterfaces<T> for GoSlice<T>
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>) {
        if self.len() == self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::push(self, __value);
    }
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>) {
        let __values = __values.into_boxed_values();
        if self.len() + __values.len() > self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::extend(self, __values);
    }
}

fn go_slice_copy_into_own_array<T>(__slice: &mut GoSlice<T>, __copy: &impl Fn(&T) -> Option<T>)
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    let mut __own = GoSlice::with_capacity(__slice.capacity());
    for __elem in __slice.as_slice() {
        match __copy(__elem) {
            Some(__elem_copy) => GoSliceAppendBoxed::push(&mut __own, __elem_copy),
            None => return,
        }
    }
    *__slice = __own;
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Lambda>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Builtin>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<List>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Symbol>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<Arc<GoCell<Option<Lambda>>>>() { return "*main.Lambda" }
    if val.is::<Builtin>() { return "main.Builtin" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<List>() { return "main.List" }
    if val.is::<Symbol>() { return "main.Symbol" }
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



#[derive(Debug)]
pub struct Symbol(pub Arc<GoCell<Option<String>>>);

impl Clone for Symbol {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Symbol(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Symbol {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Symbol {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Symbol {}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Symbol {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Symbol {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Symbol {
    type Output = Symbol;
    fn add(self, other: Self) -> Symbol {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Symbol(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Symbol {
    type Output = Symbol;
    fn add(self, other: String) -> Symbol {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Symbol(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Symbol {
    type Output = Symbol;
    fn add(self, other: &str) -> Symbol {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Symbol(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Clone, Default)]
pub struct List(pub Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>);

impl Display for List {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_any_slice(&self.0))
    }
}


pub type Builtin = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>;


#[derive(Clone, Default)]
pub struct Lambda {
    pub params: Arc<GoCell<Option<Vec<Symbol>>>>,
    pub body: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
    pub env: Arc<GoCell<Option<Env>>>,
}

impl Lambda {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.params.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.body.clone();
        let __go_clone_2_0 = self.env.clone();
        Self {
            params: __go_clone_0_0,
            body: __go_clone_1_0,
            env: __go_clone_2_0,
        }
    }
}

impl std::fmt::Display for Lambda {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.params));
        let __go_fmt_1 = format!("{}", match self.body.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        let __go_fmt_2 = format!("{}", { let __guard = self.env.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Clone, Default)]
pub struct Env {
    pub vars: Arc<GoCell<Option<BTreeMap<Symbol, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>,
    pub outer: Arc<GoCell<Option<Env>>>,
}

impl Env {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.vars.clone();
        let __go_clone_1_0 = self.outer.clone();
        Self {
            vars: __go_clone_0_0,
            outer: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for Env {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_any_map(&self.vars));
        let __go_fmt_1 = format!("{}", { let __guard = self.outer.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl Env {
    pub fn find(&self, s: Arc<GoCell<Option<Symbol>>>) -> (Arc<GoCell<Option<Env>>>, bool) {
        if let Some(mut e) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut cur = e.clone();
    while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        {
        let (_, mut ok) = { let __map = { let __map_holder = (*cur.lock().unwrap().as_ref().unwrap()).vars.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } };;
        if ok {
            return (cur.clone(), true);;
        }
    }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).outer.clone(); cur = new_val; };
    }
        return (Arc::new(GoCell::new(None)), false);
        } else {
        let mut cur = Arc::new(GoCell::new(Some(self.clone())));
    while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        {
        let (_, mut ok) = { let __map = { let __map_holder = (*cur.lock().unwrap().as_ref().unwrap()).vars.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } };;
        if ok {
            return (cur.clone(), true);;
        }
    }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).outer.clone(); cur = new_val; };
    }
        return (Arc::new(GoCell::new(None)), false);
        }
    }
}

pub fn tokenize(mut s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    { let new_val = strings::replace_all(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("(".to_string()))), Arc::new(GoCell::new(Some(" ( ".to_string())))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *s.lock().unwrap() = __moved_val; };
    { let new_val = strings::replace_all(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(")".to_string()))), Arc::new(GoCell::new(Some(" ) ".to_string())))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *s.lock().unwrap() = __moved_val; };
    strings::fields(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn parse(toks: Arc<GoCell<Option<Vec<String>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    if { let __tmp_x = ({ let __slice_holder = toks.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("unexpected EOF"))))))
        );
    }
    let mut t = Arc::new(GoCell::new(Some({ let __seq = ({ let __v = (*toks.lock().unwrap().as_ref().unwrap()).clone(); __v }); __seq[(0) as usize].clone() })));
    { let new_val = Arc::new(GoCell::new(Some({ let __slice_holder = toks.clone(); let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = (1) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))); let __cloned_val = { let __guard = new_val.lock().unwrap(); (*__guard).clone() }; *toks.lock().unwrap() = __cloned_val; };
    { let _switch_val = ({ let __v = (*t.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == ("(".to_string()) {
            let mut l: Arc<GoCell<Option<List>>> = Arc::new(GoCell::new(Some(Default::default())));
            while {
                let __go_cond_0 = { let __tmp_x = ({ let __slice_holder = toks.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 0; __tmp_x > __tmp_y };
                if __go_cond_0 {
                    let __go_cond_1 = {
                        let __tmp_x = { let __seq = ({ let __v = (*toks.lock().unwrap().as_ref().unwrap()).clone(); __v }); __seq[(0) as usize].clone() };
                        let __tmp_y = ")".to_string();
                        __tmp_x != __tmp_y
                    };
                    __go_cond_1
                } else {
                    false
                }
            } {
        let (mut v, mut err) = parse(toks.clone());
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        return (Arc::new(GoCell::new(None)), { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    }
        { let new_val = { let __base = { let __named_slice = l.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push({ let __any_holder = v.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }); Arc::new(GoCell::new(Some(List(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *l.lock().unwrap() = __moved_val; };
    }
            if { let __tmp_x = ({ let __slice_holder = toks.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("missing )"))))))
        );
    }
            { let new_val = Arc::new(GoCell::new(Some({ let __slice_holder = toks.clone(); let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = (1) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))); let __cloned_val = { let __guard = new_val.lock().unwrap(); (*__guard).clone() }; *toks.lock().unwrap() = __cloned_val; };
            return ({ let __arg_value = Arc::new(GoCell::new(Some(Box::new((*l.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>))); __arg_value }, Arc::new(GoCell::new(None)));
        } else if _switch_val == (")".to_string()) {
            return (
                Arc::new(GoCell::new(None)),
                Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("unexpected )"))))))
            );
        }
    }
    {
        let (mut n, mut err) = strconv::parse_float(Arc::new(GoCell::new(Some({ let __arg_holder = t.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(64))));;
        if { let __nil_result = (*err.lock().unwrap()).is_none(); __nil_result } {
            return (Arc::new(GoCell::new(Some(Box::new(n) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));;
        }
    }
    return (
        { let __arg_value = Arc::new(GoCell::new(Some(Box::new(Symbol(Arc::new(GoCell::new(Some((*t.lock().unwrap().as_ref().unwrap()).clone()))))) as Box<dyn Any + Send + Sync>))); __arg_value },
        Arc::new(GoCell::new(None))
    );
}

pub fn eval(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, env: Arc<GoCell<Option<Env>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    {
    let _ts_subject = x.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<Symbol>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<Symbol>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        let (mut e, mut ok) = __go_nil_recv_env_find(env.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
        if !ok {
        return (
            Arc::new(GoCell::new(None)),
            { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("undefined: {}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))); __arg_value }
        );
    };
        return ({ let __arg_value = go_any_handle_copy(&{ let __map = { let __map_holder = (*e.lock().unwrap().as_ref().unwrap()).vars.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }); __arg_value }, Arc::new(GoCell::new(None)));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<f64>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<f64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return ({ let __arg_value = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>))); __arg_value }, Arc::new(GoCell::new(None)));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<List>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<List>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        if { let __tmp_x = ({ let __slice_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return ({ let __arg_value = Arc::new(GoCell::new(Some(Box::new((*v.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>))); __arg_value }, Arc::new(GoCell::new(None)));
    };
        {
        let (mut head, mut ok) = ({
        let __idx = (0) as usize;
        let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice };
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<Symbol>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });;
        if ok {
            { let _switch_val = ({ let __v = (*head.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == (Symbol(Arc::new(GoCell::new(Some("if".to_string()))))) {
            let (mut c, mut err) = eval(
                Arc::new(GoCell::new(Some({ let __idx = (1) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))),
                env.clone()
            );
            if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        return (Arc::new(GoCell::new(None)), { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    }
            {
        let (mut b, mut ok) = ({
        let val = c.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<bool>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(false))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(false))), false)
        }
    });;
        if ok && !{ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v } {
            return eval(
                Arc::new(GoCell::new(Some({ let __idx = (3) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))),
                env.clone()
            );;
        }
    }
            return eval(
                Arc::new(GoCell::new(Some({ let __idx = (2) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))),
                env.clone()
            );
        } else if _switch_val == (Symbol(Arc::new(GoCell::new(Some("define".to_string()))))) {
            let (mut val, mut err) = eval(
                Arc::new(GoCell::new(Some({ let __idx = (2) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))),
                env.clone()
            );
            if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        return (Arc::new(GoCell::new(None)), { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    }
            { let __map_key = ({
        let __idx = (1) as usize;
        let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice };
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<Symbol>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.Symbol")).clone()
    }); let __map_value = go_any_handle_copy(&val); (*(*env.lock().unwrap().as_ref().unwrap()).vars.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
            return (Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)));
        } else if _switch_val == (Symbol(Arc::new(GoCell::new(Some("lambda".to_string()))))) {
            let mut ps: Arc<GoCell<Option<Vec<Symbol>>>> = Arc::new(GoCell::new(None));
            { let __range_holder = { let __named_slice = &(({
        let __idx = (1) as usize;
        let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice };
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<List>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.List")).clone()
    })); __named_slice.0.clone() }; let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for p in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = ps.clone(); let __append_value = ({
        let any_val: &(dyn Any + Send + Sync) = p.as_ref();
        any_val.downcast_ref::<Symbol>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "main.Symbol")).clone()
    }); let mut __appended: Vec<Symbol> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *ps.lock().unwrap() = __slice_header; };
    } }
            return (
                { let __arg_value = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Lambda { params: { let __slice_header = GoSliceHeader::go_slice_header(&ps); Arc::new(GoCell::new(__slice_header)) }, body: Arc::new(GoCell::new(Some({ let __idx = (2) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))), env: env.clone(), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))); __arg_value },
                Arc::new(GoCell::new(None))
            );
        }
    };
        }
    };
        let (mut f, mut err) = eval(
            Arc::new(GoCell::new(Some({ let __idx = (0) as usize; let __seq_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))),
            env.clone()
        );;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        return (Arc::new(GoCell::new(None)), { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    };
        let mut args: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>> = Arc::new(GoCell::new(Some({ let mut v: Vec<Box<dyn Any + Send + Sync>> = (0..({ let __tmp_x = ({ let __slice_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize).map(|_| Box::new(GoNilAny) as Box<dyn Any + Send + Sync>).collect(); v.truncate((0) as usize); v })));;
        { let __range_holder = { let __named_slice = List(Arc::new(GoCell::new(Some({ let __slice_holder = { let __named_slice = v.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = (1) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3(__low, __high, __max) })))); __named_slice.0.clone() }; let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for a in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        let (mut av, mut err) = eval(Arc::new(GoCell::new(Some(go_any_clone(a.as_ref())))), env.clone());
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        return (Arc::new(GoCell::new(None)), { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = args.clone(); let __append_value = { let __any_holder = av.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }; let mut __appended: Vec<Box<dyn Any + Send + Sync>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Arc::new(GoCell::new(Some(__appended))) })); *args.lock().unwrap() = __slice_header; };
    } };
        {
    let _ts_subject = f.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<Builtin>()).is_some() {
        let r#fn = _ts_val.and_then(|__v| __v.downcast_ref::<Builtin>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = r#fn.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                args.clone()
            )
        };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Lambda>>>>()).is_some() {
        let r#fn = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Lambda>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        let mut inner = Arc::new(GoCell::new(Some(Env { vars: Arc::new(GoCell::new(Some(BTreeMap::<Symbol, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([])))), outer: { let __field = (*r#fn.lock().unwrap().as_ref().unwrap()).env.clone(); __field }, ..Default::default() })));;
        { let __range_holder = (*r#fn.lock().unwrap().as_ref().unwrap()).params.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, p) in __range_values.iter().cloned().enumerate() {
        let i = __range_index as i64;
        { let __map_key = p.clone(); let __map_value = Arc::new(GoCell::new(Some({ let __idx = (i) as usize; let __seq_holder = args.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))); (*(*inner.lock().unwrap().as_ref().unwrap()).vars.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } };
        return eval({ let __field = go_any_handle_copy(&(*r#fn.lock().unwrap().as_ref().unwrap()).body); __field }, inner.clone());;
    } else {
        let r#fn = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return (
            Arc::new(GoCell::new(None)),
            { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("not a function: {}", { let __text = match f.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })))))); __arg_value }
        );;
    }
    }
    unreachable!();;
    }
    }
    return (
        Arc::new(GoCell::new(None)),
        { let __arg_value = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("bad expr {}", { let __type_name = match x.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name })))))); __arg_value }
    );
}

pub fn num2(f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>) -> Builtin {
    let f_closure_clone = f.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |args: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>| -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut args = Arc::new(GoCell::new((*args.lock().unwrap()).clone()));
        let (mut a, mut ok1) = ({
        let __idx = (0) as usize;
        let __seq_holder = args.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<f64>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(0.0))), false)
        }
    });
        let (mut b, mut ok2) = ({
        let __idx = (1) as usize;
        let __seq_holder = args.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<f64>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(0.0))), false)
        }
    });
        if !ok1 || !ok2 {
        return (
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("expected numbers, got {}", format_any_slice(&args)))))))
        );
    }
        return (
            { let __arg_value = {
                let __f: Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = f_closure_clone.lock().unwrap().as_ref().unwrap().clone();
                (__f)(
                    Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                    Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
                )
            }.clone(); __arg_value },
            Arc::new(GoCell::new(None))
        );
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>)));
}

pub fn show(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
    if _ts_val.and_then(|__v| __v.downcast_ref::<List>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<List>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        let mut parts = Arc::new(GoCell::new(Some(vec!["".to_string(); ({ let __slice_holder = { let __named_slice = x.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }) as usize])));;
        { let __range_holder = { let __named_slice = x.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for (__range_index, e) in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }).enumerate() {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*show(Arc::new(GoCell::new(Some(go_any_clone(e.as_ref()))))).lock().unwrap().as_ref().unwrap()).clone(); (*parts.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } };
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", "(".to_string()));
            __s.push_str(&format!("{}", (*strings::join(parts.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", ")".to_string()));
            __s
        })));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Lambda>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Lambda>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("<lambda/{}>", ({ let __len = ({ let __len_target = { let __field = (*x.lock().unwrap().as_ref().unwrap()).params.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })))));;
    } else if _ts_is_nil {
        let x = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("nil".to_string())));;
    }
    }
    Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })))))
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut global = Arc::new(GoCell::new(Some(Env { vars: Arc::new(GoCell::new(Some(BTreeMap::<Symbol, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([(Symbol(Arc::new(GoCell::new(Some("+".to_string())))), Arc::new(GoCell::new(Some(Box::new(num2(Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<f64>>>, b: Arc<GoCell<Option<f64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        return Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as Box<dyn Any + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))).clone()) as Box<dyn Any + Send + Sync>)))), (Symbol(Arc::new(GoCell::new(Some("-".to_string())))), Arc::new(GoCell::new(Some(Box::new(num2(Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<f64>>>, b: Arc<GoCell<Option<f64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        return Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }) as Box<dyn Any + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))).clone()) as Box<dyn Any + Send + Sync>)))), (Symbol(Arc::new(GoCell::new(Some("*".to_string())))), Arc::new(GoCell::new(Some(Box::new(num2(Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<f64>>>, b: Arc<GoCell<Option<f64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        return Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }) as Box<dyn Any + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))).clone()) as Box<dyn Any + Send + Sync>)))), (Symbol(Arc::new(GoCell::new(Some("<".to_string())))), Arc::new(GoCell::new(Some(Box::new(num2(Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<f64>>>, b: Arc<GoCell<Option<f64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        return Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y }) as Box<dyn Any + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<f64>>>, Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))).clone()) as Box<dyn Any + Send + Sync>)))), (Symbol(Arc::new(GoCell::new(Some("list".to_string())))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |args: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>| -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut args = Arc::new(GoCell::new((*args.lock().unwrap()).clone()));
        return (
            Arc::new(GoCell::new(Some(Box::new(List({ let __slice_header = GoSliceHeader::go_slice_header(&(args.clone())); Arc::new(GoCell::new(__slice_header)) })) as Box<dyn Any + Send + Sync>))),
            Arc::new(GoCell::new(None))
        );
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))))])))), outer: Default::default(), ..Default::default() })));
    let mut progs = Arc::new(GoCell::new(Some(vec!["(define fact (lambda (n) (if (< n 2) 1 (* n (fact (- n 1))))))".to_string(), "(fact 10)".to_string(), "(define make-adder (lambda (x) (lambda (y) (+ x y))))".to_string(), "(define add5 (make-adder 5))".to_string(), "(add5 37)".to_string(), "(list 1 (list 2 3) (+ 1 1.5))".to_string(), "(undefined 1)".to_string(), "(+ 1 (list))".to_string(), "(fact".to_string(), "make-adder".to_string(), "(1 2)".to_string()])));
    { let __range_holder = progs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        let mut toks = tokenize(Arc::new(GoCell::new(Some((*p).clone()))));
        let mut toks = { let __slice_header = GoSliceHeader::go_slice_header(&toks); Arc::new(GoCell::new(__slice_header)) };
        let (mut ast, mut err) = parse(toks.clone());
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "parse error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        continue
    }
        let (mut res, __tmp_1) = eval(go_any_handle_copy(&ast), global.clone()); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        println!("{} {}", format!("{}", "error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        continue
    }
        println!("{}", format!("{}", (*show(go_any_handle_copy(&res)).lock().unwrap().as_ref().unwrap())));
    } }
}

pub fn __go_nil_recv_env_find(e: Arc<GoCell<Option<Env>>>, s: Arc<GoCell<Option<Symbol>>>) -> (Arc<GoCell<Option<Env>>>, bool) {
    let mut cur = e.clone();
    while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        {
        let (_, mut ok) = { let __map = { let __map_holder = (*cur.lock().unwrap().as_ref().unwrap()).vars.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } };;
        if ok {
            return (cur.clone(), true);;
        }
    }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).outer.clone(); cur = new_val; };
    }
    return (Arc::new(GoCell::new(None)), false);
}

impl GoValueClone for Lambda {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Env {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
