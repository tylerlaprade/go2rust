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


// A slice of pointers whose element type's String has a pointer receiver:
// each pointee prints as text gives it, from a copy (#467). The pointers
// are copied out first, and the slice's lock released, since String can
// read the slice again.
fn format_slice_wrapped_text<T, C>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __elems: Option<std::vec::Vec<Arc<GoCell<Option<T>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().to_vec()) };
    match __elems {
        Some(s) => format_slice_wrapped_text_values(&s, text),
        None => "[]".to_string(),
    }
}

// A slice of slices of such pointers, [][]*T, row by row.
fn format_nested_slice_wrapped_text<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>, text: fn(&T) -> String) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Clone,
{
    let __rows: Option<std::vec::Vec<std::vec::Vec<Arc<GoCell<Option<T>>>>>> = { let guard = slice.lock().unwrap(); guard.as_ref().map(|s| s.as_ref().iter().map(|inner| inner.as_ref().to_vec()).collect::<std::vec::Vec<_>>()) };
    match __rows {
        Some(rows) => format!("[{}]", rows.iter().map(|row| format_slice_wrapped_text_values(row, text)).collect::<std::vec::Vec<_>>().join(" ")),
        None => "[]".to_string(),
    }
}

fn format_slice_wrapped_text_values<T: Clone>(slice: &[Arc<GoCell<Option<T>>>], text: fn(&T) -> String) -> String {
    let formatted: Vec<String> = slice.iter().map(|v| {
        let __pointee = (*v.lock().unwrap()).clone();
        match __pointee.as_ref() {
            Some(value) => text(value),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped_stringer<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_slice_wrapped_stringer_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}

fn format_slice_wrapped_stringer_values<T>(slice: &[Arc<GoCell<Option<T>>>]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| {
        let inner = v.lock().unwrap();
        match inner.as_ref() {
            Some(value) => value.to_string(),
            None => "<nil>".to_string(),
        }
    }).collect();
    format!("[{}]", formatted.join(" "))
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<node>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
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

fn go_any_eq(left: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, right: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    if Arc::ptr_eq(left, right) {
        let guard = left.lock().unwrap();
        return match guard.as_ref() {
            None => true,
            Some(value) => go_any_values_eq(value.as_ref(), value.as_ref()),
        };
    }
    let left_guard = left.lock().unwrap();
    let right_guard = right.lock().unwrap();
    match (left_guard.as_ref(), right_guard.as_ref()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(left), Some(right)) => go_any_values_eq(left.as_ref(), right.as_ref()),
    }
}

fn go_any_values_eq(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> bool {
    if left.type_id() != right.type_id() {
        return false;
    }
    if let Some(v) = left.downcast_ref::<i32>() { return right.downcast_ref::<i32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i64>() { return right.downcast_ref::<i64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i8>() { return right.downcast_ref::<i8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i16>() { return right.downcast_ref::<i16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u32>() { return right.downcast_ref::<u32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u64>() { return right.downcast_ref::<u64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u8>() { return right.downcast_ref::<u8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u16>() { return right.downcast_ref::<u16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<usize>() { return right.downcast_ref::<usize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<isize>() { return right.downcast_ref::<isize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f64>() { return right.downcast_ref::<f64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f32>() { return right.downcast_ref::<f32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<String>() { return right.downcast_ref::<String>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<&str>() { return right.downcast_ref::<&str>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<bool>() { return right.downcast_ref::<bool>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<char>() { return right.downcast_ref::<char>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<node>>>>() { return right.downcast_ref::<Arc<GoCell<Option<node>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(__go_eq) = go_registered_any_eq(left, right) { return __go_eq; }
    panic!("interface comparison with uncomparable dynamic type")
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
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<node>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<node>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<node>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    go_clone_registered_any(value)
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

fn __go_type_name(val: &(dyn Any + Send + Sync)) -> &'static str {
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
    if val.is::<Arc<GoCell<Option<node>>>>() { return "*main.node" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if let Some(__go_name) = go_registered_any_type_name(val) { return __go_name }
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

fn go_error_wrap(msg: String, wrapped: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Arc<dyn StdError + Send + Sync> {
    let many = wrapped.len() > 1;
    Arc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Arc<dyn StdError + Send + Sync>
}

fn go_errors_join(errs: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let errs: Vec<Arc<dyn StdError + Send + Sync>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Arc::new(GoWrapError { msg, wrapped: errs, many: true }) as Arc<dyn StdError + Send + Sync>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Arc<dyn StdError + Send + Sync>>) -> Vec<Arc<dyn StdError + Send + Sync>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Arc<dyn StdError + Send + Sync>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = Vec::new();
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target)),
        _ => false,
    }
}

#[derive(Clone, Default)]
pub struct node {
    pub next: Arc<GoCell<Option<node>>>,
    pub kids: Arc<GoCell<Option<Vec<Arc<GoCell<Option<node>>>>>>>,
    pub names: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<node>>>>>>>,
    pub then: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> Arc<GoCell<Option<node>>> + Send + Sync>>>>,
    pub err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
    pub any: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
    pub ch: GoChannel<Option<Arc<dyn StdError + Send + Sync>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.next.clone();
        let __go_clone_1_0 = { let __guard = self.kids.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.names.clone();
        let __go_clone_3_0 = { let __guard = self.then.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = self.err.clone();
        let __go_clone_5_0 = self.any.clone();
        let __go_clone_6_0 = self.ch.clone();
        Self {
            next: __go_clone_0_0,
            kids: __go_clone_1_0,
            names: __go_clone_2_0,
            then: __go_clone_3_0,
            err: __go_clone_4_0,
            any: __go_clone_5_0,
            ch: __go_clone_6_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", format_slice_wrapped(&self.kids));
        let __go_fmt_2 = format!("{}", format_map(&self.names));
        let __go_fmt_3 = format!("{}", "<func>");
        let __go_fmt_4 = format!("{}", match self.err.lock().unwrap().as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() });
        let __go_fmt_5 = format!("{}", match self.any.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5)
    }
}


pub type handler = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>;


#[derive(Debug, Clone, Default)]
pub struct list_(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for list_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone, Default)]
pub struct table_(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Vec<i64>>>>>>>>);

impl Display for table_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_map_nil(&self.0, "[]"))
    }
}


#[derive(Clone, Default)]
pub struct box__error {
    pub value: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
    pub next: Arc<GoCell<Option<box__error>>>,
    pub more: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>,
}

impl box__error {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.value.clone();
        let __go_clone_1_0 = self.next.clone();
        let __go_clone_2_0 = { let __guard = self.more.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
            more: __go_clone_2_0,
        }
    }
}

impl std::fmt::Display for box__error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.value.lock().unwrap().as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() });
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_2 = format!("{}", format_slice_wrapped_stringer(&self.more));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Clone, Default)]
pub struct box__ptr_node {
    pub value: Arc<GoCell<Option<node>>>,
    pub next: Arc<GoCell<Option<box__ptr_node>>>,
    pub more: Arc<GoCell<Option<Vec<Arc<GoCell<Option<node>>>>>>>,
}

impl box__ptr_node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.value.clone();
        let __go_clone_1_0 = self.next.clone();
        let __go_clone_2_0 = { let __guard = self.more.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
            more: __go_clone_2_0,
        }
    }
}

impl std::fmt::Display for box__ptr_node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.value.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_2 = format!("{}", format_slice_wrapped(&self.more));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Clone, Default)]
pub struct stack__error {
    pub items: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>,
}

impl stack__error {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for stack__error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice_wrapped_stringer(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct __ptrSlot_node {
    pub get: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<node>>> + Send + Sync>>>>,
    pub set: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> () + Send + Sync>>>>,
}

impl __ptrSlot_node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.get.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            get: __go_clone_0_0,
            set: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for __ptrSlot_node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) static first_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<node>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static second_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<node>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static hook: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static fails: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *first_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *second_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *fails.lock().unwrap() = None;
    *second_1.lock().unwrap() = Some(None);
    *hook.lock().unwrap() = Some(None);
    *fails.lock().unwrap() = None;
}


impl stack__error {
    pub fn push(&mut self, v: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, also: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) {
        let mut also = Arc::new(GoCell::new((*also.lock().unwrap()).clone()));
        { let new_val = { let __append_target = { let __append_target = self.items.clone(); let __append_value = { let __err_source = v.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __append_values: Vec<_> = { let __slice_holder = also.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) }; self.items = new_val; };
    }
}

pub fn pick__error(v: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, others: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> Arc<GoCell<Option<String>>> {
    let mut others = Arc::new(GoCell::new((*others.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __err = { let __err_handle = { let __err_source = v.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; let __type_name: &'static str = match __err.as_ref() { None => "<nil>", Some(__e) => if let Some(__wrap) = __e.downcast_ref::<GoWrapError>() { if __wrap.many { "*errors.joinError" } else { "*fmt.wrapError" } } else { "*errors.errorString" } }; __type_name }), format!("{}", ({ let __len = (*others.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }))))));
}

pub fn pick__slice_int(v: Arc<GoCell<Option<Vec<i64>>>>, others: Arc<GoCell<Option<Vec<Vec<i64>>>>>) -> Arc<GoCell<Option<String>>> {
    let mut v = Arc::new(GoCell::new((*v.lock().unwrap()).clone()));
    let mut others = Arc::new(GoCell::new((*others.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", "[]int"), format!("{}", ({ let __len = (*others.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }))))));
}

pub fn same__error(a: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, b: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool {
    return { let __left = a.clone(); let __right = b.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r), (None, None) => true, _ => false } }; __eq };
}

pub fn same__ptr_node(a: Arc<GoCell<Option<node>>>, b: Arc<GoCell<Option<node>>>) -> bool {
    return { let __left = a.clone(); let __right = b.clone(); let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none(); let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq };
}

pub fn three(n: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, Arc<GoCell<Option<Vec<i64>>>>) {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        return (Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)));
    }
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x == __tmp_y } {
        return (
            Arc::new(GoCell::new(Some(node { next: Default::default(), kids: Default::default(), names: Default::default(), then: Default::default(), err: Default::default(), any: Default::default(), ch: Default::default() }))),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("one".to_string()))))),
            Arc::new(GoCell::new(Some(vec![1i64])))
        );
    }
    return (
        Arc::new(GoCell::new(None)),
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("more".to_string()))))),
        Arc::new(GoCell::new(None))
    );
}

pub fn deferred(n: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut p: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut err_defer_captured = err.clone(); let mut p_defer_captured = p.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err_defer_captured = err_defer_captured.clone();
        let mut p_defer_captured = p_defer_captured.clone();
        if !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
        {
            let __tmp_0 = Arc::new(GoCell::new(None));
            let __tmp_1 = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("recovered".to_string())))));
            p_defer_captured = __tmp_0.clone();
            *err_defer_captured.lock().unwrap() = __tmp_1.lock().unwrap().take();
        };
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        {
        *p.lock().unwrap() = None;;
        *err.lock().unwrap() = None;;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (p.clone(), err.clone());
    }
    }
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x == __tmp_y } {
        std::panic::panic_any(Box::new("one".to_string()) as Box<dyn Any + Send + Sync>);
    }
        {
        { let new_val = Arc::new(GoCell::new(Some(node { next: Default::default(), kids: Default::default(), names: Default::default(), then: Default::default(), err: Default::default(), any: Default::default(), ch: Default::default() }))).clone(); p = new_val; };
        *err.lock().unwrap() = None;;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (p.clone(), err.clone());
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
            (p.clone(), err.clone())
        }
    }
}

pub fn each(f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>>) -> (Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut __rf_result_1_0: Arc<GoCell<Option<[Arc<GoCell<Option<node>>>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<node>))))));
    let mut __rf_result_1_1: Arc<GoCell<Option<[Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))))));
    let mut __rf_done_1_closure_clone = __rf_done_1.clone(); let __rf_result_1_0_closure_clone = __rf_result_1_0.clone(); let __rf_result_1_1_closure_clone = __rf_result_1_1.clone(); {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<node>>>, __rf_param_1_1: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>| -> bool {
        let mut __rf_done_1_closure_clone = __rf_done_1_closure_clone.clone();
        let (mut p, mut err) = (__rf_param_1_0.clone(), { let __tuple_value = Arc::new(GoCell::new(Some(({ let __v = (*__rf_param_1_1.lock().unwrap().as_ref().unwrap()).clone(); __v })))); __tuple_value });
        if { let __nil_result = (*p.lock().unwrap()).is_none(); __nil_result } {
        {
            { let __idx = (0) as usize; let __rhs = Default::default(); (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let __idx = (0) as usize; let __rhs = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; (*__rf_result_1_1_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
            { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
            return false;
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync>)))
        )
    };
    if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return (
            {
                let __seq = { let __seq_holder = __rf_result_1_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned };
                __seq[(0) as usize].clone()
            },
            { let __seq = { let __seq_holder = __rf_result_1_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }
        );
    }
    return (Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)));
}

pub fn takes(p: Arc<GoCell<Option<node>>>, s: Arc<GoCell<Option<Vec<i64>>>>, m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>, c: GoChannel<i64>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>, e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, u: Arc<GoCell<Option<usize>>>, rest: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    let mut rest = Arc::new(GoCell::new((*rest.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(format!("{} {} {} {} {} {} {} {} {} {}", format!("{}", { let __nil_result = (*p.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*s.lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", { let __nil_result = (*m.lock().unwrap()).is_none(); __nil_result }), format!("{}", c.is_nil()), format!("{}", { let __nil_result = (*f.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*e.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*a.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __nil_result = (*u.lock().unwrap()).is_none(); __nil_result }), format!("{}", ({ let __len = (*rest.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", format_slice_wrapped_stringer(&rest))))));
}

pub fn apply(h: handler, e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    if { let __nil_result = (*h.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(None));
    }
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
        )
    }
}

pub fn jumps(mut n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<node>>> {
    let mut last: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));

    let mut p: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
    'again: loop {
        let mut q: Arc<GoCell<Option<Vec<Arc<GoCell<Option<node>>>>>>> = Arc::new(GoCell::new(None));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = q.clone(); let __append_values = vec![p.clone(), Arc::new(GoCell::new(None))]; let mut __appended: Vec<Arc<GoCell<Option<node>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) })); *q.lock().unwrap() = __slice_header; };
        { let new_val = { let __seq = { let __seq_holder = q.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x % __tmp_y }) as usize].clone() }.clone(); last = new_val; };
        { let new_val = Arc::new(GoCell::new(Some(node { next: Default::default(), kids: Default::default(), names: Default::default(), then: Default::default(), err: Default::default(), any: Default::default(), ch: Default::default() }))).clone(); p = new_val; };
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        continue 'again;
    }
        return last.clone();
    };
    unreachable!()
}

fn main() {
    go_install_panic_exit();
    ::nil_in_every_place_hides::__go_init_all();

    __go_init_all();
    println!("{} {} {} {}", format!("{}", { let __slot_guard = first_1.lock().unwrap(); let __not_nil = __slot_guard.as_ref().map(|__ptr| (*__ptr.lock().unwrap()).is_some()).unwrap_or(false); !__not_nil }), format!("{}", { let __slot_guard = second_1.lock().unwrap(); let __not_nil = __slot_guard.as_ref().map(|__ptr| (*__ptr.lock().unwrap()).is_some()).unwrap_or(false); !__not_nil }), format!("{}", { let __nil_result = (*hook.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*fails.lock().unwrap()).is_none(); __nil_result }));
    for n in 0..((3) as i64) {
        let (mut p, mut err, mut s) = three(Arc::new(GoCell::new(Some(n))));
        let mut s = { let __slice_header = GoSliceHeader::go_slice_header(&s); Arc::new(GoCell::new(__slice_header)) };
        println!("{} {} {}", format!("{}", { let __nil_result = (*p.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __nil_result = (*s.lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }));
        let (mut q, __tmp_1) = deferred(Arc::new(GoCell::new(Some(n)))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
        println!("{} {}", format!("{}", { let __nil_result = (*q.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    }
    println!("{}", format!("{}", (*takes(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), GoChannel::<i64>::default(), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*takes(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), GoChannel::<i64>::default(), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None))])))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*takes(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), GoChannel::<i64>::default(), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("last".to_string()))))), Arc::new(GoCell::new(None))])))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", (*pick__error(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None))).lock().unwrap().as_ref().unwrap())), format!("{}", (*pick__error(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*pick__error(Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("x".to_string()))))), Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None))])))).lock().unwrap().as_ref().unwrap())), format!("{}", (*pick__slice_int(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", same__error(
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("a".to_string()))))),
        Arc::new(GoCell::new(None))
    )), format!("{}", same__error(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None)))), format!("{}", same__ptr_node({ let __arg_holder = first_1.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, Arc::new(GoCell::new(None)))));
    println!("{} {} {}", format!("{}", { let __text = match apply(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(None))).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match apply(Arc::new(GoCell::new(Some(Arc::new(move |e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))), Arc::new(GoCell::new(None))).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match apply(
        Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("kept".to_string())))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))),
        Arc::new(GoCell::new(None))
    ).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut n = Arc::new(GoCell::new(Some(node {
        next: Default::default(),
        kids: Arc::new(GoCell::new(None)),
        names: Arc::new(GoCell::new(None)),
        then: Default::default(),
        err: Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)),
        any: Arc::new(GoCell::new(None)),
        ch: Default::default(),
        ..Default::default()
    })));
    let mut unkeyed = Arc::new(GoCell::new(Some(node {
        next: Default::default(),
        kids: Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None::<node>)), Arc::new(GoCell::new(None::<node>))]))),
        names: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<node>>>>::from([("a".to_string(), Arc::new(GoCell::new(None)))])))),
        then: Default::default(),
        err: Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)),
        any: Arc::new(GoCell::new(None)),
        ch: Default::default(),
        ..Default::default()
    })));
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).kids.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).names.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).then.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).err.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*(*n.lock().unwrap().as_ref().unwrap()).any.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __channel = (*n.lock().unwrap().as_ref().unwrap()).ch.clone(); __channel }.is_nil()), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*unkeyed.lock().unwrap().as_ref().unwrap()).kids.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*unkeyed.lock().unwrap().as_ref().unwrap()).names.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })));
    let mut b = Arc::new(GoCell::new(Some(box__error { value: Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), next: Default::default(), more: Arc::new(GoCell::new(None)), ..Default::default() })));
    let mut c = Arc::new(GoCell::new(Some(box__ptr_node { value: Default::default(), next: Default::default(), more: Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None::<node>))]))), ..Default::default() })));
    {
        let __tmp_0 = None;
        let __tmp_1 = Arc::new(GoCell::new(None));
        *(*b.lock().unwrap().as_ref().unwrap()).value.lock().unwrap() = __tmp_0;
        (*c.lock().unwrap().as_mut().unwrap()).next = __tmp_1.clone();
    };
    println!("{} {} {} {} {}", format!("{}", { let __nil_target = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*b.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*b.lock().unwrap().as_ref().unwrap()).more.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*c.lock().unwrap().as_ref().unwrap()).value.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*c.lock().unwrap().as_ref().unwrap()).more.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })));
    println!("{} {} {} {}", format!("{}", ({ let __len = (*Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))]))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some([Vec::nil(), vec![1i64]]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.len()), format!("{}", ({ let __len = (*Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>::from([(GoAnyKey(None, 0), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)))])))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", format_any_slice(&Arc::new(GoCell::new(Some(vec![Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new(GoNilAny) as Box<dyn Any + Send + Sync>]))))));
    {
        let __tmp_0 = n.clone();
        let __tmp_1 = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("set".to_string())))));
        (*n.lock().unwrap().as_mut().unwrap()).next = __tmp_0.clone();
        *(*n.lock().unwrap().as_ref().unwrap()).err.lock().unwrap() = __tmp_1.lock().unwrap().take();
    };
    {
        let __tmp_0 = Arc::new(GoCell::new(None));
        let __tmp_1 = None;
        (*(*n.lock().unwrap().as_ref().unwrap()).next.lock().unwrap().as_mut().unwrap()).next = __tmp_0.clone();
        *(*n.lock().unwrap().as_ref().unwrap()).err.lock().unwrap() = __tmp_1;
    };
    println!("{} {}", format!("{}", { let __nil_target = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match (*n.lock().unwrap().as_ref().unwrap()).err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut p: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));let mut q: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
    {
        let __tmp_0 = Arc::new(GoCell::new(None));
        let __tmp_1 = n.clone();
        p = __tmp_0.clone();
        q = __tmp_1.clone();
    };
    {
        let __tmp_0 = q.clone();
        let __tmp_1 = Arc::new(GoCell::new(None));
        p = __tmp_0.clone();
        q = __tmp_1.clone();
    };
    println!("{} {}", format!("{}", { let __left = p.clone(); let __right = n.clone(); let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none(); let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }), format!("{}", { let __nil_result = (*q.lock().unwrap()).is_none(); __nil_result }));
    { let new_val = n.clone().clone(); *first_1.lock().unwrap() = Some(new_val); };
    let mut pp = Arc::new(GoCell::new(Some(__ptrSlot_node {
        get: Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<node>>> {
        { let __global_ptr = (*first_1.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<node>>> + Send + Sync>))),
        set: Arc::new(GoCell::new(Some(Arc::new(move |__slot_v1: Arc<GoCell<Option<node>>>| {
        { let new_val = __slot_v1.clone(); *first_1.lock().unwrap() = Some(new_val); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> () + Send + Sync>))),
        ..Default::default()
    })));
    { let __f_holder = (*pp.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(None))) };
    println!("{}", format!("{}", { let __slot_guard = first_1.lock().unwrap(); let __not_nil = __slot_guard.as_ref().map(|__ptr| (*__ptr.lock().unwrap()).is_some()).unwrap_or(false); !__not_nil }));
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<Vec<i64>>>>>::from([(GoAnyKey(None, 0), Arc::new(GoCell::new(None))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new("a".to_string()) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(vec![1i64]))))]))));
    { let __map_key = GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new("b".to_string()) as Box<dyn Any + Send + Sync>)))); let __map_value = Arc::new(GoCell::new(None)); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = GoAnyKey(None, 0); let __map_value = { let __slice = { let __map_holder = m.clone(); let __lookup_key = &GoAnyKey(None, 0); let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_value = 5; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_handle = m.clone(); let __delete_key = &GoAnyKey(None, 0); let mut __map_guard = __map_handle.lock().unwrap(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
    println!("{} {}", format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __nil_result = (*{ let __map = { let __map_holder = m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new("b".to_string()) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }));
    let mut t = Arc::new(GoCell::new(Some(table_(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<i64>>>>>::from([("x".to_string(), Arc::new(GoCell::new(None)))]))))))));
    {
        let __go_lhs_map_0 = { let __named_map = t.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }.clone();
        let __go_lhs_key_0 = "x".to_string();
        let __go_lhs_map_1 = { let __named_map = t.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }.clone();
        let __go_lhs_key_1 = "y".to_string();
        let __tmp_0 = Arc::new(GoCell::new(Some(vec![1i64])));
        let __tmp_1 = Arc::new(GoCell::new(None));
        (*__go_lhs_map_0.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_0, __tmp_0);
        (*__go_lhs_map_1.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__go_lhs_key_1, __tmp_1);
    };
    let mut l: Arc<GoCell<Option<list_>>> = Arc::new(GoCell::new(None));
    { let new_val = { let __base = { let __named_slice = l.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.push(1); Arc::new(GoCell::new(Some(list_(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *l.lock().unwrap() = __moved_val; };
    *l.lock().unwrap() = Some(Default::default());
    println!("{} {}", format!("{}", format_map_nil(&{ let __named_map = t.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map }, "[]")), format!("{}", { let __slice_holder = { let __named_slice = l.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); let __nil = (*__slice_guard).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil }));
    let mut ch = GoChannel::<Option<Arc<dyn StdError + Send + Sync>>>::new_buffered(3 as usize);
    { let __send_chan = &ch; let __send_value = None; __send_chan.send(__send_value); }
    { let __send_chan = &ch; let __send_value = { let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("sent".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; __send_chan.send(__send_value); }
    {
    let __go_select_channel_0 = ch.clone();
    let mut __go_select_value_0 = Some(None);
    loop {
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            break;
        }
        break;
    }
    }
    println!("{} {} {}", format!("{}", { let __text = match (ch.recv().unwrap_or_default()).as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (ch.recv().unwrap_or_default()).as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (ch.recv().unwrap_or_default()).as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut s: Arc<GoCell<Option<stack__error>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = s.clone(); let __recv_ptr: *mut stack__error = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut stack__error }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(None)), Arc::new(GoCell::new(Some(vec![])))); __result };
    { let __recv = s.clone(); let __recv_ptr: *mut stack__error = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut stack__error }; let __result = unsafe { &mut *__recv_ptr }.push(
        Arc::new(GoCell::new(None)),
        Arc::new(GoCell::new(Some(vec![
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("pushed".to_string()))))),
        ]))),
    ); __result };
    println!("{}", format!("{}", { let __slice_field = (*s.lock().unwrap().as_ref().unwrap()).items.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_wrapped_stringer_values(&(*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).items.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }));
    let n_closure_clone = n.clone(); let (mut __go_mv_1_0, mut __go_mv_1_1) = each(Arc::new(GoCell::new(Some(Arc::new(move |r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync>>>>| {
        let _ = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                n_closure_clone.clone(),
                Arc::new(GoCell::new(None))
            )
        } && {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(None)),
                Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("from the range".to_string())))))
            )
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>))));
    println!("{} {}", format!("{}", { let __text = match { let __pointee = (*__go_mv_1_0.lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match __go_mv_1_1.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    println!("{} {}", format!("{}", { let __nil_result = (*jumps(Arc::new(GoCell::new(Some(3)))).lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_result = (*jumps(Arc::new(GoCell::new(Some(2)))).lock().unwrap()).is_some(); __nil_result }));
    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any(format!("{}", None));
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
    let mut wrapped = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<node>>>>("*main.node", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<node>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(None::<node>)).clone()) as Box<dyn Any + Send + Sync> })));
    { let __go_print_arg_1 = Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __type_name = match wrapped.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __text = match Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }))))); let __go_print_value = println!("{} {} {}", format!("{}", { let __nil_result = (*wrapped.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", go_any_eq(&wrapped, &Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<node>>>>("*main.node", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<node>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<node>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(None::<node>)).clone()) as Box<dyn Any + Send + Sync> }))))), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    println!("{} {}", format!("{}", nil_in_every_place_hides::sum(nil_in_every_place_hides::make(Arc::new(GoCell::new(Some(4)))))), format!("{}", (*nil_in_every_place_hides::local(Arc::new(GoCell::new(Some("a".to_string())))).lock().unwrap().as_ref().unwrap())));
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


impl GoValueClone for box__error {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for box__ptr_node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for stack__error {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for __ptrSlot_node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
