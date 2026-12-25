#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>>() {
        format_any_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Vec<i64>>>>>>>>>() {
        format_map_nil(v, "[]")
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<pair>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
                    Some(Some(val)) => format!("{}:{}", go_display_value(k), format_any(val.as_ref())),
                    Some(None) => {
                        let v_guard = v.lock().unwrap();
                        match v_guard.as_ref() {
                            Some(val) => format!("{}:{}", go_display_value(k), format_any(val.as_ref())),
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

/// A key of a map[any]V: a copy of the value the interface holds, or None
/// for the nil interface. Keys compare and order by dynamic type and value.
/// The second field is 0, but for a NaN, which is equal to no key, not even
/// another NaN: each NaN key gets a number of its own.
struct GoAnyKey(pub Option<Box<dyn Any + Send + Sync>>, pub u64);

#[allow(dead_code)]
impl GoAnyKey {
    /// The key of the interface value cell holds.
    fn new(__map_is_empty: bool, __cell: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Self {
        let __value = match Arc::try_unwrap(__cell) {
            Ok(__owned) => __owned.into_inner().unwrap(),
            Err(__shared) => __shared.lock().unwrap().as_ref().map(|__value| go_any_clone(__value.as_ref())),
        };
        if let Some(__value) = __value.as_ref() {
            go_any_key_check(__map_is_empty, __value.as_ref());
        }
        let __nan = __value.as_ref().map_or(false, |__value| {
            __value.downcast_ref::<f64>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<f32>().map_or(false, |__f| __f.is_nan())
        });
        if !__nan {
            return GoAnyKey(__value, 0);
        }
        static __GO_ANY_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        GoAnyKey(__value, __GO_ANY_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Panics as Go does for a key whose type it cannot hash.
    fn unhashable(__map_is_empty: bool, __type: &str) -> Self {
        go_any_key_unhashable(__map_is_empty, __type)
    }

    /// The interface value the key holds, in a cell of its own, as a
    /// range over the map gives it.
    fn value(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref()))))
    }
}

impl Clone for GoAnyKey {
    fn clone(&self) -> Self {
        GoAnyKey(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref())), self.1)
    }
}

impl PartialEq for GoAnyKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for GoAnyKey {}

impl PartialOrd for GoAnyKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GoAnyKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (&self.0, &other.0) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(left), Some(right)) => go_any_key_cmp(left.as_ref(), right.as_ref()).then(self.1.cmp(&other.1)),
        }
    }
}

impl std::fmt::Display for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => write!(f, "<nil>"),
            Some(__value) => write!(f, "{}", format_any(__value.as_ref())),
        }
    }
}

impl std::fmt::Debug for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

fn go_any_key_unhashable(map_is_empty: bool, name: &str) -> ! {
    if map_is_empty {
        panic!("hash of unhashable type: {}", name)
    }
    panic!("runtime error: hash of unhashable type {}", name)
}

/// Panics as Go does for a key whose dynamic type it cannot hash.
fn go_any_key_check(map_is_empty: bool, value: &(dyn Any + Send + Sync)) {
    if value.is::<Arc<GoCell<Option<BTreeMap<GoAnyKey, Arc<GoCell<Option<i64>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[interface {}]int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[string]string"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int]map[int]int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int]interface {}"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Vec<i64>>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int][]int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<[i64; 2]>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int][2]int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int]int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<pair>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[int]main.pair"); }
    if value.is::<Arc<GoCell<Option<Vec<i64>>>>>() { go_any_key_unhashable(map_is_empty, "[]int"); }
    let _ = (map_is_empty, value);
}

fn go_any_key_cmp(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> std::cmp::Ordering {
    if left.type_id() != right.type_id() {
        return left.type_id().cmp(&right.type_id());
    }
    if let Some(v) = left.downcast_ref::<i32>() { return v.cmp(right.downcast_ref::<i32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i64>() { return v.cmp(right.downcast_ref::<i64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i8>() { return v.cmp(right.downcast_ref::<i8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i16>() { return v.cmp(right.downcast_ref::<i16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u32>() { return v.cmp(right.downcast_ref::<u32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u64>() { return v.cmp(right.downcast_ref::<u64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u8>() { return v.cmp(right.downcast_ref::<u8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u16>() { return v.cmp(right.downcast_ref::<u16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<usize>() { return v.cmp(right.downcast_ref::<usize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<isize>() { return v.cmp(right.downcast_ref::<isize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<String>() { return v.cmp(right.downcast_ref::<String>().unwrap()); }
    if let Some(v) = left.downcast_ref::<&'static str>() { return v.cmp(right.downcast_ref::<&'static str>().unwrap()); }
    if let Some(v) = left.downcast_ref::<bool>() { return v.cmp(right.downcast_ref::<bool>().unwrap()); }
    if let Some(v) = left.downcast_ref::<char>() { return v.cmp(right.downcast_ref::<char>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f64>() { return v.go_key_cmp(right.downcast_ref::<f64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f32>() { return v.go_key_cmp(right.downcast_ref::<f32>().unwrap()); }
    panic!("runtime error: hash of unhashable type")
}

/// The order of keys that are floats, or arrays of them. -0 and +0 are one
/// key, and a NaN orders before the numbers, as fmt sorts a map's keys to
/// print it; an array orders element by element. This is a total order, so
/// a key holding a NaN is found where the map put it.
trait GoAnyKeyFloats {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering;
    #[allow(dead_code)]
    fn go_key_has_nan(&self) -> bool;
}

impl GoAnyKeyFloats for f64 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}

impl GoAnyKeyFloats for f32 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<GoAnyKey, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Vec<i64>>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<[i64; 2]>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<pair>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

/// A panic the runtime raised: recover gives it as an error value, as Go
/// gives its runtime.Error, rather than as its text.
#[derive(Clone, Debug)]
struct GoRuntimeError(pub String);

impl std::fmt::Display for GoRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GoRuntimeError {}

fn go_runtime_error_payload(__text: String) -> Box<dyn Any + Send + Sync> {
    // The text of a runtime error: Go's starts with "runtime error: ", but
    // for a failed type assertion's *runtime.TypeAssertionError and the few
    // its runtime raises as plain errors.
    if __text.starts_with("runtime error: ") || __text.starts_with("interface conversion: ") || matches!(__text.as_str(), "assignment to entry in nil map" | "close of closed channel" | "send on closed channel" | "close of nil channel" | "makechan: size out of range") {
        Box::new(GoRuntimeError(__text))
    } else {
        Box::new(__text)
    }
}

thread_local! {
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send + Sync>>> = RefCell::new(None);
}

fn go_recover() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    // A runtime error is recovered as an error value, as Go's runtime.Error.
    __GO_RECOVER_PAYLOAD.with(|slot| Arc::new(GoCell::new(slot.borrow_mut().take().map(|__payload| match __payload.downcast::<GoRuntimeError>() {
        Ok(__err) => Box::new(Arc::new(GoCell::new(Some(Arc::new(*__err) as Arc<dyn std::error::Error + Send + Sync>)))) as Box<dyn Any + Send + Sync>,
        Err(__payload) => __payload,
    }))))
}

fn go_store_panic_payload(payload: Box<dyn Any + Send>) {
    let payload = match payload.downcast::<Box<dyn Any + Send + Sync>>() {
        Ok(boxed) => {
            let mut payload = *boxed;
            loop {
                match payload.downcast::<Box<dyn Any + Send + Sync>>() {
                    Ok(boxed) => {
                        payload = *boxed;
                    }
                    Err(payload) => {
                        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(payload));
                        return;
                    }
                }
            }
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text_of_string(*value))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<&'static str>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text(value.to_string()))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i32>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i64>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let _payload = match payload.downcast::<bool>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(_payload) => _payload,
    };
    panic!("recover: unsupported Rust panic payload; emit panic_any with a Go any payload instead")
}

thread_local! {
    static __GO_PANIC_HOOK_SILENCE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

fn go_silence_panic_hook() -> usize {
    static __GO_PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_HOOK.call_once(|| {
        let __previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |__info| {
            if __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.get()) == 0 {
                __previous(__info);
            }
        }));
    });
    __GO_PANIC_HOOK_SILENCE.with(|__depth| {
        let __previous = __depth.get();
        __depth.set(__previous + 1);
        __previous
    })
}

fn go_restore_panic_hook(__previous: usize) {
    __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.set(__previous));
}

fn go_take_panic_payload() -> Option<Box<dyn Any + Send + Sync>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send + Sync>>) {
    if let Some(payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match payload.downcast::<GoRuntimeError>() {
            Ok(__err) => std::panic::panic_any(__err.0),
            Err(payload) => std::panic::panic_any(payload),
        }
    }
    // This function's panic was recovered. The panic its caller was
    // handling when it ran, if any, is still being handled.
    if __outer.is_some() {
        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = __outer);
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
    if val.is::<Arc<GoCell<Option<BTreeMap<GoAnyKey, Arc<GoCell<Option<i64>>>>>>>>() { return "map[interface {}]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>>() { return "map[string]string" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>>>>>() { return "map[int]map[int]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>>>>>() { return "map[int]interface {}" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<Vec<i64>>>>>>>>>() { return "map[int][]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<[i64; 2]>>>>>>>>() { return "map[int][2]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>() { return "map[int]int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<pair>>>>>>>>() { return "map[int]main.pair" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "[]int" }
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

#[derive(Debug, Clone)]
pub struct node {
    pub n: Arc<GoCell<Option<i64>>>,
    pub next: Arc<GoCell<Option<node>>>,
    pub m: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        let __go_clone_2_0 = self.m.clone();
        Self {
            n: __go_clone_0_0,
            next: __go_clone_1_0,
            m: __go_clone_2_0,
        }
    }
}


impl Default for node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            n: __go_default_0_0,
            next: __go_default_1_0,
            m: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_2 = format!("{}", format_map(&self.m));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone)]
pub struct pair {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}

impl pair {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair {}

impl PartialOrd for pair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair {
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


#[derive(Debug)]
pub struct word_(pub Arc<GoCell<Option<String>>>);

impl Clone for word_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        word_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for word_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for word_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for word_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for word_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for word_ {}

impl Ord for word_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for word_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for word_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for word_ {
    type Output = word_;
    fn add(self, other: Self) -> word_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        word_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for word_ {
    type Output = word_;
    fn add(self, other: String) -> word_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        word_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for word_ {
    type Output = word_;
    fn add(self, other: &str) -> word_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        word_(Arc::new(GoCell::new(Some(__joined))))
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

pub(crate) static global: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);


fn __go_init_globals() {
    *global.lock().unwrap() = None;
}


impl word_ {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "word ".to_string(), (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())))));
    }
}

pub fn say(n: Arc<GoCell<Option<i64>>>) -> i64 {
    print!("{}{}", format!("{}", " say".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        print!("{}{}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ":".to_string()));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", " ->".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ()
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();

    __go_init_all();
    let mut p: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
    let mut none: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
    let mut s: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));
    let mut zero = Arc::new(GoCell::new(Some(0i64)));
    let mut x = Arc::new(GoCell::new(Some(0i64)));
    let mut x_closure_clone = x.clone(); let mut show = Arc::new(GoCell::new(Some(Arc::new(move |m: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| {
        let mut x_closure_clone = x_closure_clone.clone();
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_0 = true; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", { let __text = match m.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); let __print_is_string_1 = { let __print_holder = m.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); let __print_part_2 = format!("{}", format!("{}", " x=".to_string())); let __print_is_string_2 = true; if !__print_is_string_1 && !__print_is_string_2 { __print_text.push(' '); } __print_text.push_str(&__print_part_2); let __print_part_3 = format!("{}", format!("{}", { let __v = (*x_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v })); let __print_is_string_3 = false; if !__print_is_string_2 && !__print_is_string_3 { __print_text.push(' '); } __print_text.push_str(&__print_part_3); __print_text });
        { let new_val = 0; *x_closure_clone.lock().unwrap() = Some(new_val); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync>)));
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("deref".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("deref after call".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __go_rhs_1 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(2))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("existing key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(1i64, Arc::new(GoCell::new(Some(5i64))))]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("second".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = 1;
            let __tmp_0 = 9;
            let __tmp_1 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            *x_closure_clone.lock().unwrap() = Some(__tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("second reads memory".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 2;
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(9)));
            let __tmp_1 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); let zero_closure_clone = zero.clone(); r#try(
        Arc::new(GoCell::new(Some("divide".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let s_closure_clone = s.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("index".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let s_closure_clone = s.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("slice".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Vec<i64>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({
                let __seq_holder = s_closure_clone.clone();
                let __seq_guard = __seq_holder.lock().unwrap();
                let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
                let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
                std::mem::drop(__seq_guard);
                let __low = (3) as usize;
                let __high = __seq.len();
                let __max = __source_cap;
                __seq.reslice3_zeroed(__low, __high, __max)
            })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("assert".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }))));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let s_closure_clone = s.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("convert to array".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<[i64; 2]>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = { let __v = (*s_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("other's value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(7)));
            let __tmp_1 = { let __selector_holder = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let none_closure_clone = none.clone(); let p_closure_clone = p.clone(); let mut x_closure_clone = x.clone(); r#try(Arc::new(GoCell::new(Some("nil map".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        {
            let __go_lhs_map_0 = none_closure_clone.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let none_closure_clone = none.clone(); let mut x_closure_clone = x.clone(); let zero_closure_clone = zero.clone(); r#try(
        Arc::new(GoCell::new(Some("nil map then divide".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        {
            let __go_lhs_map_0 = none_closure_clone.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let none_closure_clone = none.clone(); let p_closure_clone = p.clone(); let mut x_closure_clone = x.clone(); r#try(Arc::new(GoCell::new(Some("nil map in second".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        {
            let __go_lhs_map_1 = none_closure_clone.clone();
            let __go_lhs_key_1 = 1;
            let __tmp_0 = 9;
            let __tmp_1 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            *x_closure_clone.lock().unwrap() = Some(__tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let p_closure_clone = p.clone(); let mut x_closure_clone = x.clone(); let zero_closure_clone = zero.clone(); r#try(
        Arc::new(GoCell::new(Some("nil map's owner".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        {
            let __go_lhs_map_0 = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("unhashable".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = { let _ = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Vec::<i64>::new()))).clone()) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "[]int") };
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("len both".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
            let __tmp_1 = ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len });
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1 as i64);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("len second".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = 1;
            let __tmp_0 = ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len });
            let __tmp_1 = Arc::new(GoCell::new(Some(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
            *x_closure_clone.lock().unwrap() = Some(__tmp_0 as i64);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("len in sum".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(4i64, Arc::new(GoCell::new(Some(4i64))))]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = ({ let __tmp_x = (({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 10; __tmp_x * __tmp_y } as i64); let __tmp_y = (say(Arc::new(GoCell::new(Some(1)))) as i64); __tmp_x + __tmp_y })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("len alone".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        { let __map_key = 1; let __map_value = Arc::new(GoCell::new(Some(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("read back".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(1i64, Arc::new(GoCell::new(Some(3i64))))]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&1)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 1; __tmp_x + __tmp_y })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("swap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(1i64, Arc::new(GoCell::new(Some(3i64)))), (2i64, Arc::new(GoCell::new(Some(4i64))))]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = 2;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&2)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) })));
            let __tmp_1 = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&1)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) })));
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("nan".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GoFloatKey<f64>, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_closure_clone = m.clone(); let p_closure_clone_closure_clone = p_closure_clone.clone(); let mut x_closure_clone_closure_clone = x_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone_closure_clone = x_closure_clone_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __go_lhs_map_0 = m_closure_clone.clone();
            let __go_lhs_key_0 = GoFloatKey::<f64>::new(math::na_n());
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = GoFloatKey::<f64>::new(math::na_n());
            let __tmp_0 = Arc::new(GoCell::new(Some(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        let mut sum = Arc::new(GoCell::new(Some(0i64)));
        for (_, v) in { let __range_holder = m.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let v = Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone())));
        { let __rhs = (*v.lock().unwrap().as_ref().unwrap()); let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = sum.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))
            )
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("struct value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<pair>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(pair { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some({ let __selector_holder = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ..Default::default() })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("deep".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new((*{ let __base = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("maps of maps".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = { let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&1)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
            let __go_lhs_key_0 = 2;
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("three".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = 2;
            let __go_lhs_map_2 = m.clone();
            let __go_lhs_key_2 = 3;
            let __tmp_0 = Arc::new(GoCell::new(Some(1)));
            let __tmp_1 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_2 = Arc::new(GoCell::new(Some(3)));
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
            (*__go_lhs_map_2.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_2, __tmp_2);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("three late".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __go_lhs_map_2 = m.clone();
            let __go_lhs_key_2 = 3;
            let __tmp_0 = Arc::new(GoCell::new(Some(1)));
            let __tmp_1 = 2;
            let __tmp_2 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
            (*__go_lhs_map_2.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_2, __tmp_2);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); let zero_closure_clone = zero.clone(); r#try(
        Arc::new(GoCell::new(Some("key and value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap());
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("big value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<[i64; 40]>>>>::from([]))));
        let mut q = Arc::new(GoCell::new(None::<[i64; 40]>));
        let m_defer_captured = m.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", ({ let __len = (*m_defer_captured.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("string".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([]))));
        let mut t: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(None));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = "a".to_string();
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __v = (*t.lock().unwrap().as_ref().unwrap()).clone(); __v })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("closure".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>::from([]))));
        let m_defer_captured = m.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", ({ let __len = (*m_defer_captured.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>> = Arc::new(GoCell::new(None));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some({ let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v })));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(Box::new({ let __selector_holder = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>)));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("interface len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(Box::new(({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as Box<dyn Any + Send + Sync>)));
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("global".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([])))).clone(); global.set(new_val); };
        let mut __go_call_arg_1 = global.clone();
    let __go_call_arg_1_defer_captured = __go_call_arg_1.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(__go_call_arg_1_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_key_0 = 1;
            let __tmp_0 = Arc::new(GoCell::new(Some(({ let __len = (*global.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64)));
            let __tmp_1 = 9;
            (*global.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("append".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Vec<i64>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = { let __slice = { let __map_holder = m.clone(); let __lookup_key = &1; let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_value = { let __selector_holder = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) };
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("append len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Vec<i64>>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __tmp_0 = { let __slice = { let __map_holder = m.clone(); let __lookup_key = &1; let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_value = ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) };
            let __tmp_1 = 9;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *x_closure_clone.lock().unwrap() = Some(__tmp_1);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut t = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut b_closure_clone = b.clone(); let mut t_closure_clone = t.clone(); let mut reset = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut t_closure_clone = t_closure_clone.clone();
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", { let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&t_closure_clone)));
        {
            let __tmp_0 = 0;
            let __tmp_1 = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
            *b_closure_clone.lock().unwrap() = Some(__tmp_0);
            *t_closure_clone.lock().unwrap() = __tmp_1.lock().unwrap().take();
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)));
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range index".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_2 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_2.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("range map".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __map_key = { let __go_rhs_3 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_3.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; let __map_value = Arc::new(GoCell::new(Some(__range_value.clone()))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_key, __range_b) in vec![4i64, 5i64].iter().copied().enumerate() {
        { let __idx = ({ let __go_rhs_4 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_4.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_key as i64; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let new_val = __range_b.clone(); *b_closure_clone.lock().unwrap() = Some(new_val); };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range key only".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for __range_key in 0..(vec![4i64, 5i64].len()) {
        { let __idx = ({ let __go_rhs_5 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_5.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_key as i64; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range both".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_key, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let __idx = (say(Arc::new(GoCell::new(Some(0))))) as usize; let __rhs = __range_key as i64; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let __idx = ({ let __go_rhs_6 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_6.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range empty".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in Vec::<i64>::new().iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_7 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_7.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range fine".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_8 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = { let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*__go_rhs_8.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); r#try(
        Arc::new(GoCell::new(Some("range chain".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __map_key = say(Arc::new(GoCell::new(Some(1)))); let __map_value = Arc::new(GoCell::new(Some(__range_value.clone()))); (*(*{ let __base = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over map".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in { let __range_holder = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([(4i64, Arc::new(GoCell::new(Some(5i64))))])))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let __range_value = { let __range_value_guard = __range_value.lock().unwrap(); (*__range_value_guard.as_ref().unwrap()).clone() };
        { let new_val = __range_b; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_9 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_9.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); r#try(
        Arc::new(GoCell::new(Some("range over string".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut r: Arc<GoCell<Option<Vec<i32>>>> = Arc::new(GoCell::new(None));
        for (__range_b, __range_value) in "ab".to_string().char_indices() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_10 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_10.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_value as i32; (*r.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over int".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for __range_key in 0..((3) as i64) {
        { let __idx = ({ let __go_rhs_11 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_11.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __range_key; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over func".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
let mut b_closure_clone_closure_clone = b_closure_clone.clone(); let p_closure_clone_closure_clone = p_closure_clone.clone(); let t_closure_clone_closure_clone = t_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |y: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(4))),
                Arc::new(GoCell::new(Some(5)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<i64>>>, __rf_param_1_1: Arc<GoCell<Option<i64>>>| -> bool {
        let mut b_closure_clone_closure_clone = b_closure_clone_closure_clone.clone();
        { let new_val = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); *b_closure_clone_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __go_rhs_12 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_12.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = { let __v = (*__rf_param_1_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*t_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over chan".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut c = GoChannel::<i64>::new_buffered(1 as usize);
        { let __send_chan = &c; let __send_value = 4; __send_chan.send(__send_value); }
        for __go_recv_value_1 in c.clone() {
        { let __idx = ({ let __go_rhs_13 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_13.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = __go_recv_value_1; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("range len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        for (__range_b, __range_value) in vec![4i64, 5i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __map_key = { let __tmp_x = (({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = (say(Arc::new(GoCell::new(Some(1)))) as i64); __tmp_x + __tmp_y }; let __map_value = Arc::new(GoCell::new(Some(__range_value.clone()))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over func into its key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
let mut b_closure_clone_closure_clone = b_closure_clone.clone(); let t_closure_clone_closure_clone = t_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |y: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        let _ = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1))),
                Arc::new(GoCell::new(Some(5)))
            )
        } && {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(2))),
                Arc::new(GoCell::new(Some(6)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<i64>>>, __rf_param_2_1: Arc<GoCell<Option<i64>>>| -> bool {
        let mut b_closure_clone_closure_clone = b_closure_clone_closure_clone.clone();
        { let new_val = __rf_param_2_0.lock().unwrap().as_ref().unwrap().clone(); *b_closure_clone_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__rf_param_2_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*t_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over func keeps".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut __rf_done_3: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
let mut b_closure_clone_closure_clone = b_closure_clone.clone(); let t_closure_clone_closure_clone = t_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |y: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        let _ = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1))),
                Arc::new(GoCell::new(Some(5)))
            )
        } && {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(2))),
                Arc::new(GoCell::new(Some(6)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_3_0: Arc<GoCell<Option<i64>>>, __rf_param_3_1: Arc<GoCell<Option<i64>>>| -> bool {
        let mut b_closure_clone_closure_clone = b_closure_clone_closure_clone.clone();
        { let __idx = (say(Arc::new(GoCell::new(Some(0))))) as usize; let __rhs = { let __v = (*__rf_param_3_0.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*t_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let new_val = __rf_param_3_1.lock().unwrap().as_ref().unwrap().clone(); *b_closure_clone_closure_clone.lock().unwrap() = Some(new_val); };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
if { let __v = (*__rf_done_3.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range over func key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut __rf_done_4: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
let p_closure_clone_closure_clone = p_closure_clone.clone(); let t_closure_clone_closure_clone = t_closure_clone.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |y: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>| {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> = y.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_4_0: Arc<GoCell<Option<i64>>>| -> bool {
        { let __idx = ({ let __go_rhs_14 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(0))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*p_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_14.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as usize; let __rhs = { let __v = (*__rf_param_4_0.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*t_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>)))) };
if { let __v = (*__rf_done_4.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return;
    }
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range blank key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for __range_value in vec![7i64, 8i64].iter().copied() {
        { let __idx = (say(Arc::new(GoCell::new(Some(1))))) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range blank value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_key, _) in vec![7i64, 8i64].iter().copied().enumerate() {
        { let __idx = (say(Arc::new(GoCell::new(Some(1))))) as usize; let __rhs = __range_key as i64; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range array".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in [7i64, 8i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range array pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        { let __range_holder = Arc::new(GoCell::new(Some([7i64, 8i64]))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_else(|| panic!("runtime error: invalid memory address or nil pointer dereference")); std::mem::drop(__range_guard); for (__range_b, __range_value) in __range_values.iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut o: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(Some(Default::default())));
        { let __range_holder = t_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_b, __range_value) in __range_values.iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let new_val = __range_value; *(*o.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        { let __idx = (2) as usize; let __rhs = 40; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    } }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*o.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range continue".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        { let __range_holder = t_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_b, __range_value) in __range_values.iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        if { let __tmp_x = { let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        continue
    }
        break
    } }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut x_closure_clone = x.clone(); r#try(
        Arc::new(GoCell::new(Some("range to an interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut a = Arc::new(GoCell::new(Some(Vec::<fmt_Stringer>::from([Default::default(), Default::default(), Default::default()]))));
        for (__range_x, __range_value) in vec![word_(Arc::new(GoCell::new(Some("h".to_string())))), word_(Arc::new(GoCell::new(Some("e".to_string())))), word_(Arc::new(GoCell::new(Some("y".to_string()))))].iter().enumerate() {
        { let new_val = __range_x as i64; *x_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*x_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*a.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format_slice(&a)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range uint8".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a = Arc::new(GoCell::new(Some(vec![9 as u8, 9 as u8])));
        for __range_key in 0..(({ let __range_len = (*Arc::new(GoCell::new(Some(3 as u8))).lock().unwrap().as_ref().unwrap()) as u8; __range_len }) as u8) {
        { let __idx = (say(Arc::new(GoCell::new(Some(1))))) as usize; let __rhs = __range_key; (*a.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format_slice(&a)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range untyped".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a = Arc::new(GoCell::new(Some(vec![9 as u8, 9 as u8])));
        for __range_key in 0..((3 as u8) as u8) {
        { let __idx = (say(Arc::new(GoCell::new(Some(1))))) as usize; let __rhs = __range_key; (*a.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format_slice(&a)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range closure".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        let mut fs: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>>>> = Arc::new(GoCell::new(None));
        for (__range_b, __range_value) in vec![7i64, 8i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = (1) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        let t_closure_clone_closure_clone = t_closure_clone.clone(); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = fs.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        return { let __seq = { let __seq_holder = t_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *fs.lock().unwrap() = __slice_header; };
    }
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __f_holder = { let __seq = { let __seq_holder = fs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }));
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let none_closure_clone = none.clone(); r#try(
        Arc::new(GoCell::new(Some("range nil map".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        for (__range_b, __range_value) in vec![7i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __map_key = 1; let __map_value = Arc::new(GoCell::new(Some(__range_value.clone()))); (*none_closure_clone.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let none_closure_clone = none.clone(); r#try(
        Arc::new(GoCell::new(Some("range nil map empty".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        for (__range_b, __range_value) in Vec::<i64>::new().iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __map_key = 1; let __map_value = Arc::new(GoCell::new(Some(__range_value.clone()))); (*none_closure_clone.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range labeled".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        'outer: for (__range_b, __range_value) in vec![7i64, 8i64, 9i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        loop {
        continue 'outer
    }
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let show_closure_clone = show.clone(); let mut x_closure_clone = x.clone(); let zero_closure_clone = zero.clone(); r#try(
        Arc::new(GoCell::new(Some("split".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x_closure_clone = x_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        let mut q = Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
        {
            let __go_lhs_map_1 = m.clone();
            let __go_lhs_key_1 = { let __go_rhs_15 = Arc::new(GoCell::new(Some(say(Arc::new(GoCell::new(Some(1))))))); let __go_binary_value = { let __tmp_x = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*__go_rhs_15.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
            let __tmp_0 = say(Arc::new(GoCell::new(Some(5))));
            let __tmp_1 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }; let __tmp_y = (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y })));
            let __tmp_2 = { let __selector_holder = (*q.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            *(*q.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_0);
            (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
            *x_closure_clone.lock().unwrap() = Some(__tmp_2);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); let show_closure_clone = show.clone(); r#try(
        Arc::new(GoCell::new(Some("split entry".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
        let m_defer_captured = m.clone(); let show_defer_captured = Arc::new(GoCell::new((*show_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> () + Send + Sync> = show_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(Box::new(m_defer_captured.clone()) as Box<dyn Any + Send + Sync>)))
            )
        };
    }));
        let mut q = Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
        {
            let __go_lhs_map_0 = m.clone();
            let __go_lhs_key_0 = 1;
            let __go_lhs_map_2 = m.clone();
            let __go_lhs_key_2 = 2;
            let __tmp_0 = Arc::new(GoCell::new((*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_1 = 3;
            let __tmp_2 = Arc::new(GoCell::new((*q.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().map(|__go_field| __go_field.clone())));
            let __tmp_3 = 4;
            (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
            *(*q.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_1);
            (*__go_lhs_map_2.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_2, __tmp_2);
            *(*{ let __base = (*q.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_3);
        };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut b_closure_clone = b.clone(); let reset_closure_clone = reset.clone(); let t_closure_clone = t.clone(); r#try(
        Arc::new(GoCell::new(Some("range into its key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut b_closure_clone = b_closure_clone.clone();
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let reset_defer_captured = Arc::new(GoCell::new((*reset_closure_clone.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = reset_defer_captured.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
    }));
        for (__range_b, __range_value) in vec![7i64, 8i64, 9i64].iter().enumerate() {
        { let new_val = __range_b as i64; *b_closure_clone.lock().unwrap() = Some(new_val); };
        { let __idx = ({ let __v = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = __range_value; (*t_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
