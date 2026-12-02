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
use std::thread;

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

/// A struct with a float field is a map key: -0 and +0 are one key, as ==
/// says, and fields order the keys without Eq or Ord on floats (#349). A
/// goroutine builds a map of them too.
#[derive(Debug, Clone)]
pub struct F {
    pub x: Arc<GoCell<Option<f64>>>,
}

impl F {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for F {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for F {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.x.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for F {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for F {}

impl PartialOrd for F {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for F {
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
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Outer {
    pub r#in: Arc<GoCell<Option<F>>>,
    pub name: Arc<GoCell<Option<String>>>,
}

impl Outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#in.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            r#in: __go_clone_0_0,
            name: __go_clone_1_0,
        }
    }
}


impl Default for Outer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(F::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            r#in: __go_default_0_0,
            name: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#in.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Outer {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r#in.lock().unwrap().as_ref().cloned() }; let __right = { other.r#in.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Outer {}

impl PartialOrd for Outer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Outer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.r#in.lock().unwrap().as_ref().cloned() };
            let __right = { other.r#in.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.name.lock().unwrap().as_ref().cloned() };
            let __right = { other.name.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Reading {
    pub station: Arc<GoCell<Option<String>>>,
    pub temp: Arc<GoCell<Option<f32>>>,
    pub weight: Arc<GoCell<Option<f64>>>,
}

impl Reading {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.station.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.temp.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.weight.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            station: __go_clone_0_0,
            temp: __go_clone_1_0,
            weight: __go_clone_2_0,
        }
    }
}


impl Default for Reading {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0.0)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            station: __go_default_0_0,
            temp: __go_default_1_0,
            weight: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Reading {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.station.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = go_float_string(((*self.temp.lock().unwrap().as_ref().unwrap())) as f64, true);
        let __go_fmt_2 = go_float_string(((*self.weight.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
impl PartialEq for Reading {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.station.lock().unwrap().as_ref().cloned() }; let __right = { other.station.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.temp.lock().unwrap().as_ref().cloned() }; let __right = { other.temp.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.weight.lock().unwrap().as_ref().cloned() }; let __right = { other.weight.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Reading {}

impl PartialOrd for Reading {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Reading {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.station.lock().unwrap().as_ref().cloned() };
            let __right = { other.station.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.temp.lock().unwrap().as_ref().cloned() };
            let __right = { other.temp.lock().unwrap().as_ref().cloned() };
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
            let __left = { self.weight.lock().unwrap().as_ref().cloned() };
            let __right = { other.weight.lock().unwrap().as_ref().cloned() };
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


#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub y: Arc<GoCell<Option<f64>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.y.lock().unwrap().as_ref().cloned() }; let __right = { other.y.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct1 {}

impl PartialOrd for AnonymousStruct1 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct1 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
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
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            y: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            y: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.y.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<F, Arc<GoCell<Option<bool>>>>::from([]))));
    { let __map_key = F { x: Arc::new(GoCell::new(Some(1.5))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(true))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {}", format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&F { x: Arc::new(GoCell::new(Some(1.5))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }));
    let mut n = Arc::new(GoCell::new(Some(BTreeMap::<AnonymousStruct1, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_holder = n.clone(); let __key = AnonymousStruct1 { y: Arc::new(GoCell::new(Some(2.0))) }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    { let __map_holder = n.clone(); let __key = AnonymousStruct1 { y: Arc::new(GoCell::new(Some(2.0))) }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    println!("{}", format!("{}", format_map(&n)));
    let mut zeros = Arc::new(GoCell::new(Some(BTreeMap::<F, Arc<GoCell<Option<String>>>>::from([]))));
    { let __map_key = F { x: Arc::new(GoCell::new(Some(0.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some("plus".to_string()))); (*zeros.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = F { x: Arc::new(GoCell::new(Some(math::copysign(Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(-1.0))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some("minus".to_string()))); (*zeros.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {}", format!("{}", ({ let __len = (*zeros.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = zeros.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&F { x: Arc::new(GoCell::new(Some(0.0))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }));
    let mut nan = Arc::new(GoCell::new(Some(BTreeMap::<F, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_key = F { x: Arc::new(GoCell::new(Some(math::na_n()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(1))); (*nan.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = F { x: Arc::new(GoCell::new(Some(1.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(2))); (*nan.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = F { x: Arc::new(GoCell::new(Some(-3.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(3))); (*nan.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {} {}", format!("{}", ({ let __len = (*nan.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = nan.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&F { x: Arc::new(GoCell::new(Some(1.0))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = nan.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&F { x: Arc::new(GoCell::new(Some(-3.0))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    let mut readings = Arc::new(GoCell::new(Some(BTreeMap::<Reading, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_key = Reading { station: Arc::new(GoCell::new(Some("a".to_string()))), temp: Arc::new(GoCell::new(Some(1.5))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(1))); (*readings.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Reading { station: Arc::new(GoCell::new(Some("a".to_string()))), temp: Arc::new(GoCell::new(Some(1.5))), weight: Arc::new(GoCell::new(Some(3.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(2))); (*readings.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Reading { station: Arc::new(GoCell::new(Some("b".to_string()))), temp: Arc::new(GoCell::new(Some(-1.0))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(3))); (*readings.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_holder = readings.clone(); let __key = Reading { station: Arc::new(GoCell::new(Some("a".to_string()))), temp: Arc::new(GoCell::new(Some(1.5))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }; let __rhs = 10; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __map_handle = readings.clone(); let __delete_key = &Reading { station: Arc::new(GoCell::new(Some("b".to_string()))), temp: Arc::new(GoCell::new(Some(-1.0))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }; let mut __map_guard = __map_handle.lock().unwrap(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
    println!("{} {} {}", format!("{}", ({ let __len = (*readings.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = readings.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Reading { station: Arc::new(GoCell::new(Some("a".to_string()))), temp: Arc::new(GoCell::new(Some(1.5))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = readings.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Reading { station: Arc::new(GoCell::new(Some("a".to_string()))), temp: Arc::new(GoCell::new(Some(1.5))), weight: Arc::new(GoCell::new(Some(3.0))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    let (_, mut ok) = { let __map = { let __map_holder = readings.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&Reading { station: Arc::new(GoCell::new(Some("b".to_string()))), temp: Arc::new(GoCell::new(Some(-1.0))), weight: Arc::new(GoCell::new(Some(2.0))), ..Default::default() })) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Arc::new(GoCell::new(Some(0))), false) } };
    println!("{} {} {}", format!("{}", ok), format!("{}", { let __tmp_x = F { x: Arc::new(GoCell::new(Some(1.5))), ..Default::default() }; let __tmp_y = F { x: Arc::new(GoCell::new(Some(1.5))), ..Default::default() }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = F { x: Arc::new(GoCell::new(Some(math::na_n()))), ..Default::default() }; let __tmp_y = F { x: Arc::new(GoCell::new(Some(math::na_n()))), ..Default::default() }; __tmp_x == __tmp_y }));
    let mut nested = Arc::new(GoCell::new(Some(BTreeMap::<Outer, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_key = Outer { r#in: Arc::new(GoCell::new(Some(F { x: Arc::new(GoCell::new(Some(2.5))), ..Default::default() }))), name: Arc::new(GoCell::new(Some("n".to_string()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(1))); (*nested.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_holder = nested.clone(); let __key = Outer { r#in: Arc::new(GoCell::new(Some(F { x: Arc::new(GoCell::new(Some(2.5))), ..Default::default() }))), name: Arc::new(GoCell::new(Some("n".to_string()))), ..Default::default() }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    { let __map_key = Outer { r#in: Arc::new(GoCell::new(Some(F { x: Arc::new(GoCell::new(Some(-2.5))), ..Default::default() }))), name: Arc::new(GoCell::new(Some("n".to_string()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(5))); (*nested.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {}", format!("{}", ({ let __len = (*nested.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = nested.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Outer { r#in: Arc::new(GoCell::new(Some(F { x: Arc::new(GoCell::new(Some(2.5))), ..Default::default() }))), name: Arc::new(GoCell::new(Some("n".to_string()))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    let mut done = GoChannel::<Arc<GoCell<Option<BTreeMap<F, Arc<GoCell<Option<i64>>>>>>>>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut shared = Arc::new(GoCell::new(Some(BTreeMap::<F, Arc<GoCell<Option<i64>>>>::from([]))));;
        { let __map_key = F { x: Arc::new(GoCell::new(Some(0.25))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(4))); (*shared.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };;
        { let __send_chan = &done_thread; let __send_value = shared.clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut got = done.recv().unwrap_or_default();
    println!("{} {}", format!("{}", { let __map = { let __map_holder = got.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&F { x: Arc::new(GoCell::new(Some(0.25))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
}

impl GoValueClone for F {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Outer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Reading {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
