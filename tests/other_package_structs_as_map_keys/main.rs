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

#[derive(Clone)]
pub struct edge {
    pub from: Arc<GoCell<Option<example_com_otherpkgkeys_geo::r#mod::Point>>>,
    pub to: Arc<GoCell<Option<example_com_otherpkgkeys_geo::r#mod::Point>>>,
}

impl edge {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.from.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_0_1 = { let __guard = self.to.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            from: __go_clone_0_0,
            to: __go_clone_0_1,
        }
    }
}


impl Default for edge {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            from: __go_default_0_0,
            to: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for edge {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.from.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.to.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for edge {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.from.lock().unwrap().as_ref().cloned() }; let __right = { other.from.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.to.lock().unwrap().as_ref().cloned() }; let __right = { other.to.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for edge {}

impl PartialOrd for edge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for edge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.from.lock().unwrap().as_ref().cloned() };
            let __right = { other.from.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.to.lock().unwrap().as_ref().cloned() };
            let __right = { other.to.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


fn main() {
    go_install_panic_exit();
    ::example_com_otherpkgkeys_geo::__go_init_all();
    ::example_com_otherpkgkeys_index::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut v = example_com_otherpkgkeys_index::new();
    let mut start = Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    { let __recv = v.clone(); let __recv_ptr: *mut example_com_otherpkgkeys_index::r#mod::Visits = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result };
    { let __range_holder = example_com_otherpkgkeys_geo::neighbors(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for n in __range_values.iter() {
        let n = &n.__go_value_clone();
        { let __recv = v.clone(); let __recv_ptr: *mut example_com_otherpkgkeys_index::r#mod::Visits = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some((*n).__go_value_clone())))); __result };
        { let __range_holder = example_com_otherpkgkeys_geo::neighbors(Arc::new(GoCell::new(Some((*n).__go_value_clone())))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for m in __range_values.iter() {
        let m = &m.__go_value_clone();
        { let __recv = v.clone(); let __recv_ptr: *mut example_com_otherpkgkeys_index::r#mod::Visits = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some((*m).__go_value_clone())))); __result };
    } }
    } }
    println!("{} {} {}", format!("{}", { let __recv = v.clone(); let __recv_ptr: *const example_com_otherpkgkeys_index::r#mod::Visits = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &*__recv_ptr }.count(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }), format!("{}", { let __recv = v.clone(); let __recv_ptr: *const example_com_otherpkgkeys_index::r#mod::Visits = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &*__recv_ptr }.count(Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(2))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() })))); __result }), format!("{}", { let __recv = v.clone(); let __recv_ptr: *const example_com_otherpkgkeys_index::r#mod::Visits = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &*__recv_ptr }.count(Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(9))), y: Arc::new(GoCell::new(Some(9))), ..Default::default() })))); __result }));
    println!("{}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
        let __seq_holder = { let __recv = v.clone(); let __recv_ptr: *const example_com_otherpkgkeys_index::r#mod::Visits = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_otherpkgkeys_index::r#mod::Visits }; let __result = unsafe { &*__recv_ptr }.busiest(); __result }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (3) as usize;
        let __max = __source_cap;
        __seq.reslice3(__low, __high, __max)
    }))))));
    { let __map_key = example_com_otherpkgkeys_geo::r#mod::Tile { at: Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), layer: Arc::new(GoCell::new(Some(2))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some("start".to_string()))); (*example_com_otherpkgkeys_index::Owners.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {} {}", format!("{}", { let __map = { let __map_holder = example_com_otherpkgkeys_index::Owners.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&example_com_otherpkgkeys_geo::r#mod::Tile { layer: Arc::new(GoCell::new(Some(1))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", { let __map = { let __map_holder = example_com_otherpkgkeys_index::Owners.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&example_com_otherpkgkeys_geo::r#mod::Tile { at: Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }))), layer: Arc::new(GoCell::new(Some(2))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", ({ let __len = (*example_com_otherpkgkeys_index::Owners.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut seen = Arc::new(GoCell::new(Some(BTreeMap::<example_com_otherpkgkeys_geo::r#mod::Segment, Arc<GoCell<Option<bool>>>>::from([]))));
    { let __map_key = example_com_otherpkgkeys_geo::r#mod::Segment(Arc::new(GoCell::new(Some([({ let __v = (*start.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(2))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }])))); let __map_value = Arc::new(GoCell::new(Some(true))); (*seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {}", format!("{}", { let __map = { let __map_holder = seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&example_com_otherpkgkeys_geo::r#mod::Segment(Arc::new(GoCell::new(Some([example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }, example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(2))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }])))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }), format!("{}", { let __map = { let __map_holder = seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&example_com_otherpkgkeys_geo::r#mod::Segment(Arc::new(GoCell::new(Some([Default::default(), Default::default()])))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }));
    let mut edges = Arc::new(GoCell::new(Some(BTreeMap::<edge, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_holder = edges.clone(); let __key = edge { from: Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), to: Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }))), ..Default::default() }; let __rhs = 3; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __map_holder = edges.clone(); let __key = edge { from: Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), to: Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }))), ..Default::default() }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    println!("{} {}", format!("{}", { let __map = { let __map_holder = edges.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&edge { from: Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }))), to: Arc::new(GoCell::new(Some(example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", ({ let __len = (*edges.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut pairs = Arc::new(GoCell::new(Some(BTreeMap::<[example_com_otherpkgkeys_geo::r#mod::Point; 2], Arc<GoCell<Option<String>>>>::from([([({ let __v = (*start.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), ({ let __v = (*start.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })], Arc::new(GoCell::new(Some("loop".to_string()))))]))));
    { let __go_print_arg_1 = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __map_holder = pairs.clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__key, __value)| (__key.clone(), __value.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map_entries) => format!("map[{}]", __map_entries.iter().map(|(__key, __value)| { let __value_copy = { let __value_guard = __value.lock().unwrap(); __value_guard.as_ref().cloned() }; let __value_text = __value_copy.as_ref().map(|__value| go_display_value(__value)).unwrap_or_else(|| "<nil>".to_string()); format!("{}:{}", format_slice_values(&__key[..]), __value_text) }).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }))))); let __go_print_value = println!("{} {}", format!("{}", { let __map = { let __map_holder = pairs.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&[example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }, example_com_otherpkgkeys_geo::r#mod::Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(1))), ..Default::default() }])).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
}

impl GoValueClone for edge {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
