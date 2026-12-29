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
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct1>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i32, Arc<GoCell<Option<i32>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<String>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<u64, Arc<GoCell<Option<i8>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<G__string>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<S>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<B>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<K>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<MyInt>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<bool>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<f32>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<f64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i16>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Bytes>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Empty>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<G__int>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<MyInt>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<MyStr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<[u32; 2]>() {
        format_slice_values(&v[..])
    } else if let Some(v) = value.downcast_ref::<[u8; 3]>() {
        format_slice_values(&v[..])
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// The key of a map keyed by a float: its value, with -0 made +0, and for
/// a NaN a number of its own, since no NaN equals another.
#[derive(Clone, Copy)]
struct GoFloatKey<T>(pub T, pub u64);

trait GoFloatKeyValue: Copy {
    fn go_is_nan(self) -> bool;
    fn go_key_value(self) -> Self;
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering;
    fn go_key_string(self) -> String;
}

impl GoFloatKeyValue for f64 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self, false) }
}

impl GoFloatKeyValue for f32 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self as f64, true) }
}

fn go_float_key_nan_number() -> u64 {
    static __GO_FLOAT_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    __GO_FLOAT_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[allow(dead_code)]
impl<T: GoFloatKeyValue> GoFloatKey<T> {
    /// The key a value goes into the map under.
    fn new(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, go_float_key_nan_number());
        }
        GoFloatKey(__value.go_key_value(), 0)
    }

    /// The key a lookup or a delete looks for: a NaN finds nothing.
    fn lookup(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, u64::MAX);
        }
        GoFloatKey(__value.go_key_value(), 0)
    }
}

impl<T: GoFloatKeyValue> PartialEq for GoFloatKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl<T: GoFloatKeyValue> Eq for GoFloatKey<T> {}

impl<T: GoFloatKeyValue> PartialOrd for GoFloatKey<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: GoFloatKeyValue> Ord for GoFloatKey<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.0.go_is_nan(), other.0.go_is_nan()) {
            (true, true) => self.1.cmp(&other.1),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.0.go_key_cmp(other.0),
        }
    }
}

impl<T: GoFloatKeyValue> std::fmt::Display for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.go_key_string())
    }
}

impl<T: GoFloatKeyValue + std::fmt::Debug> std::fmt::Debug for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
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
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<GoFloatKey<f32>, Arc<GoCell<Option<String>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<GoFloatKey<f64>, Arc<GoCell<Option<bool>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<Inner>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<MyStr, Arc<GoCell<Option<Vec<i64>>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<[i8; 2], Arc<GoCell<Option<String>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i32, Arc<GoCell<Option<i32>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<String>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<u64, Arc<GoCell<Option<i8>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<G__string>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<S>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<B>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<K>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<MyInt>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<Vec<u8>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<bool>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<f32>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<f64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i16>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<[bool; 2]>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Bytes>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Empty>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<G__int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<MyInt>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<MyStr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[[i64; 2]; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[u32; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[u8; 3]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<AnonymousStruct1>() { return "struct { X int; Y int }" }
    if val.is::<Arc<GoCell<Option<BTreeMap<GoFloatKey<f32>, Arc<GoCell<Option<String>>>>>>>>() { return "map[float32]string" }
    if val.is::<Arc<GoCell<Option<BTreeMap<GoFloatKey<f64>, Arc<GoCell<Option<bool>>>>>>>>() { return "map[float64]bool" }
    if val.is::<Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<Inner>>>>>>>>() { return "map[main.K]main.Inner" }
    if val.is::<Arc<GoCell<Option<BTreeMap<MyStr, Arc<GoCell<Option<Vec<i64>>>>>>>>>() { return "map[main.MyStr][]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "map[string]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<[i8; 2], Arc<GoCell<Option<String>>>>>>>>() { return "map[[2]int8]string" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i32, Arc<GoCell<Option<i32>>>>>>>>() { return "map[int32]int32" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<String>>>>>>>>() { return "map[int]string" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() { return "*map[int]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<u64, Arc<GoCell<Option<i8>>>>>>>>() { return "map[uint64]int8" }
    if val.is::<Arc<GoCell<Option<Empty>>>>() { return "*main.Empty" }
    if val.is::<Arc<GoCell<Option<G__string>>>>() { return "*main.G[string]" }
    if val.is::<Arc<GoCell<Option<S>>>>() { return "*main.S" }
    if val.is::<Arc<GoCell<Option<Vec<B>>>>>() { return "[]main.B" }
    if val.is::<Arc<GoCell<Option<Vec<K>>>>>() { return "[]main.K" }
    if val.is::<Arc<GoCell<Option<Vec<MyInt>>>>>() { return "[]main.MyInt" }
    if val.is::<Arc<GoCell<Option<Vec<String>>>>>() { return "[]string" }
    if val.is::<Arc<GoCell<Option<Vec<Vec<u8>>>>>>() { return "[][]uint8" }
    if val.is::<Arc<GoCell<Option<Vec<bool>>>>>() { return "[]bool" }
    if val.is::<Arc<GoCell<Option<Vec<f32>>>>>() { return "[]float32" }
    if val.is::<Arc<GoCell<Option<Vec<f64>>>>>() { return "[]float64" }
    if val.is::<Arc<GoCell<Option<Vec<i16>>>>>() { return "[]int16" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "*[]int" }
    if val.is::<Arc<GoCell<Option<Vec<u8>>>>>() { return "[]uint8" }
    if val.is::<Arc<GoCell<Option<[bool; 2]>>>>() { return "*[2]bool" }
    if val.is::<Bytes>() { return "main.Bytes" }
    if val.is::<Empty>() { return "main.Empty" }
    if val.is::<G__int>() { return "main.G[int]" }
    if val.is::<MyInt>() { return "main.MyInt" }
    if val.is::<MyStr>() { return "main.MyStr" }
    if val.is::<[[i64; 2]; 2]>() { return "[2][2]int" }
    if val.is::<[u32; 2]>() { return "[2]uint32" }
    if val.is::<[u8; 3]>() { return "[3]uint8" }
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

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(__v) = __value.downcast_ref::<MyInt>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<MyStr>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct1>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<G__string>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<S>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(__v) = __value.downcast_ref::<Empty>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<G__int>() {
        return Some(format!("{:#}", __v));
    }
    None
}

// The elements of value, boxed, when it is an array of basic values.
fn go_format_elements(__value: &(dyn Any + Send + Sync)) -> Option<Vec<Box<dyn Any + Send + Sync>>> {
    if let Some(__v) = __value.downcast_ref::<[u32; 2]>() {
        return Some(__v.iter().map(|__e| Box::new(__e.clone()) as Box<dyn Any + Send + Sync>).collect());
    }
    if let Some(__v) = __value.downcast_ref::<[u8; 3]>() {
        return Some(__v.iter().map(|__e| Box::new(__e.clone()) as Box<dyn Any + Send + Sync>).collect());
    }
    None
}

// A nil interface value passed to a format known only at run time. The
// arguments are boxes, which cannot be nil themselves.
#[allow(dead_code)]
struct GoFormatNil;

#[allow(unused_imports)]
mod __go_runtime_format {
    use super::{format_any, __go_type_name, go_format_is_text, go_format_named_basic_value, go_format_fields_value, go_format_elements, GoFormatNil};
    use std::any::Any;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    #[allow(unused_imports)]
    use super::{GoSlice, Vec, GoCell};

// A verb with its flags, as fmt reads it from a format.
#[derive(Default, Clone, Copy)]
struct GoFormatSpec {
    plus: bool,
    minus: bool,
    sharp: bool,
    space: bool,
    zero: bool,
    width: Option<usize>,
    precision: Option<usize>,
}

// Pads text to the width of spec. A number passes the length of its sign so
// that zero padding goes between the sign and the digits.
fn go_format_pad(spec: &GoFormatSpec, text: String, sign_len: usize, zero_allowed: bool) -> String {
    let width = match spec.width {
        Some(width) => width,
        None => return text,
    };
    let len = text.chars().count();
    if len >= width {
        return text;
    }
    let fill = width - len;
    if spec.minus {
        return text + &" ".repeat(fill);
    }
    if spec.zero && zero_allowed {
        let (sign, digits) = text.split_at(sign_len);
        return format!("{}{}{}", sign, "0".repeat(fill), digits);
    }
    " ".repeat(fill) + &text
}

fn go_format_sign(spec: &GoFormatSpec, negative: bool) -> &'static str {
    if negative {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    }
}

// Whether strconv.IsPrint prints c as it is: a letter, mark, number,
// punctuation, symbol or the ASCII space. Rust's standard library has no
// table of Unicode categories, so this knows the control characters, the
// other spaces, the format characters in common use (the soft hyphen, the
// zero-width and direction marks, the byte order mark) and the private-use
// areas. It does not know which code points are unassigned.
fn go_format_is_print(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    if c.is_control() || c.is_whitespace() {
        return false;
    }
    !matches!(c as u32, 0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x8e2 | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0xe000..=0xf8ff | 0xe0001 | 0xe0020..=0xe007f | 0xf0000..=0xffffd | 0x100000..=0x10fffd)
}

// Writes text the way strconv.Quote writes the inside of a quoted string,
// with quote as the delimiter. ascii is the + flag: every character outside
// ASCII is written as an escape.
fn go_format_escape(out: &mut String, text: &str, quote: char, ascii: bool) {
    for c in text.chars() {
        match c {
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            '\\' => out.push_str("\\\\"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c == '\u{7f}' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if !go_format_is_print(c) || (ascii && !c.is_ascii()) => {
                if (c as u32) < 0x10000 {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                } else {
                    out.push_str(&format!("\\U{:08x}", c as u32));
                }
            }
            c => out.push(c),
        }
    }
}

fn go_format_quote(text: &str, quote: char, ascii: bool) -> String {
    let mut out = String::new();
    out.push(quote);
    go_format_escape(&mut out, text, quote, ascii);
    out.push(quote);
    out
}

fn go_format_integer(spec: &GoFormatSpec, verb: char, value: i128) -> Option<String> {
    let negative = value < 0;
    let magnitude = value.unsigned_abs();
    let mut digits = match verb {
        'd' | 'v' => magnitude.to_string(),
        'b' => format!("{:b}", magnitude),
        'o' | 'O' => format!("{:o}", magnitude),
        'x' => format!("{:x}", magnitude),
        'X' => format!("{:X}", magnitude),
        'c' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, c.to_string(), 0, true));
        }
        'q' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, go_format_quote(&c.to_string(), '\'', spec.plus), 0, true));
        }
        'U' => {
            // A precision above four asks for more digits.
            let digits = spec.precision.filter(|precision| *precision > 4).unwrap_or(4);
            let mut text = format!("U+{:0digits$X}", value as u64, digits = digits);
            if spec.sharp {
                if let Some(c) = u32::try_from(value).ok().and_then(char::from_u32).filter(|c| go_format_is_print(*c)) {
                    text.push_str(&format!(" '{}'", c));
                }
            }
            return Some(go_format_pad(spec, text, 0, false));
        }
        _ => return None,
    };
    let sign = go_format_sign(spec, negative);
    // A precision and zero padding both ask for a least number of digits.
    // The sign is counted in the width of zero padding; 0x, 0b and 0o are
    // not, they come on top.
    let least_digits = match spec.precision {
        // Zero with a precision of zero prints nothing but the padding.
        Some(0) if magnitude == 0 => return Some(go_format_pad(&GoFormatSpec { zero: false, ..*spec }, String::new(), 0, false)),
        Some(precision) => precision,
        None if spec.zero && !spec.minus => spec.width.unwrap_or(0).saturating_sub(sign.len()),
        None => 0,
    };
    if digits.len() < least_digits {
        digits = "0".repeat(least_digits - digits.len()) + &digits;
    }
    // The 0 that # puts before an octal number is only added to one that
    // does not start with a 0 already. %#O has it as well, after its 0o.
    let octal_zero = if spec.sharp && matches!(verb, 'o' | 'O') && !digits.starts_with('0') { "0" } else { "" };
    let prefix = match verb {
        'b' if spec.sharp => "0b",
        'O' => "0o",
        'x' if spec.sharp => "0x",
        'X' if spec.sharp => "0X",
        _ => "",
    };
    Some(go_format_pad(spec, format!("{}{}{}{}", sign, prefix, octal_zero, digits), 0, false))
}

// The digits of a float and the power of ten of the first one, from Rust's
// {:e} form, which rounds as strconv does.
fn go_format_float_digits(exponent_form: &str) -> (String, i32) {
    let (mantissa, exponent) = exponent_form.split_once('e').unwrap();
    let digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    (digits, exponent.parse().unwrap())
}

fn go_format_float_exponent(digits: &str, exponent: i32, upper: bool) -> String {
    let mut out = String::new();
    out.push_str(&digits[..1]);
    if digits.len() > 1 {
        out.push('.');
        out.push_str(&digits[1..]);
    }
    out.push(if upper { 'E' } else { 'e' });
    out.push(if exponent < 0 { '-' } else { '+' });
    out.push_str(&format!("{:02}", exponent.abs()));
    out
}

// Formats the magnitude of a float as strconv.FormatFloat does for 'e', 'f'
// and 'g'. shortest is the float printed with as few digits as identify it.
fn go_format_float_magnitude(verb: char, precision: Option<usize>, shortest: &str, with_precision: impl Fn(usize) -> String, fixed: impl Fn(usize) -> String) -> String {
    let upper = verb.is_ascii_uppercase();
    match verb.to_ascii_lowercase() {
        'e' => {
            let (digits, exponent) = go_format_float_digits(&with_precision(precision.unwrap_or(6)));
            go_format_float_exponent(&digits, exponent, upper)
        }
        'f' => fixed(precision.unwrap_or(6)),
        _ => {
            let (digits, exponent, exponent_limit) = match precision {
                None => {
                    let (digits, exponent) = go_format_float_digits(shortest);
                    (digits, exponent, 6)
                }
                Some(precision) => {
                    let precision = precision.max(1);
                    let (digits, exponent) = go_format_float_digits(&with_precision(precision - 1));
                    let digits = digits.trim_end_matches('0');
                    let digits = if digits.is_empty() { "0".to_string() } else { digits.to_string() };
                    let mut limit = precision as i32;
                    if limit > digits.len() as i32 && digits.len() as i32 >= exponent + 1 {
                        limit = digits.len() as i32;
                    }
                    (digits, exponent, limit)
                }
            };
            if exponent < -4 || exponent >= exponent_limit {
                return go_format_float_exponent(&digits, exponent, upper);
            }
            if exponent < 0 {
                return format!("0.{}{}", "0".repeat((-exponent - 1) as usize), digits);
            }
            let whole = (exponent + 1) as usize;
            if digits.len() <= whole {
                return format!("{}{}", digits, "0".repeat(whole - digits.len()));
            }
            format!("{}.{}", &digits[..whole], &digits[whole..])
        }
    }
}

fn go_format_float(spec: &GoFormatSpec, verb: char, value: f64, single: bool) -> Option<String> {
    // fmt also writes a float in binary (%b) and in hex (%x). Neither is
    // done here.
    if matches!(verb, 'b' | 'x' | 'X') {
        panic!("go2rust: %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if !matches!(verb, 'v' | 'e' | 'E' | 'f' | 'F' | 'g' | 'G') {
        return None;
    }
    if spec.sharp {
        panic!("go2rust: the # flag on %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if value.is_nan() {
        let sign = if spec.plus { "+" } else if spec.space { " " } else { "" };
        return Some(go_format_pad(spec, format!("{}NaN", sign), 0, false));
    }
    let negative = value.is_sign_negative();
    if value.is_infinite() {
        // +Inf keeps its sign, unless the space flag asks for a space there.
        let sign = if negative { "-" } else if spec.space && !spec.plus { " " } else { "+" };
        return Some(go_format_pad(spec, format!("{}Inf", sign), 0, false));
    }
    let magnitude = value.abs();
    // A float32 keeps the digits of the float32, not of the float64 it was
    // widened to.
    let narrow = magnitude as f32;
    let shortest = if single { format!("{:e}", narrow) } else { format!("{:e}", magnitude) };
    let with_precision = |precision: usize| if single { format!("{:.*e}", precision, narrow) } else { format!("{:.*e}", precision, magnitude) };
    let fixed = |precision: usize| if single { format!("{:.*}", precision, narrow) } else { format!("{:.*}", precision, magnitude) };
    let verb = if verb == 'v' { 'g' } else { verb };
    let digits = go_format_float_magnitude(verb, spec.precision, &shortest, with_precision, fixed);
    let sign = go_format_sign(spec, negative);
    Some(go_format_pad(spec, format!("{}{}", sign, digits), sign.len(), true))
}

// %x and %X of a string or a []byte: two digits for each byte. A precision
// counts bytes here, not characters.
fn go_format_hex(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> String {
    let bytes = match spec.precision {
        Some(precision) if precision < bytes.len() => &bytes[..precision],
        _ => bytes,
    };
    let prefix = if !spec.sharp { "" } else if verb == 'x' { "0x" } else { "0X" };
    let digits: Vec<String> = bytes.iter().map(|b| if verb == 'x' { format!("{:02x}", b) } else { format!("{:02X}", b) }).collect();
    let text = if spec.space {
        digits.iter().map(|d| format!("{}{}", prefix, d)).collect::<Vec<_>>().join(" ")
    } else if digits.is_empty() {
        String::new()
    } else {
        format!("{}{}", prefix, digits.concat())
    };
    go_format_pad(spec, text, 0, true)
}

fn go_format_string(spec: &GoFormatSpec, verb: char, text: &str) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, text.as_bytes()));
    }
    let truncated: String = match spec.precision {
        Some(precision) => text.chars().take(precision).collect(),
        None => text.to_string(),
    };
    let formatted = match verb {
        's' | 'v' => truncated,
        'q' => {
            // strconv.CanBackquote: no backquote, no ASCII control character
            // but tab, and no byte order mark.
            let raw = truncated.chars().all(|c| if c.is_ascii() { (c >= ' ' || c == '\t') && c != '\u{60}' && c != '\u{7f}' } else { c != '\u{feff}' });
            if spec.sharp && raw {
                format!("\u{60}{}\u{60}", truncated)
            } else {
                go_format_quote(&truncated, '"', spec.plus)
            }
        }
        _ => return None,
    };
    Some(go_format_pad(spec, formatted, 0, true))
}

// A []byte prints as text for the verbs that print a string.
fn go_format_bytes(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, bytes));
    }
    if !matches!(verb, 's' | 'q') {
        return None;
    }
    // A precision counts characters, and a byte that is not UTF-8 counts as
    // one. It is applied first: what is cut off has no say in how the rest
    // is written.
    let mut kept = bytes.len();
    if let Some(precision) = spec.precision {
        let (mut count, mut end) = (0, 0);
        'chunks: for chunk in bytes.utf8_chunks() {
            for c in chunk.valid().chars() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += c.len_utf8();
            }
            for _ in chunk.invalid() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += 1;
            }
        }
        kept = end;
    }
    let bytes = &bytes[..kept];
    let spec = &GoFormatSpec { precision: None, ..*spec };
    match std::str::from_utf8(bytes) {
        Ok(text) => go_format_string(spec, verb, text),
        // %q writes a byte that is not UTF-8 as an escape.
        Err(_) if verb == 'q' => {
            let mut quoted = String::from("\"");
            for chunk in bytes.utf8_chunks() {
                go_format_escape(&mut quoted, chunk.valid(), '"', spec.plus);
                for byte in chunk.invalid() {
                    quoted.push_str(&format!("\\x{:02x}", byte));
                }
            }
            quoted.push('"');
            Some(go_format_pad(spec, quoted, 0, true))
        }
        // %s would have to write the byte as it is, and the result is a Rust
        // String, which cannot hold it.
        Err(_) => panic!("go2rust: %s of a []byte that is not UTF-8 is not supported in a format that is only known at run time"),
    }
}

// Formats one argument for one verb. None means the verb does not apply to
// the argument's type, which fmt reports in the output.
fn go_format_argument(spec: &GoFormatSpec, verb: char, value: &(dyn Any + Send + Sync)) -> Option<String> {
    if verb == 'T' {
        return Some(go_format_pad(spec, __go_type_name(value).to_string(), 0, true));
    }
    if verb == 'p' {
        panic!("go2rust: %p is not supported in a format that is only known at run time");
    }
    // %+v and %#v ask for field names and Go syntax. A number or a bool has
    // neither, so it prints as %v prints it, with two exceptions for %#v: an
    // unsigned integer is written in hex and a string in quotes.
    let (plus_v, sharp_v) = (verb == 'v' && spec.plus, verb == 'v' && spec.sharp);
    let basic = GoFormatSpec { plus: spec.plus && !plus_v, sharp: spec.sharp && !sharp_v, ..*spec };
    macro_rules! signed {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    signed!(i8, i16, i32, i64, isize);
    // A rune taken from a range over a string can be a Rust char; it is a
    // Go rune, an int32.
    if let Some(v) = value.downcast_ref::<char>() {
        return go_format_integer(&basic, verb, *v as i128);
    }
    macro_rules! unsigned {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                if sharp_v {
                    return go_format_integer(&GoFormatSpec { sharp: true, ..basic }, 'x', *v as i128);
                }
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    unsigned!(u8, u16, u32, u64, usize);
    if let Some(v) = value.downcast_ref::<f64>() {
        return go_format_float(&basic, verb, *v, false);
    }
    if let Some(v) = value.downcast_ref::<f32>() {
        return go_format_float(&basic, verb, *v as f64, true);
    }
    if let Some(v) = value.downcast_ref::<bool>() {
        return if matches!(verb, 't' | 'v') { Some(go_format_pad(&basic, v.to_string(), 0, true)) } else { None };
    }
    let string_verb = if sharp_v { 'q' } else { verb };
    if let Some(v) = value.downcast_ref::<String>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<&str>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
        let guard = v.lock().unwrap();
        let bytes: &[u8] = guard.as_deref().unwrap_or(&[]);
        if let Some(text) = go_format_bytes(spec, verb, bytes) {
            return Some(text);
        }
        // Any other verb is applied to each byte, between brackets. A verb
        // that does not fit a number is reported for each byte. %#v writes
        // the slice as Go source, which is not done here.
        if !sharp_v {
            let items: Vec<String> = bytes.iter().map(|byte| go_format_integer(&basic, verb, *byte as i128).unwrap_or_else(|| format!("%!{}(uint8={})", verb, go_format_integer(&basic, 'd', *byte as i128).unwrap_or_default()))).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A slice of strings, numbers or bools: the verb, with its width and
    // flags, is applied to each element, between brackets, as fmt does
    // (%q of []string is ["a" "b"]). An element the verb does not fit is
    // reported in its place. A plain %v is left to Println's form below.
    let plain_v = verb == 'v' && spec.width.is_none() && spec.precision.is_none() && !spec.plus && !spec.sharp && !spec.space;
    macro_rules! basic_slice {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<$t>>>>>() {
                if !plain_v && !sharp_v {
                    let guard = v.lock().unwrap();
                    let items: Vec<String> = guard.as_ref().map(|values| values.iter().map(|item| {
                        let item: &(dyn Any + Send + Sync) = item;
                        go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
                    }).collect()).unwrap_or_default();
                    return Some(format!("[{}]", items.join(" ")));
                }
            })*
        };
    }
    basic_slice!(String, i64, i32, i16, i8, u64, u32, u16, f64, f32, bool);
    // An array of them the same way. An array of bytes is the text or the
    // hex of those bytes for %s, %q, %x and %X, as a []byte is.
    if !plain_v && !sharp_v {
        if let Some(items) = go_format_elements(value) {
            let bytes: Option<Vec<u8>> = items.iter().map(|item| item.downcast_ref::<u8>().copied()).collect();
            if let Some(bytes) = bytes.filter(|bytes| !bytes.is_empty()) {
                if let Some(text) = go_format_bytes(spec, verb, &bytes) {
                    return Some(text);
                }
            }
            let items: Vec<String> = items.iter().map(|item| {
                let item: &(dyn Any + Send + Sync) = item.as_ref();
                go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
            }).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A value with a String or an Error method is the text that method
    // returns, for the verbs that print a string.
    if go_format_is_text(value) && !sharp_v && matches!(verb, 'v' | 's' | 'q' | 'x' | 'X') {
        return go_format_string(&basic, verb, &format_any(value));
    }
    if let Some(inner) = go_format_named_basic_value(value) {
        return go_format_argument(spec, verb, inner.as_ref());
    }
    // Any other value prints as Println prints it, for a plain %v. fmt
    // applies a width, a precision, a flag or another verb to each field or
    // element, which is not done here. nil is one text.
    if plus_v && spec.width.is_none() && spec.precision.is_none() && !spec.space {
        if let Some(text) = go_format_fields_value(value) {
            return Some(text);
        }
    }
    if verb == 'v' && !plus_v && !sharp_v {
        let text = format_any(value);
        if text == "<nil>" {
            return Some(go_format_pad(spec, text, 0, true));
        }
        if spec.width.is_none() && spec.precision.is_none() && !spec.space {
            return Some(text);
        }
    }
    panic!("go2rust: %{}{}{} of a {} is not supported in a format that is only known at run time", if spec.plus { "+" } else { "" }, if spec.sharp { "#" } else { "" }, verb, __go_type_name(value));
}

// The number after % or after the dot: digits, or * for the next argument.
// Ok(None) is no number. Err is a * whose argument is not a usable integer.
fn go_format_number(chars: &mut std::iter::Peekable<std::str::Chars>, args: &[Box<dyn Any + Send + Sync>], next: &mut usize) -> Result<Option<i64>, ()> {
    if chars.peek() == Some(&'*') {
        chars.next();
        let arg: &(dyn Any + Send + Sync) = match args.get(*next) {
            Some(arg) => arg.as_ref(),
            None => return Err(()),
        };
        *next += 1;
        // fmt takes any integer type here, a defined one too, as the
        // integer inside its newtype.
        let __named_basic = go_format_named_basic_value(arg);
        let arg: &(dyn Any + Send + Sync) = match __named_basic.as_ref() {
            Some(__inner) => __inner.as_ref(),
            None => arg,
        };
        let mut value: Option<i128> = None;
        macro_rules! integer {
            ($($t:ty),*) => {
                $(if let Some(v) = arg.downcast_ref::<$t>() {
                    value = Some(*v as i128);
                })*
            };
        }
        integer!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
        return match value {
            Some(value) if value.abs() <= 1_000_000 => Ok(Some(value as i64)),
            _ => Err(()),
        };
    }
    let mut value: Option<i64> = None;
    while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
        value = Some(value.unwrap_or(0).saturating_mul(10).saturating_add(digit as i64));
        chars.next();
    }
    Ok(value.filter(|value| *value <= 1_000_000))
}

// Whether value is of a type that go_format_argument formats itself.
fn go_format_is_basic(value: &(dyn Any + Send + Sync)) -> bool {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, bool, String, &str, Arc<GoCell<Option<Vec<u8>>>>)
}

// A nil interface value: the nil literal, or a nil interface value boxed as
// the program boxes one.
fn go_format_is_nil(value: &(dyn Any + Send + Sync)) -> bool {
    value.is::<GoFormatNil>()
}

// An argument as fmt names it when it does not fit the format: type=value.
// The value is written as %v writes it, with the width, the precision and
// the flags of the verb that did not fit.
fn go_format_typed_value(spec: &GoFormatSpec, value: &(dyn Any + Send + Sync)) -> String {
    if go_format_is_nil(value) {
        return "<nil>".to_string();
    }
    let text = go_format_argument(spec, go_format_plain_verb(value), value).unwrap_or_default();
    format!("{}={}", __go_type_name(value), text)
}

// The verb that writes value as %v does and leaves the flags as they are.
// %v itself would read + and # as %+v and %#v.
fn go_format_plain_verb(value: &(dyn Any + Send + Sync)) -> char {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    if is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize) {
        'd'
    } else if is_one_of!(f32, f64) {
        'g'
    } else if value.is::<bool>() {
        't'
    } else if is_one_of!(String, &str) {
        's'
    } else {
        'v'
    }
}

// fmt.Sprintf for a format that is only known when the program runs. A
// format written as a literal is expanded when the program is translated and
// does not come here. wraps is true for fmt.Errorf, where %w prints as %v.
pub(super) fn go_sprintf(format: &str, args: &[Box<dyn Any + Send + Sync>], wraps: bool) -> String {
    let mut out = String::new();
    let mut next = 0;
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = GoFormatSpec::default();
        loop {
            match chars.peek() {
                Some('+') => spec.plus = true,
                Some('-') => spec.minus = true,
                Some('#') => spec.sharp = true,
                Some(' ') => spec.space = true,
                Some('0') => spec.zero = true,
                _ => break,
            }
            chars.next();
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        match go_format_number(&mut chars, args, &mut next) {
            // A negative width from an argument means left alignment.
            Ok(Some(width)) if width < 0 => {
                spec.minus = true;
                spec.width = Some((-width) as usize);
            }
            Ok(width) => spec.width = width.map(|width| width as usize),
            Err(()) => out.push_str("%!(BADWIDTH)"),
        }
        if chars.peek() == Some(&'.') {
            chars.next();
            match go_format_number(&mut chars, args, &mut next) {
                Ok(Some(precision)) if precision < 0 => out.push_str("%!(BADPREC)"),
                Ok(precision) => spec.precision = Some(precision.unwrap_or(0) as usize),
                Err(()) => out.push_str("%!(BADPREC)"),
            }
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        let verb = match chars.next() {
            Some(verb) => verb,
            None => {
                out.push_str("%!(NOVERB)");
                break;
            }
        };
        if verb == '%' {
            out.push('%');
            continue;
        }
        let arg = match args.get(next) {
            Some(arg) => arg,
            None => {
                out.push_str(&format!("%!{}(MISSING)", verb));
                continue;
            }
        };
        next += 1;
        // In fmt.Errorf %w prints an error as %v does. A number, a string, a
        // bool or a []byte is not an error, and fmt reports the verb: once
        // for a scalar, and for each byte of a []byte.
        // A nil interface value prints <nil> for %v and %T, and fmt reports
        // any other verb.
        if go_format_is_nil(arg.as_ref()) {
            if matches!(verb, 'v' | 'T') {
                out.push_str(&go_format_pad(&spec, "<nil>".to_string(), 0, true));
            } else {
                out.push_str(&format!("%!{}(<nil>)", verb));
            }
            continue;
        }
        let verb = if verb == 'w' && wraps && !go_format_is_basic(arg.as_ref()) { 'v' } else { verb };
        match go_format_argument(&spec, verb, arg.as_ref()) {
            Some(text) => out.push_str(&text),
            None => out.push_str(&format!("%!{}({})", verb, go_format_typed_value(&spec, arg.as_ref()))),
        }
    }
    if next < args.len() {
        let extra: Vec<String> = args[next..].iter().map(|arg| go_format_typed_value(&GoFormatSpec::default(), arg.as_ref())).collect();
        out.push_str(&format!("%!(EXTRA {})", extra.join(", ")));
    }
    out
}
}
use __go_runtime_format::go_sprintf;

fn go_format_hex_bytes(data: &[u8], upper: bool) -> String {
    let table = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut out = String::with_capacity(data.len() * 2);
    for b in data {
        out.push(table[(b >> 4) as usize] as char);
        out.push(table[(b & 0x0f) as usize] as char);
    }
    out
}

#[derive(Debug)]
pub struct MyInt(pub Arc<GoCell<Option<i64>>>);

impl Clone for MyInt {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        MyInt(Arc::new(GoCell::new(__value)))
    }
}

impl Default for MyInt {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for MyInt {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for MyInt {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for MyInt {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for MyInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for MyInt {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<MyInt> for i64 {
    fn eq(&self, other: &MyInt) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<MyInt> for i64 {
    fn partial_cmp(&self, other: &MyInt) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for MyInt {
    type Output = MyInt;
    fn add(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for MyInt {
    type Output = MyInt;
    fn add(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<MyInt> for i64 {
    type Output = MyInt;
    fn add(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for MyInt {
    type Output = MyInt;
    fn sub(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for MyInt {
    type Output = MyInt;
    fn sub(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<MyInt> for i64 {
    type Output = MyInt;
    fn sub(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for MyInt {
    type Output = MyInt;
    fn mul(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for MyInt {
    type Output = MyInt;
    fn mul(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<MyInt> for i64 {
    type Output = MyInt;
    fn mul(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for MyInt {
    type Output = MyInt;
    fn div(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for MyInt {
    type Output = MyInt;
    fn div(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<MyInt> for i64 {
    type Output = MyInt;
    fn div(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for MyInt {
    type Output = MyInt;
    fn neg(self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for MyInt {
    type Output = MyInt;
    fn rem(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for MyInt {
    type Output = MyInt;
    fn rem(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<MyInt> for i64 {
    type Output = MyInt;
    fn rem(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for MyInt {
    type Output = MyInt;
    fn bitand(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for MyInt {
    type Output = MyInt;
    fn bitand(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<MyInt> for i64 {
    type Output = MyInt;
    fn bitand(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for MyInt {
    type Output = MyInt;
    fn bitor(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for MyInt {
    type Output = MyInt;
    fn bitor(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<MyInt> for i64 {
    type Output = MyInt;
    fn bitor(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for MyInt {
    type Output = MyInt;
    fn bitxor(self, other: Self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for MyInt {
    type Output = MyInt;
    fn bitxor(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<MyInt> for i64 {
    type Output = MyInt;
    fn bitxor(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for MyInt {
    type Output = MyInt;
    fn not(self) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for MyInt {
    type Output = MyInt;
    fn shl(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for MyInt {
    type Output = MyInt;
    fn shl(self, other: i32) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for MyInt {
    type Output = MyInt;
    fn shl(self, other: i8) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for MyInt {
    type Output = MyInt;
    fn shl(self, other: i16) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for MyInt {
    type Output = MyInt;
    fn shl(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for MyInt {
    type Output = MyInt;
    fn shl(self, other: u32) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for MyInt {
    type Output = MyInt;
    fn shl(self, other: u8) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for MyInt {
    type Output = MyInt;
    fn shl(self, other: u16) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for MyInt {
    type Output = MyInt;
    fn shl(self, other: u64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for MyInt {
    type Output = MyInt;
    fn shl(self, other: usize) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for MyInt {
    type Output = MyInt;
    fn shr(self, other: MyInt) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for MyInt {
    type Output = MyInt;
    fn shr(self, other: i32) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for MyInt {
    type Output = MyInt;
    fn shr(self, other: i8) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for MyInt {
    type Output = MyInt;
    fn shr(self, other: i16) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for MyInt {
    type Output = MyInt;
    fn shr(self, other: i64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for MyInt {
    type Output = MyInt;
    fn shr(self, other: u32) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for MyInt {
    type Output = MyInt;
    fn shr(self, other: u8) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for MyInt {
    type Output = MyInt;
    fn shr(self, other: u16) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for MyInt {
    type Output = MyInt;
    fn shr(self, other: u64) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for MyInt {
    type Output = MyInt;
    fn shr(self, other: usize) -> MyInt {
        MyInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for MyInt {}

impl Ord for MyInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct MyStr(pub Arc<GoCell<Option<String>>>);

impl Clone for MyStr {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        MyStr(Arc::new(GoCell::new(__value)))
    }
}

impl Default for MyStr {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for MyStr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for MyStr {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for MyStr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for MyStr {}

impl Ord for MyStr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for MyStr {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for MyStr {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for MyStr {
    type Output = MyStr;
    fn add(self, other: Self) -> MyStr {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        MyStr(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for MyStr {
    type Output = MyStr;
    fn add(self, other: String) -> MyStr {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        MyStr(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for MyStr {
    type Output = MyStr;
    fn add(self, other: &str) -> MyStr {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        MyStr(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug)]
pub struct B(pub Arc<GoCell<Option<u8>>>);

impl Clone for B {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        B(Arc::new(GoCell::new(__value)))
    }
}

impl Default for B {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for B {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for B {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for B {
    fn eq(&self, other: &u8) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for B {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for B {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<B> for u8 {
    fn eq(&self, other: &B) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<B> for u8 {
    fn partial_cmp(&self, other: &B) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for B {
    type Output = B;
    fn add(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for B {
    type Output = B;
    fn add(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<B> for u8 {
    type Output = B;
    fn add(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for B {
    type Output = B;
    fn sub(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for B {
    type Output = B;
    fn sub(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<B> for u8 {
    type Output = B;
    fn sub(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for B {
    type Output = B;
    fn mul(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for B {
    type Output = B;
    fn mul(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<B> for u8 {
    type Output = B;
    fn mul(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for B {
    type Output = B;
    fn div(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for B {
    type Output = B;
    fn div(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<B> for u8 {
    type Output = B;
    fn div(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for B {
    type Output = B;
    fn rem(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for B {
    type Output = B;
    fn rem(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<B> for u8 {
    type Output = B;
    fn rem(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for B {
    type Output = B;
    fn bitand(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for B {
    type Output = B;
    fn bitand(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<B> for u8 {
    type Output = B;
    fn bitand(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for B {
    type Output = B;
    fn bitor(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for B {
    type Output = B;
    fn bitor(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<B> for u8 {
    type Output = B;
    fn bitor(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for B {
    type Output = B;
    fn bitxor(self, other: Self) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for B {
    type Output = B;
    fn bitxor(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<B> for u8 {
    type Output = B;
    fn bitxor(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for B {
    type Output = B;
    fn not(self) -> B {
        B(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for B {
    type Output = B;
    fn shl(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for B {
    type Output = B;
    fn shl(self, other: i32) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for B {
    type Output = B;
    fn shl(self, other: i8) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for B {
    type Output = B;
    fn shl(self, other: i16) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for B {
    type Output = B;
    fn shl(self, other: i64) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for B {
    type Output = B;
    fn shl(self, other: u32) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for B {
    type Output = B;
    fn shl(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for B {
    type Output = B;
    fn shl(self, other: u16) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for B {
    type Output = B;
    fn shl(self, other: u64) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for B {
    type Output = B;
    fn shl(self, other: usize) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for B {
    type Output = B;
    fn shr(self, other: B) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for B {
    type Output = B;
    fn shr(self, other: i32) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for B {
    type Output = B;
    fn shr(self, other: i8) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for B {
    type Output = B;
    fn shr(self, other: i16) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for B {
    type Output = B;
    fn shr(self, other: i64) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for B {
    type Output = B;
    fn shr(self, other: u32) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for B {
    type Output = B;
    fn shr(self, other: u8) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for B {
    type Output = B;
    fn shr(self, other: u16) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for B {
    type Output = B;
    fn shr(self, other: u64) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for B {
    type Output = B;
    fn shr(self, other: usize) -> B {
        B(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for B {}

impl Ord for B {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct MyFloat(pub Arc<GoCell<Option<f32>>>);

impl Clone for MyFloat {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        MyFloat(Arc::new(GoCell::new(__value)))
    }
}

impl Default for MyFloat {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for MyFloat {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, true))
    }
}

impl PartialEq for MyFloat {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f32> for MyFloat {
    fn eq(&self, other: &f32) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for MyFloat {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f32> for MyFloat {
    fn partial_cmp(&self, other: &f32) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<MyFloat> for f32 {
    fn eq(&self, other: &MyFloat) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<MyFloat> for f32 {
    fn partial_cmp(&self, other: &MyFloat) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for MyFloat {
    type Output = MyFloat;
    fn add(self, other: Self) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f32> for MyFloat {
    type Output = MyFloat;
    fn add(self, other: f32) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<MyFloat> for f32 {
    type Output = MyFloat;
    fn add(self, other: MyFloat) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for MyFloat {
    type Output = MyFloat;
    fn sub(self, other: Self) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f32> for MyFloat {
    type Output = MyFloat;
    fn sub(self, other: f32) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<MyFloat> for f32 {
    type Output = MyFloat;
    fn sub(self, other: MyFloat) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for MyFloat {
    type Output = MyFloat;
    fn mul(self, other: Self) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f32> for MyFloat {
    type Output = MyFloat;
    fn mul(self, other: f32) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<MyFloat> for f32 {
    type Output = MyFloat;
    fn mul(self, other: MyFloat) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for MyFloat {
    type Output = MyFloat;
    fn div(self, other: Self) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f32> for MyFloat {
    type Output = MyFloat;
    fn div(self, other: f32) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<MyFloat> for f32 {
    type Output = MyFloat;
    fn div(self, other: MyFloat) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for MyFloat {
    type Output = MyFloat;
    fn neg(self) -> MyFloat {
        MyFloat(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug, Clone)]
pub struct Inner {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<Vec<String>>>>,
}

impl Inner {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for Inner {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", format_slice(&self.b)));
        if __go_plus {
            return write!(f, "{{A:{} B:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Embedded {
    pub z: Arc<GoCell<Option<u16>>>,
}

impl Embedded {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.z.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            z: __go_clone_0_0,
        }
    }
}


impl Default for Embedded {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            z: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Embedded {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.z.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.z.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Z:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct S {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<String>>>,
    pub c: Arc<GoCell<Option<bool>>>,
    pub d: Arc<GoCell<Option<f64>>>,
    pub e: Arc<GoCell<Option<Vec<i8>>>>,
    pub f: Arc<GoCell<Option<Inner>>>,
    pub embedded: Arc<GoCell<Option<Embedded>>>,
    pub __blank_7_0: Arc<GoCell<Option<i32>>>,
}

impl S {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.c.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.d.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = { let __guard = self.e.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_5_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_6_0 = { let __guard = self.embedded.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_7_0 = { let __guard = self.__blank_7_0.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
            c: __go_clone_2_0,
            d: __go_clone_3_0,
            e: __go_clone_4_0,
            f: __go_clone_5_0,
            embedded: __go_clone_6_0,
            __blank_7_0: __go_clone_7_0,
        }
    }
}


impl Default for S {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(false)));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0.0)));
        let __go_default_4_0 = Arc::new(GoCell::new(None));
        let __go_default_5_0 = Arc::new(GoCell::new(Some(Inner::default())));
        let __go_default_6_0 = Arc::new(GoCell::new(Some(Embedded::default())));
        let __go_default_7_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
            c: __go_default_2_0,
            d: __go_default_3_0,
            e: __go_default_4_0,
            f: __go_default_5_0,
            embedded: __go_default_6_0,
            __blank_7_0: __go_default_7_0,
        }
    }
}

impl std::fmt::Display for S {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.c.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.c.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_3 = go_float_string(((*self.d.lock().unwrap().as_ref().unwrap())) as f64, false);
        let __go_fmt_4 = go_format_plus(__go_plus, || format!("{}", format_slice(&self.e)));
        let __go_fmt_5 = if __go_plus { format!("{:#}", (*self.f.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.f.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_6 = if __go_plus { format!("{:#}", (*self.embedded.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.embedded.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_7 = if __go_plus { format!("{:#}", (*self.__blank_7_0.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.__blank_7_0.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{A:{} B:{} C:{} D:{} e:{} F:{} Embedded:{} _:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5, __go_fmt_6, __go_fmt_7);
        }
        write!(f, "{{{} {} {} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5, __go_fmt_6, __go_fmt_7)
    }
}


#[derive(Debug, Clone)]
pub struct K {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<String>>>,
}

impl K {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for K {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for K {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{A:{} B:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for K {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for K {}

impl PartialOrd for K {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for K {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone, Default)]
pub struct Empty {
}

impl Empty {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for Empty {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


#[derive(Debug, Clone)]
pub struct G__int {
    pub v: Arc<GoCell<Option<i64>>>,
    pub w: Arc<GoCell<Option<Vec<i64>>>>,
}

impl G__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.w.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
            w: __go_clone_1_0,
        }
    }
}


impl Default for G__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            v: __go_default_0_0,
            w: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for G__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.v.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.v.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", format_slice(&self.w)));
        if __go_plus {
            return write!(f, "{{V:{} W:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct G__string {
    pub v: Arc<GoCell<Option<String>>>,
    pub w: Arc<GoCell<Option<Vec<String>>>>,
}

impl G__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.w.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
            w: __go_clone_1_0,
        }
    }
}


impl Default for G__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            v: __go_default_0_0,
            w: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for G__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.v.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.v.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = go_format_plus(__go_plus, || format!("{}", format_slice(&self.w)));
        if __go_plus {
            return write!(f, "{{V:{} W:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct Bytes(pub Arc<GoCell<Option<Vec<u8>>>>);

impl Display for Bytes {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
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

pub(crate) static v0: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i8>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i16>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v2: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v3: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v4: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v5: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v6: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v7: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v8: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v9: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v10: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v11: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u8>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v12: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u8>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v13: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u16>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v14: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v15: std::sync::LazyLock<std::sync::Arc<GoCell<Option<u64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v16: std::sync::LazyLock<std::sync::Arc<GoCell<Option<usize>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v17: std::sync::LazyLock<std::sync::Arc<GoCell<Option<MyInt>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v18: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v19: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v20: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v21: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v22: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v23: std::sync::LazyLock<std::sync::Arc<GoCell<Option<MyStr>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v24: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v25: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v26: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v27: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[MyStr; 2]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v28: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v29: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v30: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v31: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[u8; 3]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v32: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<B>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v33: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Bytes>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v34: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Vec<u8>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v35: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i16>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v36: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[u32; 2]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v37: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<bool>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v38: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<MyInt>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v39: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v40: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v41: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v42: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v43: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v44: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v45: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v46: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v47: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v48: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v49: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v50: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v51: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v52: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v53: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v54: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v55: std::sync::LazyLock<std::sync::Arc<GoCell<Option<f32>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v56: std::sync::LazyLock<std::sync::Arc<GoCell<Option<MyFloat>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v57: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<f64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v58: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<f32>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v59: std::sync::LazyLock<std::sync::Arc<GoCell<Option<S>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v60: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<S>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v61: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<S>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v62: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Empty>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v63: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<Empty>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v64: std::sync::LazyLock<std::sync::Arc<GoCell<Option<AnonymousStruct1>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v65: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<K>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v66: std::sync::LazyLock<std::sync::Arc<GoCell<Option<G__int>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v67: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<G__string>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v68: std::sync::LazyLock<std::sync::Arc<GoCell<Option<[[i64; 2]; 2]>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v69: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<Vec<i64>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v70: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<[bool; 2]>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v71: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<Vec<i64>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v72: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v73: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i64, Arc<GoCell<Option<String>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v74: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i64, Arc<GoCell<Option<String>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v75: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<u64, Arc<GoCell<Option<i8>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v76: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<bool, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v77: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<GoFloatKey<f64>, Arc<GoCell<Option<bool>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v78: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<[i8; 2], Arc<GoCell<Option<String>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v79: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<K, Arc<GoCell<Option<Inner>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v80: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<MyStr, Arc<GoCell<Option<Vec<i64>>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v81: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<bool>>>>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v82: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static v83: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i8, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v84: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i32, Arc<GoCell<Option<i32>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static v85: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<GoFloatKey<f32>, Arc<GoCell<Option<String>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);


fn __go_init_globals() {
    *v0.lock().unwrap() = Some(0);
    *v1.lock().unwrap() = Some(0);
    *v2.lock().unwrap() = Some(0);
    *v3.lock().unwrap() = Some(0);
    *v4.lock().unwrap() = Some(0);
    *v5.lock().unwrap() = Some(0);
    *v6.lock().unwrap() = Some(0);
    *v7.lock().unwrap() = Some(0);
    *v8.lock().unwrap() = Some(0);
    *v9.lock().unwrap() = Some(0);
    *v10.lock().unwrap() = Some(0);
    *v11.lock().unwrap() = Some(0);
    *v12.lock().unwrap() = Some(0);
    *v13.lock().unwrap() = Some(0);
    *v14.lock().unwrap() = Some(0);
    *v15.lock().unwrap() = Some(0);
    *v16.lock().unwrap() = Some(0);
    *v17.lock().unwrap() = Some(MyInt(Arc::new(GoCell::new(Some(0)))));
    *v18.lock().unwrap() = Some(false);
    *v19.lock().unwrap() = Some(false);
    *v20.lock().unwrap() = Some(String::new());
    *v21.lock().unwrap() = Some(String::new());
    *v22.lock().unwrap() = Some(String::new());
    *v23.lock().unwrap() = Some(MyStr(Arc::new(GoCell::new(Some(String::new())))));
    *v24.lock().unwrap() = Some(String::new());
    *v25.lock().unwrap() = Some(Vec::nil());
    *v26.lock().unwrap() = Some(Vec::nil());
    *v27.lock().unwrap() = Some(std::array::from_fn::<_, 2, _>(|_| MyStr(Arc::new(GoCell::new(Some(String::new()))))));
    *v28.lock().unwrap() = Some(Vec::nil());
    *v29.lock().unwrap() = Some(Vec::nil());
    *v30.lock().unwrap() = Some(Vec::nil());
    *v31.lock().unwrap() = Some(std::array::from_fn::<_, 3, _>(|_| 0));
    *v32.lock().unwrap() = Some(Vec::nil());
    *v33.lock().unwrap() = Some(Default::default());
    *v34.lock().unwrap() = Some(Vec::nil());
    *v35.lock().unwrap() = Some(Vec::nil());
    *v36.lock().unwrap() = Some(std::array::from_fn::<_, 2, _>(|_| 0));
    *v37.lock().unwrap() = Some(Vec::nil());
    *v38.lock().unwrap() = Some(Vec::nil());
    *v39.lock().unwrap() = Some(0.0);
    *v40.lock().unwrap() = Some(0.0);
    *v41.lock().unwrap() = Some(0.0);
    *v42.lock().unwrap() = Some(0.0);
    *v43.lock().unwrap() = Some(0.0);
    *v44.lock().unwrap() = Some(0.0);
    *v45.lock().unwrap() = Some(0.0);
    *v46.lock().unwrap() = Some(0.0);
    *v47.lock().unwrap() = Some(0.0);
    *v48.lock().unwrap() = Some(0.0);
    *v49.lock().unwrap() = Some(0.0);
    *v50.lock().unwrap() = Some(0.0);
    *v51.lock().unwrap() = Some(0.0);
    *v52.lock().unwrap() = Some(0.0);
    *v53.lock().unwrap() = Some(0.0);
    *v54.lock().unwrap() = Some(0.0);
    *v55.lock().unwrap() = Some(0.0);
    *v56.lock().unwrap() = Some(MyFloat(Arc::new(GoCell::new(Some(0.0)))));
    *v57.lock().unwrap() = Some(Vec::nil());
    *v58.lock().unwrap() = Some(Vec::nil());
    *v59.lock().unwrap() = Some(Default::default());
    *v60.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v61.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v62.lock().unwrap() = Some(Default::default());
    *v63.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v64.lock().unwrap() = Some(Default::default());
    *v65.lock().unwrap() = Some(Vec::nil());
    *v66.lock().unwrap() = Some(Default::default());
    *v67.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v68.lock().unwrap() = Some(std::array::from_fn::<_, 2, _>(|_| std::array::from_fn::<_, 2, _>(|_| 0)));
    *v69.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v70.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v71.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v72.lock().unwrap() = None;
    *v73.lock().unwrap() = None;
    *v74.lock().unwrap() = None;
    *v75.lock().unwrap() = None;
    *v76.lock().unwrap() = None;
    *v77.lock().unwrap() = None;
    *v78.lock().unwrap() = None;
    *v79.lock().unwrap() = None;
    *v80.lock().unwrap() = None;
    *v81.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v82.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *v83.lock().unwrap() = None;
    *v84.lock().unwrap() = None;
    *v85.lock().unwrap() = None;
    *v0.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(-(128) as i8))).lock().unwrap().as_ref().unwrap()) as i8);
    *v1.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(32767 as i16))).lock().unwrap().as_ref().unwrap()) as i16);
    *v2.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(-(1) as i32))).lock().unwrap().as_ref().unwrap()) as i32);
    *v3.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(1234567 as i32))).lock().unwrap().as_ref().unwrap()) as i32);
    *v4.lock().unwrap() = Some(0);
    *v5.lock().unwrap() = Some(-42);
    *v6.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(65 as i32))).lock().unwrap().as_ref().unwrap()) as i32);
    *v7.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(0x1F600 as i32))).lock().unwrap().as_ref().unwrap()) as i32);
    *v8.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(0x110000 as i32))).lock().unwrap().as_ref().unwrap()) as i32);
    *v9.lock().unwrap() = Some(55296);
    *v10.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(-(9223372036854775808) as i64))).lock().unwrap().as_ref().unwrap()) as i64);
    *v11.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(200 as u8))).lock().unwrap().as_ref().unwrap()) as u8);
    *v12.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(0 as u8))).lock().unwrap().as_ref().unwrap()) as u8);
    *v13.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(65535 as u16))).lock().unwrap().as_ref().unwrap()) as u16);
    *v14.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(4294967295 as u32))).lock().unwrap().as_ref().unwrap()) as u32);
    *v15.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(18446744073709551615 as u64))).lock().unwrap().as_ref().unwrap()) as u64);
    *v16.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(4096 as usize))).lock().unwrap().as_ref().unwrap()) as usize);
    *v17.lock().unwrap() = Some(MyInt(Arc::new(GoCell::new(Some(7 as i64 as i64)))));
    *v18.lock().unwrap() = Some(true);
    *v19.lock().unwrap() = Some(false);
    *v20.lock().unwrap() = Some("".to_string());
    *v21.lock().unwrap() = Some("h\u{e9}llo, \u{4e16}\u{754c}".to_string());
    *v22.lock().unwrap() = Some(String::from_utf8_lossy(&[0xffu8, 0xfeu8, 0x61u8, 0xe2u8, 0x82u8]).into_owned().to_string());
    *v23.lock().unwrap() = Some(MyStr(Arc::new(GoCell::new(Some("\u{65e5}\u{672c}".to_string())))));
    *v24.lock().unwrap() = Some("plain".to_string());
    {
        let mut __go_slice = Vec::<String>::with_capacity(3);
        __go_slice.push("a".to_string());
        __go_slice.push("".to_string());
        __go_slice.push(String::from_utf8_lossy(&[0xc3u8, 0xa9u8, 0xffu8]).into_owned().to_string());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v25.lock().unwrap() = Some(__go_slice);
    }
    *v26.lock().unwrap() = Some((*Arc::new(GoCell::new(None::<Vec<String>>)).lock().unwrap().as_ref().unwrap()).clone());
    {
        let mut __go_array = std::vec::Vec::<MyStr>::with_capacity(2);
        __go_array.push(MyStr(Arc::new(GoCell::new(Some("x".to_string())))));
        __go_array.push(MyStr(Arc::new(GoCell::new(Some("yy".to_string())))));
        let __go_array: [MyStr; 2] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!("go2rust array literal length mismatch") };
        *v27.lock().unwrap() = Some(__go_array);
    }
    *v28.lock().unwrap() = Some((*Arc::new(GoCell::new(Some((String::from_utf8_lossy(&[0x68u8, 0xc3u8, 0xa9u8, 0xffu8, 0x79u8]).into_owned().to_string()).to_go_slice()))).lock().unwrap().as_ref().unwrap()).clone());
    *v29.lock().unwrap() = Some((*Arc::new(GoCell::new(None::<Vec<u8>>)).lock().unwrap().as_ref().unwrap()).clone());
    {
        let mut __go_slice = Vec::<u8>::with_capacity(0);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v30.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_array = std::vec::Vec::<u8>::with_capacity(3);
        __go_array.push(1 as u8);
        __go_array.push(2 as u8);
        __go_array.push(255 as u8);
        let __go_array: [u8; 3] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!("go2rust array literal length mismatch") };
        *v31.lock().unwrap() = Some(__go_array);
    }
    {
        let mut __go_slice = Vec::<B>::with_capacity(2);
        __go_slice.push(B(Arc::new(GoCell::new(Some(1 as u8)))));
        __go_slice.push(B(Arc::new(GoCell::new(Some(2 as u8)))));
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v32.lock().unwrap() = Some(__go_slice);
    }
    *v33.lock().unwrap() = Some(Bytes(Arc::new(GoCell::new(Some(("ok".to_string()).as_bytes().to_go_slice())))));
    {
        let mut __go_slice = Vec::<Vec<u8>>::with_capacity(2);
        __go_slice.push({ let __slice_holder = Arc::new(GoCell::new(Some(("ab".to_string()).as_bytes().to_go_slice()))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() });
        __go_slice.push(Vec::nil());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v34.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<i16>::with_capacity(3);
        __go_slice.push(-3 as i16);
        __go_slice.push(0 as i16);
        __go_slice.push(300 as i16);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v35.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_array = std::vec::Vec::<u32>::with_capacity(2);
        __go_array.push(1 as u32);
        __go_array.push(2 as u32);
        let __go_array: [u32; 2] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!("go2rust array literal length mismatch") };
        *v36.lock().unwrap() = Some(__go_array);
    }
    {
        let mut __go_slice = Vec::<bool>::with_capacity(2);
        __go_slice.push(true);
        __go_slice.push(false);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v37.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<MyInt>::with_capacity(0);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v38.lock().unwrap() = Some(__go_slice);
    }
    *v39.lock().unwrap() = Some(0.0);
    *v40.lock().unwrap() = Some(math::copysign(Arc::new(GoCell::new(Some(0.0))), Arc::new(GoCell::new(Some(-1.0)))));
    *v41.lock().unwrap() = Some(math::na_n());
    *v42.lock().unwrap() = Some(math::inf(Arc::new(GoCell::new(Some(1)))));
    *v43.lock().unwrap() = Some(math::inf(Arc::new(GoCell::new(Some(-1)))));
    *v44.lock().unwrap() = Some(1e+06);
    *v45.lock().unwrap() = Some(1.23456789e+08);
    *v46.lock().unwrap() = Some(999999.5);
    *v47.lock().unwrap() = Some(1e+21);
    *v48.lock().unwrap() = Some(5e-324);
    *v49.lock().unwrap() = Some(1e-05);
    *v50.lock().unwrap() = Some(0.3);
    *v51.lock().unwrap() = Some(-2.5);
    *v52.lock().unwrap() = Some(0.3333333333333333);
    *v53.lock().unwrap() = Some(2.5);
    *v54.lock().unwrap() = Some(0.1);
    *v55.lock().unwrap() = Some(1.6777216e+07);
    *v56.lock().unwrap() = Some(MyFloat(Arc::new(GoCell::new(Some((-1e-07) as f32)))));
    {
        let mut __go_slice = Vec::<f64>::with_capacity(3);
        __go_slice.push(1.0);
        __go_slice.push(1e6);
        __go_slice.push(-(0.5));
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v57.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<f32>::with_capacity(2);
        __go_slice.push(0.1);
        __go_slice.push(3e7);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v58.lock().unwrap() = Some(__go_slice);
    }
    *v59.lock().unwrap() = Some(S {
        a: Arc::new(GoCell::new(Some(-1))),
        b: Arc::new(GoCell::new(Some("b".to_string()))),
        c: Arc::new(GoCell::new(Some(true))),
        d: Arc::new(GoCell::new(Some(1e+07))),
        e: Arc::new(GoCell::new(Some(vec![-1 as i8, 2 as i8]))),
        f: Arc::new(GoCell::new(Some(Inner { a: Arc::new(GoCell::new(Some(3 as i8))), b: Arc::new(GoCell::new(Some(vec!["q".to_string()]))), ..Default::default() }))),
        embedded: Arc::new(GoCell::new(Some(Embedded { z: Arc::new(GoCell::new(Some(9 as u16))), ..Default::default() }))),
        ..Default::default()
    });
    *v60.lock().unwrap() = Some(Arc::new(GoCell::new(Some(S { b: Arc::new(GoCell::new(Some(String::from_utf8_lossy(&[0xffu8]).into_owned().to_string()))), ..Default::default() }))));
    *v61.lock().unwrap() = Some(Arc::new(GoCell::new(None::<S>)));
    *v62.lock().unwrap() = Some(Empty {  });
    *v63.lock().unwrap() = Some(Arc::new(GoCell::new(Some(Empty {  }))));
    *v64.lock().unwrap() = Some(AnonymousStruct1 { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(-2))) });
    {
        let mut __go_slice = Vec::<K>::with_capacity(2);
        __go_slice.push(K { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() });
        __go_slice.push(K { a: Arc::new(GoCell::new(Some(2))), b: Arc::new(GoCell::new(Some("".to_string()))), ..Default::default() });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *v65.lock().unwrap() = Some(__go_slice);
    }
    *v66.lock().unwrap() = Some(G__int { v: Arc::new(GoCell::new(Some(1))), w: Arc::new(GoCell::new(Some(vec![2i64]))), ..Default::default() });
    *v67.lock().unwrap() = Some(Arc::new(GoCell::new(Some(G__string { v: Arc::new(GoCell::new(Some("s".to_string()))), w: Arc::new(GoCell::new(None)), ..Default::default() }))));
    {
        let mut __go_array = std::vec::Vec::<[i64; 2]>::with_capacity(2);
        __go_array.push([1i64, 2i64]);
        __go_array.push([3i64, 4i64]);
        let __go_array: [[i64; 2]; 2] = match __go_array.try_into() { Ok(__go_array) => __go_array, Err(_) => panic!("go2rust array literal length mismatch") };
        *v68.lock().unwrap() = Some(__go_array);
    }
    *v69.lock().unwrap() = Some(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))));
    *v70.lock().unwrap() = Some(Arc::new(GoCell::new(Some([true, false]))));
    *v71.lock().unwrap() = Some(Arc::new(GoCell::new(None::<Vec<i64>>)));
    {
        let mut __go_map = BTreeMap::<String, Arc<GoCell<Option<i64>>>>::new();
        __go_map.insert("b".to_string(), Arc::new(GoCell::new(Some(2))));
        __go_map.insert("a".to_string(), Arc::new(GoCell::new(Some(1))));
        __go_map.insert("\u{e9}".to_string(), Arc::new(GoCell::new(Some(3))));
        __go_map.insert("".to_string(), Arc::new(GoCell::new(Some(0))));
        *v72.lock().unwrap() = Some(__go_map);
    }
    *v73.lock().unwrap() = Some((*Arc::new(GoCell::new(None::<BTreeMap<i64, Arc<GoCell<Option<String>>>>>)).lock().unwrap().as_ref().unwrap()).clone());
    {
        let mut __go_map = BTreeMap::<i64, Arc<GoCell<Option<String>>>>::new();
        __go_map.insert(3, Arc::new(GoCell::new(Some("c".to_string()))));
        __go_map.insert(-(1), Arc::new(GoCell::new(Some("m".to_string()))));
        __go_map.insert(2, Arc::new(GoCell::new(Some("b".to_string()))));
        *v74.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<u64, Arc<GoCell<Option<i8>>>>::new();
        __go_map.insert(1, Arc::new(GoCell::new(Some(1))));
        __go_map.insert(18446744073709551615, Arc::new(GoCell::new(Some(2))));
        __go_map.insert(7, Arc::new(GoCell::new(Some(3))));
        *v75.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<bool, Arc<GoCell<Option<i64>>>>::new();
        __go_map.insert(true, Arc::new(GoCell::new(Some(1))));
        __go_map.insert(false, Arc::new(GoCell::new(Some(0))));
        *v76.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<GoFloatKey<f64>, Arc<GoCell<Option<bool>>>>::new();
        __go_map.insert(GoFloatKey::<f64>::new(math::na_n()), Arc::new(GoCell::new(Some(true))));
        __go_map.insert(GoFloatKey::<f64>::new(math::inf(Arc::new(GoCell::new(Some(1))))), Arc::new(GoCell::new(Some(false))));
        __go_map.insert(GoFloatKey::<f64>::new(-(1.5)), Arc::new(GoCell::new(Some(true))));
        __go_map.insert(GoFloatKey::<f64>::new(0.0), Arc::new(GoCell::new(Some(false))));
        *v77.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<[i8; 2], Arc<GoCell<Option<String>>>>::new();
        __go_map.insert([1 as i8, 2 as i8], Arc::new(GoCell::new(Some("x".to_string()))));
        __go_map.insert([1 as i8, -2 as i8], Arc::new(GoCell::new(Some("y".to_string()))));
        __go_map.insert([0 as i8, 9 as i8], Arc::new(GoCell::new(Some("z".to_string()))));
        *v78.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<K, Arc<GoCell<Option<Inner>>>>::new();
        __go_map.insert(K { a: Arc::new(GoCell::new(Some(2))), b: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }, Arc::new(GoCell::new(Some(Inner { a: Arc::new(GoCell::new(Some(1 as i8))), b: Arc::new(GoCell::new(None)), ..Default::default() }))));
        __go_map.insert(K { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("z".to_string()))), ..Default::default() }, Arc::new(GoCell::new(Some(Inner { a: Arc::new(GoCell::new(Some(2 as i8))), b: Arc::new(GoCell::new(Some(vec!["w".to_string()]))), ..Default::default() }))));
        __go_map.insert(K { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }, Arc::new(GoCell::new(Some(Inner { a: Arc::new(GoCell::new(Some(3 as i8))), b: Arc::new(GoCell::new(None)), ..Default::default() }))));
        *v79.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<MyStr, Arc<GoCell<Option<Vec<i64>>>>>::new();
        let __go_map_key_4809850 = MyStr(Arc::new(GoCell::new(Some("k".to_string()))));
        let mut __go_map_value_4809850 = Vec::<i64>::new();
        __go_map_value_4809850.push(1i64);
        __go_map.insert(__go_map_key_4809850, Arc::new(GoCell::new(Some(__go_map_value_4809850))));
        __go_map.insert(MyStr(Arc::new(GoCell::new(Some("j".to_string())))), Arc::new(GoCell::new(None)));
        *v80.lock().unwrap() = Some(__go_map);
    }
    *v81.lock().unwrap() = Some(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<bool>>>>::from([("t".to_string(), Arc::new(GoCell::new(Some(true))))])))));
    *v82.lock().unwrap() = Some(None);
    {
        let mut __go_map = BTreeMap::<i8, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::new();
        __go_map.insert(1, Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("b".to_string(), Arc::new(GoCell::new(Some(1i64)))), ("a".to_string(), Arc::new(GoCell::new(Some(2i64))))])))));
        __go_map.insert(-(1), Arc::new(GoCell::new(None)));
        *v83.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<i32, Arc<GoCell<Option<i32>>>>::new();
        __go_map.insert(97, Arc::new(GoCell::new(Some(98))));
        __go_map.insert(65, Arc::new(GoCell::new(Some(66))));
        *v84.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<GoFloatKey<f32>, Arc<GoCell<Option<String>>>>::new();
        __go_map.insert(GoFloatKey::<f32>::new(0.1), Arc::new(GoCell::new(Some("t".to_string()))));
        __go_map.insert(GoFloatKey::<f32>::new((-2.0)), Arc::new(GoCell::new(Some("n".to_string()))));
        *v85.lock().unwrap() = Some(__go_map);
    }
}


impl S {
}

pub fn f0() {
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v27.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v42.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "1 \u{e9}%+v|%-+g|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}\n", format!("{}", { let __v = (*v10.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __rows = v68.lock().unwrap(); match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => "[]".to_string() } }), format!("{}", { let __v = (*v13.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 2));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 2));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", { let __text = go_float_string(({ let __v = (*v55.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text }, format!("{}", { let __v = (*v15.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 4));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 4));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "6 \u{e9}%5.v|%+0v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v62.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "7 %12.7t|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v51.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "9 %+01f|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "11 \u{e9}%01v|% x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", { let __v = (*v19.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text })), { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 12));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v27.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v78.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "14 \u{e9}%.v|%5.2v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", format_slice(&v29.clone())), format!("{}", format_slice(&v25.clone())), format!("{}", { let __global_ptr = (*v81.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 19));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v54.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "24 %0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v20.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "25 %+0.0T|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{} {}", go_format_plus(false, || format!("{}", format_map(&v79.clone()))), format!("{}", { let __v = (*v16.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 28));
    print!("29 {:12.6}|100%\n", { let __v = (*v50.lock().unwrap().as_ref().unwrap()).clone(); __v });
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "30 %12.2v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {} {}", format!("{}", format_slice(&v27.clone())), { let __text = go_float_string(({ let __v = (*v55.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text }, { let __text = go_float_string(({ let __v = (*v40.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 32));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v43.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v49.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "33 \u{e9}%30v|%-+5e|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("35 {:<1}|100%\n", (*v66.lock().unwrap().as_ref().unwrap()));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v70.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "36 % v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v71.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "37 %-012.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new((*v33.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "43 %- 1v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v74.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v80.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "47 \u{e9}%12v|%+012v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v3.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "52 %+.0X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v31.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "53 %- .2v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v30.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v51.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "58 \u{e9}%-12.7v|%+ 012.7E|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", format!("{}", format_map(&v74.clone())), format!("{}", format_slice(&v35.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 60));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 60));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v18.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "64 \u{e9}%012.v|%-012v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v23.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "67 % 1.0X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "70 %-+12.2o|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "75 % .7X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v62.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v3.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "76 \u{e9}%05v|% 0.7v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}", format!("{}", { let __global_ptr = (*v81.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }), format!("{}", format_slice(&{ let __named_slice = v33.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })), { let __text = go_float_string(({ let __v = (*v44.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, { let __text = go_float_string(({ let __v = (*v50.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 79));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 79));
    println!("{} {}", format!("{}", { let __v = (*v24.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", format_map(&v79.clone()))));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 80));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", format!("{}", { let __v = (*v5.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_map(&v85.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 83));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 83));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v65.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __global_ptr = (*v67.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "85 \u{e9}% 12v|%-30.T|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "88 \u{e9}%+.7v|%12v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v30.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "91 \u{e9}%0.2v|%-12.0X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v21.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "97 \u{e9}%-05.0v|%0.X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v78.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v50.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "101 \u{e9}%+ 30.v|%F|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v46.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "102 \u{e9}%012.0v|%-05v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "103 % 12.7d|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 108));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v28.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "114 \u{e9}%-12.2v|%30.2X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "115 %30.2X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "116 %#012x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", { let __text = go_float_string(({ let __v = (*v53.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 117));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 117));
    println!("{} {} {}", format!("{}", { let __global_ptr = (*v81.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }), format!("{}", { let __v = (*v4.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 118));
    print!("124 {}|100%\n", { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v55.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "125 % 5e|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "126 % T|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("128 {}|100%\n", format!("{:30x}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v64.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "130 \u{e9}%v|%12.2X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v16.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v25.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "131 \u{e9}% 30v|%0.X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "137 \u{e9}%30v|%.v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("140 {:>30}|100%\n", format_slice(&v27.clone()));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v61.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v51.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "144 \u{e9}%+ v|%v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v19.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "145 \u{e9}%-1v|% 1.2v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", go_format_plus(false, || format!("{}", format_map(&v79.clone()))), format!("{}", { let __map_holder = v78.clone().clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__key, __value)| (__key.clone(), __value.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map_entries) => format!("map[{}]", __map_entries.iter().map(|(__key, __value)| { let __value_copy = { let __value_guard = __value.lock().unwrap(); __value_guard.as_ref().cloned() }; let __value_text = __value_copy.as_ref().map(|__value| go_display_value(__value)).unwrap_or_else(|| "<nil>".to_string()); format!("{}:{}", format_slice_values(&__key[..]), __value_text) }).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 148));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 148));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v55.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "152 %E|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v31.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v49.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "160 \u{e9}%5.v|%-1f|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", { let __text = go_float_string(({ let __v = (*v53.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 161));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 161));
    print!("166 {}|100%\n", go_format_hex_bytes((*v24.lock().unwrap().as_ref().unwrap()).as_bytes(), true));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("\n")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 169));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 169));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "174 %0b|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "176 \u{e9}% 30.v|%#0.2x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v28.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "182 %#012s|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{} {}", { let __text = go_float_string(({ let __v = (*v54.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text }, format!("{}", format_slice(&v29.clone())));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 184));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v21.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v38.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "185 \u{e9}%12v|%+x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v50.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "187 \u{e9}% v|%+X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("\n")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 190));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 190));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v16.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "195 % v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v65.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "196 %-012v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v73.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "198 %-05v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}{}", format!("{}", { let __v = (*v24.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v19.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 203));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v36.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "204 %.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", format!("{}", { let __v = (*v56.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 205));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v75.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "208 % 12.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __rows = v34.lock().unwrap(); match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => "[]".to_string() } }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 211));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 211));
    println!("{} {} {}", format!("{}", { let __v = (*v9.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&v35.clone())), format!("{}", { let __v = (*v19.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 215));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v32.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "217 %1.o|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "220 %30v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v0.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "221 % 5v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {} {}", go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{ let __global_ptr = (*v67.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text })), format!("{}", { let __v = (*v22.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __global_ptr = (*v70.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 224));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "225 %-12.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v39.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v50.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "227 \u{e9}%0v|%-.e|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v57.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "229 \u{e9}%30v|% E|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", { let __text = go_float_string(({ let __v = (*v42.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 231));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v18.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "233 \u{e9}%.0v|%+.0v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "234 %-+5.7X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v37.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "235 %+12.t|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __map_holder = v78.clone().clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__key, __value)| (__key.clone(), __value.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map_entries) => format!("map[{}]", __map_entries.iter().map(|(__key, __value)| { let __value_copy = { let __value_guard = __value.lock().unwrap(); __value_guard.as_ref().cloned() }; let __value_text = __value_copy.as_ref().map(|__value| go_display_value(__value)).unwrap_or_else(|| "<nil>".to_string()); format!("{}:{}", format_slice_values(&__key[..]), __value_text) }).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }), format!("{}", format_slice(&v28.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 236));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 236));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}{}{} {}", format!("{}", { let __global_ptr = (*v69.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }), format!("{}", { let __v = (*v21.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v44.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 244));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 244));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", { let __text = go_float_string(({ let __v = (*v44.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 246));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 246));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v21.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "248 %-# 1.0X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v42.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v66.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "249 \u{e9}%12v|% 01.0X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}{}", format!("{}", format_slice(&v57.clone())), format!("{}", format_slice(&v29.clone())), format!("{}", { let __v = (*v13.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v22.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 250));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 250));
    print!("255 {}|100%\n", { let __rows = v68.lock().unwrap(); match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => "[]".to_string() } });
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v11.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "258 %+ d|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "259 %-+0.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "262 %-#5x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
}

pub fn f1() {
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v54.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "263 %.7F|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v8.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "272 %30.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "273 % 30.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v58.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "275 \u{e9}% 30.7v|%1F|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", format!("{}", format_slice(&{ let __named_slice = v33.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })), format!("{}", { let __v = (*v7.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 276));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 276));
    print!("{}{} {} {}", format!("{}", { let __v = (*v20.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v47.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __rows = v68.lock().unwrap(); match __rows.as_ref() { Some(rows) => format_nested_slice_values(rows.as_slice()), None => "[]".to_string() } }), format!("{}", { let __map_holder = v83.clone().clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__k, __v)| (__k.clone(), __v.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map) => format!("map[{}]", __map.iter().map(|(__k, __v)| format!("{}:{}", go_display_value(__k), format_map(__v))).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 278));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v15.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "281 \u{e9}%-12.7v|%1.X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "282 %.X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v72.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v65.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "283 \u{e9}%+05.0v|%1.v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v18.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "286 %30.t|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v31.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "287 % 12.0x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v22.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "291 \u{e9}%-.v|%+12v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v77.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "292 \u{e9}%+1.2v|%+v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v4.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v62.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "295 \u{e9}%-12v|% 05s|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, go_format_plus(false, || format!("{}", format_slice(&v65.clone()))));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 296));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v78.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new((*v33.lock().unwrap()).clone().unwrap_or_default()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "298 \u{e9}%.v|%d|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v53.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v85.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "299 \u{e9}%-1v|%-v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "300 %12v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v15.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "301 % 1x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "307 %+ 1v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "308 %-.7X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v24.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "312 %+030X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v27.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v50.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "318 \u{e9}%5v|%.0f|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v78.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v30.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "322 \u{e9}%-0v|%+.0o|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}\n", format!("{}", { let __v = (*v3.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v23.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&v29.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 323));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 323));
    print!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 325));
    println!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 327));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v73.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "330 %5x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("337 {}|100%\n", "int32");
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", { let __text = go_float_string(({ let __v = (*v49.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 345));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 345));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v73.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v74.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "359 \u{e9}% 01v|%0.2v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", { let __v = (*v20.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_map(&v75.clone())), format!("{}", { let __v = (*v20.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 360));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v2.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "366 \u{e9}%1v|%01.7x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", { let __text = go_float_string(({ let __v = (*v42.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 367));
    print!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 371));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "372 %1.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "374 %-12T|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 377));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 377));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v75.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v66.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "382 \u{e9}%+5v|% .T|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v28.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "385 %+1.c|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v12.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "388 %+5.0X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "394 %12v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v16.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "395 %30.7v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 399));
    println!("{}", format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 402));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v14.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "410 % 5v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v28.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "416 \u{e9}%-30.7v|%01.v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v71.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v15.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "419 \u{e9}% .0v|%#5b|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", { let __global_ptr = (*v71.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 420));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v78.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "422 \u{e9}%+0.v|%-30X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v35.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "424 %+0X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v15.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v36.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "426 \u{e9}%.0v|%#X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "430 %-v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "431 %.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "435 \u{e9}%- 05v|%012d|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", format!("{}", format_map(&v73.clone())), format!("{}", { let __v = (*v7.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 436));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 436));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v16.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "442 %+5x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v62.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "448 %+05s|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v53.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "450 \u{e9}% 12.2v|%+5v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "451 %-# x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v31.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "452 %+05.7d|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v57.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "455 % E|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}\n", { let __text = go_float_string(({ let __v = (*v39.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, go_format_plus(false, || format!("{}", (*v59.lock().unwrap().as_ref().unwrap()))), format!("{}", { let __v = (*v4.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v45.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 458));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 458));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(({ let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "459 \u{e9}%05v|%.2T|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}\n", format!("{}", { let __v = (*v13.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{ let __global_ptr = (*v67.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text })), { let __text = go_float_string(({ let __v = (*v39.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, go_format_plus(false, || format!("{}", format_slice(&v65.clone()))))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 460));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 460));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v4.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "461 %-.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v68.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "462 %030x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v4.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "464 %1.2x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", format_map(&v74.clone())), { let __text = go_float_string(({ let __v = (*v41.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*v4.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 466));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 466));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v42.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*v6.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 468));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 468));
    print!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 471));
    print!("{} {} {} {}", { let __text = go_float_string(({ let __v = (*v39.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", format_slice(&v32.clone())), format!("{}", { let __v = (*v13.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v50.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 473));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v10.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "474 %12T|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}", format!("{}", format_slice(&v27.clone())), { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, { let __text = go_float_string(({ let __v = (*v41.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*v14.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 475));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 475));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "482 %12.0c|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 483));
    print!("{} {} {}", format!("{}", format_slice(&{ let __named_slice = v33.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text })), format!("{}", format_slice(&v30.clone())));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 484));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v10.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "486 %30.2v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 490));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 490));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v44.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "491 %030.2f|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v37.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "495 %1v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "497 \u{e9}% .0v|% 01.7x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", { let __text = go_float_string(({ let __v = (*v53.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 500));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "503 %.0c|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v53.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "505 \u{e9}%1v|%30.2v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", format!("{}", { let __v = (*v14.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_map_nil(&v80.clone(), "[]")))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 510));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 510));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v68.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v77.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "514 \u{e9}%-030v|%01v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v72.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "518 %1.0x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v2.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "519 %+ 05.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("\n")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 522));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 522));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v2.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v73.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "526 \u{e9}%-+ v|% 12x|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v65.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "529 %+# 12x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __v = (*v56.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v46.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 531));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 531));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v70.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "537 \u{e9}%v|%5.7v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v16.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "539 %#030.0b|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("540 {}|100%\n", format!("{:1x}", { let __v = (*v5.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", { let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }), format!("{}", format_slice(&v38.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 542));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 542));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {} {}\n", format!("{}", { let __v = (*v10.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", (*v64.lock().unwrap().as_ref().unwrap()))), format!("{}", { let __v = (*v56.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 543));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 543));
    println!("{} {} {}", format!("{}", { let __v = (*v15.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v17.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 544));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v2.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "546 %-+012X|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
}

pub fn f2() {
    println!("{}", format!("{}", { let __v = (*v56.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 549));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "550 \u{e9}% 12.0v|%-+5.7v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v71.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v27.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "553 \u{e9}%01.0v|%12.v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("\n")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 556));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 556));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v75.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "559 \u{e9}%012v|%.2d|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v24.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v42.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "561 \u{e9}%1v|%30.2T|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}{}", { let __text = go_float_string(({ let __v = (*v51.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*v6.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v54.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text }, format!("{}", { let __v = (*v20.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 565));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 565));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "566 %01v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v19.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "569 \u{e9}%+30v|% 12.v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", format_slice(&v30.clone())), format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v1.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 571));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 571));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v38.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "577 %0x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v79.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "580 %-.7v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v47.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "585 %- 5.E|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", { let __v = (*v24.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 586));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 591));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 591));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 592));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 592));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v66.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "598 %.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v5.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "599 %01.0v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {} {}", format!("{}", { let __v = (*v20.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v6.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v55.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 603));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "605 %12v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "612 %-30.7v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v68.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v0.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "615 \u{e9}% 12.2v|%30.7v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v71.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "618 %30.7T|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {}\n", { let __text = go_float_string(({ let __v = (*v44.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*v15.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 620));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 620));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", { let __v = (*v24.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", { let __text = match { let __pointee = (*{ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text })))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 621));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 621));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v45.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "622 % 1g|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    print!("{} {} {} {}", format!("{}", format_map(&v72.clone())), format!("{}", { let __global_ptr = (*v81.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }), format!("{}", format_map(&v74.clone())), { let __text = go_float_string(({ let __v = (*v49.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 624));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v54.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v14.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "625 \u{e9}%-+v|%1.2c|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("627 {}|100%\n", { let __text = go_float_string(({ let __v = (*v42.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text });
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("")))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 628));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 628));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", { let __text = go_float_string(({ let __v = (*v42.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 629));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 629));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "635 % 30v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v70.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v8.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "637 \u{e9}% 30.2v|%+1.X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v26.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v54.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "638 \u{e9}%-+ .2v|%1.f|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", format!("{}", format_slice(&v37.clone())))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 647));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 647));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}\n", { let __text = go_float_string(({ let __v = (*v43.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 648));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 648));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v85.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v66.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "650 \u{e9}%5v|%1T|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("651 {}|100%\n", { let __v = (*v24.lock().unwrap().as_ref().unwrap()).clone(); __v });
    println!();
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 653));
    print!("{}", format!("{}", { let __v = (*v2.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 655));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v57.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v50.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "661 \u{e9}%-+12v|%+12.2f|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v63.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "662 % 30v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v12.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v62.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "663 \u{e9}% 5v|%012.0t|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v20.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v13.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "664 \u{e9}%-1.2v|%+1o|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v45.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v38.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "667 \u{e9}%-30v|%+5b|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("669 {:>5}|100%\n", String::from_utf8(std::vec::Vec::from((v30.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap());
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v6.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v68.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "671 \u{e9}% 1v|%.o|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v29.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = v4.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "675 \u{e9}% 5v|%+01.2d|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v68.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "677 %30x|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*v21.lock().unwrap().as_ref().unwrap()).clone(); __v }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 683));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 683));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v84.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(({ let __v = (*v23.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "685 \u{e9}%.2v|%.7v|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("689 é{}|{}|", format!("{}", { let __text = go_float_string(({ let __v = (*v47.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }), format!("{}", char::from_u32(({ let __v = (*v13.lock().unwrap().as_ref().unwrap()).clone(); __v }) as i64 as u32).unwrap_or('\u{FFFD}')))))).lock().unwrap().as_ref().unwrap())));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = v7.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "690 %+12.c|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{} {} {}", format!("{}", format_slice(&v27.clone())), format!("{}", format_map(&v75.clone())), go_format_plus(false, || format!("{}", format_slice(&v65.clone()))))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 692));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 692));
    println!("{} {} {}", format!("{}", { let __v = (*v12.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*v55.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, true); __text }, format!("{}", { let __map_holder = v83.clone().clone(); let __map_entries = { let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().map(|__map| __map.iter().map(|(__k, __v)| (__k.clone(), __v.clone())).collect::<Vec<_>>()) }; match __map_entries { Some(__map) => format!("map[{}]", __map.iter().map(|(__k, __v)| format!("{}:{}", go_display_value(__k), format_map(__v))).collect::<Vec<_>>().join(" ")), None => "map[]".to_string() } }));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 693));
    print!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new(v37.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "694 %- 30.v|100%%\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __global_ptr = (*v70.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new(v34.clone()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "695 \u{e9}% .7v|%- 1X|".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __global_ptr = (*v82.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    }), format!("{}", 699));
    println!("{} {}", format!("{}", "".to_string()), format!("{}", 699));
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    __go_init_all();
    f0();
    f1();
    f2();
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.x.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.x.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.y.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.y.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{X:{} Y:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) type v64 = AnonymousStruct1;


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Inner {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Embedded {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for S {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for K {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Empty {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for G__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for G__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
