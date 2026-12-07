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
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

struct GoAnyEqProbe<'a, T>(&'a T, &'a T);

trait GoAnyEqByPartialEq {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T: PartialEq> GoAnyEqByPartialEq for GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { self.0 == self.1 }
}

#[allow(dead_code)]
trait GoAnyEqUncomparable {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T> GoAnyEqUncomparable for &GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { panic!("interface comparison with uncomparable dynamic type") }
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
    if let Some(v) = value.downcast_ref::<__kit_Pair__string__float64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    go_clone_registered_any(value)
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
pub struct Item {
    pub name: Arc<GoCell<Option<String>>>,
    pub price: Arc<GoCell<Option<i64>>>,
}

impl Item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.price.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            price: __go_clone_1_0,
        }
    }
}


impl Default for Item {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            name: __go_default_0_0,
            price: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.price.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct __kit_Stack__int {
    pub items: Arc<GoCell<Option<Vec<i64>>>>,
}

impl __kit_Stack__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for __kit_Stack__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct __kit_Stack__ptr_Item {
    pub items: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Item>>>>>>>,
}

impl __kit_Stack__ptr_Item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for __kit_Stack__ptr_Item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice_wrapped(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct __kit_Stack__string {
    pub items: Arc<GoCell<Option<Vec<String>>>>,
}

impl __kit_Stack__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for __kit_Stack__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct __kit_Set__string(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<AnonymousStruct1>>>>>>>);

impl Display for __kit_Set__string {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_map(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct __kit_Pair__int__slice_string {
    pub first: Arc<GoCell<Option<i64>>>,
    pub second: Arc<GoCell<Option<Vec<String>>>>,
}

impl __kit_Pair__int__slice_string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for __kit_Pair__int__slice_string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for __kit_Pair__int__slice_string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone)]
pub struct __kit_Pair__string__float64 {
    pub first: Arc<GoCell<Option<String>>>,
    pub second: Arc<GoCell<Option<f64>>>,
}

impl __kit_Pair__string__float64 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for __kit_Pair__string__float64 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for __kit_Pair__string__float64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone)]
pub struct __kit_Index__ptr_Item {
    pub by_key: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Item>>>>>>>,
    pub order: Arc<GoCell<Option<__kit_Stack__string>>>,
}

impl __kit_Index__ptr_Item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.by_key.clone();
        let __go_clone_1_0 = { let __guard = self.order.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            by_key: __go_clone_0_0,
            order: __go_clone_1_0,
        }
    }
}


impl Default for __kit_Index__ptr_Item {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(__kit_Stack__string::default())));
        Self {
            by_key: __go_default_0_0,
            order: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for __kit_Index__ptr_Item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.by_key));
        let __go_fmt_1 = format!("{}", (*self.order.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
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


impl Item {
    pub fn key(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl __kit_Stack__int {
    pub fn push(&mut self, v: Arc<GoCell<Option<i64>>>) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.items.clone(); let __append_value = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.items.lock().unwrap() = __slice_header; };
    }

    pub fn pop(&mut self) -> (i64, bool) {
        let mut zero: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }, false);
    }
        let mut v = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = self.items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() })));
        { let new_val = Arc::new(GoCell::new(Some({
            let __seq_holder = self.items.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))); self.items = new_val; };
        return ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }, true);
    }

    pub fn len(&self) -> i64 {
        ({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64
    }
}

impl __kit_Stack__ptr_Item {
    pub fn push(&mut self, v: Arc<GoCell<Option<Item>>>) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.items.clone(); let __append_value = v.clone(); let mut __appended: Vec<Arc<GoCell<Option<Item>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.items.lock().unwrap() = __slice_header; };
    }

    pub fn pop(&mut self) -> (Arc<GoCell<Option<Item>>>, bool) {
        let mut zero: Arc<GoCell<Option<Item>>> = Arc::new(GoCell::new(None));
        if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (zero.clone(), false);
    }
        let mut v = { let __seq = { let __seq_holder = self.items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }.clone();
        { let new_val = Arc::new(GoCell::new(Some({
            let __seq_holder = self.items.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __max = __source_cap;
            __seq.reslice3(__low, __high, __max)
        }))); self.items = new_val; };
        return (v.clone(), true);
    }

    pub fn len(&self) -> i64 {
        ({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64
    }
}

impl __kit_Stack__string {
    pub fn push(&mut self, v: Arc<GoCell<Option<String>>>) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.items.clone(); let __append_value = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.items.lock().unwrap() = __slice_header; };
    }

    pub fn pop(&mut self) -> (Arc<GoCell<Option<String>>>, bool) {
        let mut zero: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
        if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 0; __tmp_x == __tmp_y } {
        return ({ let __owned = zero.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }, false);
    }
        let mut v = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = self.items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() })));
        { let new_val = Arc::new(GoCell::new(Some({
            let __seq_holder = self.items.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))); self.items = new_val; };
        return ({ let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }, true);
    }

    pub fn len(&self) -> i64 {
        ({ let __len = ({ let __len_target = { let __field = self.items.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64
    }
}

impl __kit_Set__string {
    pub fn add(&self, k: Arc<GoCell<Option<String>>>) {
        let mut __self = self.clone();
        { let __map_key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(AnonymousStruct1 {  }))); (*__self.0.clone().lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }

    pub fn has(&self, k: Arc<GoCell<Option<String>>>) -> bool {
        let (_, mut ok) = { let __map = { let __map_holder = self.0.clone().clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Arc::new(GoCell::new(Some(Default::default()))), false) } };
        ok
    }
}

impl __kit_Pair__int__slice_string {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("({}, {})", format!("{}", (*self.first.lock().unwrap().as_ref().unwrap())), format!("{}", format_slice(&self.second.clone()))))))
    }
}

impl __kit_Pair__string__float64 {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("({}, {})", format!("{}", (*self.first.lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = go_float_string(((*self.second.lock().unwrap().as_ref().unwrap())) as f64, false); __text })))))
    }
}

impl __kit_Index__ptr_Item {
    pub fn put(&mut self, v: Arc<GoCell<Option<Item>>>) {
        {
        let (_, mut ok) = { let __map = { let __map_holder = self.by_key.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&{ let __map_key_holder = { let __recv = v.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.key(); __result }.clone(); let __map_key_guard = __map_key_holder.lock().unwrap(); let __cloned = (*__map_key_guard.as_ref().unwrap()).clone(); std::mem::drop(__map_key_guard); __cloned })) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } };;
        if !ok {
            { let __recv = self.order.clone(); let __recv_ptr: *mut __kit_Stack__string = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__string }; let __result = unsafe { &mut *__recv_ptr }.push({ let __recv = v.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.key(); __result }); __result };;
        }
    }
        { let __map_key = { let __map_key_holder = { let __recv = v.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.key(); __result }.clone(); let __map_key_guard = __map_key_holder.lock().unwrap(); let __cloned = (*__map_key_guard.as_ref().unwrap()).clone(); std::mem::drop(__map_key_guard); __cloned }; let __map_value = v.clone(); (*self.by_key.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }

    pub fn get(&self, k: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<Item>>>, bool) {
        let (mut v, mut ok) = { let __map = { let __map_holder = self.by_key.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } };
        return (v.clone(), ok);
    }

    pub fn keys(&self) -> Arc<GoCell<Option<String>>> {
        let mut keys = Arc::new(GoCell::new(Some({ let mut v: Vec<String> = (0..(({ let __len = ({ let __len_target = { let __field = self.by_key.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })) as usize).map(|_| "".to_string()).collect(); v.truncate((0) as usize); v })));
        for (k, _) in { let __range_holder = self.by_key.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = keys.clone(); let __append_value = k.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *keys.lock().unwrap() = __slice_header; };
    }
        sort::strings(keys.clone());
        return strings::join(keys.clone(), Arc::new(GoCell::new(Some(",".to_string()))));
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_generictypes_kit::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut s: Arc<GoCell<Option<__kit_Stack__int>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = s.clone(); let __recv_ptr: *mut __kit_Stack__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__int }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(1)))); __result };
    { let __recv = s.clone(); let __recv_ptr: *mut __kit_Stack__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__int }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(2)))); __result };
    let (mut v, mut ok) = { let __recv = s.clone(); let __recv_ptr: *mut __kit_Stack__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__int }; let __result = unsafe { &mut *__recv_ptr }.pop(); __result };
    println!("{} {} {}", format!("{}", v), format!("{}", ok), format!("{}", { let __recv = s.clone(); let __recv_ptr: *const __kit_Stack__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Stack__int }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut items: Arc<GoCell<Option<__kit_Stack__ptr_Item>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = items.clone(); let __recv_ptr: *mut __kit_Stack__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(Item { name: Arc::new(GoCell::new(Some("pen".to_string()))), price: Arc::new(GoCell::new(Some(2))), ..Default::default() })))); __result };
    let (mut it, _) = { let __recv = items.clone(); let __recv_ptr: *mut __kit_Stack__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.pop(); __result };
    let (_, mut empty) = { let __recv = items.clone(); let __recv_ptr: *mut __kit_Stack__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Stack__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.pop(); __result };
    println!("{} {}", format!("{}", (*{ let __field = (*it.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", empty));
    let mut seen = Arc::new(GoCell::new(Some(__kit_Set__string(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<AnonymousStruct1>>>>::from([]))))))));
    { let __recv = seen.clone(); let __recv_ptr: *const __kit_Set__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Set__string }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some("x".to_string())))); __result };
    { let __recv = seen.clone(); let __recv_ptr: *const __kit_Set__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Set__string }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some("x".to_string())))); __result };
    println!("{} {} {}", format!("{}", { let __recv = seen.clone(); let __recv_ptr: *const __kit_Set__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Set__string }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("x".to_string())))); __result }), format!("{}", { let __recv = seen.clone(); let __recv_ptr: *const __kit_Set__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Set__string }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("y".to_string())))); __result }), format!("{}", { let __named_map_holder = seen.clone(); let __named_map_guard = __named_map_holder.lock().unwrap(); let __map_holder = __named_map_guard.as_ref().map(|__v| __v.0.clone()); std::mem::drop(__named_map_guard); __map_holder.as_ref().map(|__map_holder| { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }).unwrap_or(0) }));
    let mut p = __kit__make_pair__string__float64(Arc::new(GoCell::new(Some("k".to_string()))), Arc::new(GoCell::new(Some(3.5))));
    let mut q = Arc::new(GoCell::new(Some(__kit_Pair__int__slice_string { first: Arc::new(GoCell::new(Some(1))), second: Arc::new(GoCell::new(Some(vec!["a".to_string()]))), ..Default::default() })));
    println!("{} {} {} {}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).first.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __slice_field = (*q.lock().unwrap().as_ref().unwrap()).second.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).second.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", { let __v = (*q.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }));
    let mut ix = __kit__new_index__ptr__item();
    { let __recv = ix.clone(); let __recv_ptr: *mut __kit_Index__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Index__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some(Item { name: Arc::new(GoCell::new(Some("cup".to_string()))), price: Arc::new(GoCell::new(Some(3))), ..Default::default() })))); __result };
    { let __recv = ix.clone(); let __recv_ptr: *mut __kit_Index__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Index__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some(Item { name: Arc::new(GoCell::new(Some("ink".to_string()))), price: Arc::new(GoCell::new(Some(1))), ..Default::default() })))); __result };
    { let __recv = ix.clone(); let __recv_ptr: *mut __kit_Index__ptr_Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut __kit_Index__ptr_Item }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some(Item { name: Arc::new(GoCell::new(Some("cup".to_string()))), price: Arc::new(GoCell::new(Some(4))), ..Default::default() })))); __result };
    let (mut cup, mut found) = { let __recv = ix.clone(); let __recv_ptr: *const __kit_Index__ptr_Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Index__ptr_Item }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some("cup".to_string())))); __result };
    let (_, mut missing) = { let __recv = ix.clone(); let __recv_ptr: *const __kit_Index__ptr_Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Index__ptr_Item }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some("pad".to_string())))); __result };
    { let __go_print_arg_1 = { let __recv = ix.clone(); let __recv_ptr: *const __kit_Index__ptr_Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const __kit_Index__ptr_Item }; let __result = unsafe { &*__recv_ptr }.keys(); __result }; let __go_print_value = println!("{} {} {} {}", format!("{}", (*{ let __field = (*cup.lock().unwrap().as_ref().unwrap()).price.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", found), format!("{}", missing), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut boxed: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<__kit_Pair__string__float64>("kit.Pair[string,float64]", |__value| { let __typed = __value.downcast_ref::<__kit_Pair__string__float64>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<__kit_Pair__string__float64>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<__kit_Pair__string__float64>().expect("registered interface equality type mismatch"); __right.downcast_ref::<__kit_Pair__string__float64>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync> })));
    {
        let (mut back, mut ok) = ({
        let val = boxed.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<__kit_Pair__string__float64>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });;
        if ok {
            print!("{} {} {} {}\n", format!("{}", "kit.Pair[string,float64]"), format!("{}", { let _ = s.clone(); "*kit.Stack[int]" }), format!("{}", "*kit.Index[*main.Item]"), format!("{}", { let __text = go_float_string(((*{ let __field = (*back.lock().unwrap().as_ref().unwrap()).second.clone(); __field }.lock().unwrap().as_ref().unwrap())) as f64, false); __text }));;
        }
    }
}

pub fn __kit__make_pair__string__float64(a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<__kit_Pair__string__float64>>> {
    Arc::new(GoCell::new(Some(__kit_Pair__string__float64 { first: Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), second: Arc::new(GoCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })))
}

pub fn __kit__new_index__ptr__item() -> Arc<GoCell<Option<__kit_Index__ptr_Item>>> {
    Arc::new(GoCell::new(Some(__kit_Index__ptr_Item { by_key: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Item>>>>::from([])))), ..Default::default() })))
}

impl GoValueClone for Item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Stack__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Stack__ptr_Item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Stack__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Pair__int__slice_string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Pair__string__float64 {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __kit_Index__ptr_Item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
