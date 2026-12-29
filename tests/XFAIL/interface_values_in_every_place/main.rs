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
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<cell__int>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<cell__string>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<level>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<[i64; 3]>() {
        format_slice_values(&v[..])
    } else if let Some(v) = value.downcast_ref::<level>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<name_>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
    if let Some(v) = left.downcast_ref::<AnonymousStruct1>() { return right.downcast_ref::<AnonymousStruct1>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<cell__int>>>>() { return right.downcast_ref::<Arc<GoCell<Option<cell__int>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<cell__string>>>>() { return right.downcast_ref::<Arc<GoCell<Option<cell__string>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<level>>>>() { return right.downcast_ref::<Arc<GoCell<Option<level>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return right.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() { return right.downcast_ref::<Arc<GoCell<Option<wrapped>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<[i64; 3]>() { return right.downcast_ref::<[i64; 3]>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<level>() { return right.downcast_ref::<level>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<name_>() { return right.downcast_ref::<name_>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    panic!("interface comparison with uncomparable dynamic type")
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
    if value.is::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>() { go_any_key_unhashable(map_is_empty, "func() int"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[string]int"); }
    if value.is::<Arc<GoCell<Option<Vec<String>>>>>() { go_any_key_unhashable(map_is_empty, "[]string"); }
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
    if let Some(v) = left.downcast_ref::<AnonymousStruct1>() { let r = right.downcast_ref::<AnonymousStruct1>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<cell__int>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<cell__int>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<cell__int>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<cell__string>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<cell__string>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<cell__string>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<level>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<level>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<level>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<strings::builder::Builder>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<wrapped>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<wrapped>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<[i64; 3]>() { let r = right.downcast_ref::<[i64; 3]>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<level>() { let r = right.downcast_ref::<level>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<name_>() { let r = right.downcast_ref::<name_>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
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

/// Orders two values of a type by its Ord, or by its PartialOrd when it has
/// none, as a struct with a float field has, or panics for a type with
/// neither. Two values that PartialOrd can't order, as one holding a NaN,
/// order by their text.
/// Method lookup takes the impl on the fewest references first.
struct GoAnyCmpProbe<'a, T>(&'a T, &'a T);

trait GoAnyCmpByOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: Ord> GoAnyCmpByOrd for &&GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { self.0.cmp(self.1) }
}

#[allow(dead_code)]
trait GoAnyCmpByPartialOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: PartialOrd + std::fmt::Debug> GoAnyCmpByPartialOrd for &GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering {
        // A value holding a NaN orders by its text, so it stays apart from
        // one of numbers.
        self.0.partial_cmp(self.1).unwrap_or_else(|| format!("{:?}", self.0).cmp(&format!("{:?}", self.1)))
    }
}

#[allow(dead_code)]
trait GoAnyCmpUnordered {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T> GoAnyCmpUnordered for GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { panic!("runtime error: hash of unhashable type") }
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
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<cell__int>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<cell__string>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<level>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[i64; 3]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<level>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<name_>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

struct GoPointerError<T> {
    handle: Arc<GoCell<Option<T>>>,
}

impl<T> GoPointerError<T> {
    fn new(handle: Arc<GoCell<Option<T>>>) -> Self { Self { handle } }
}

impl<T: std::fmt::Display> std::fmt::Display for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.handle.lock().unwrap();
        match guard.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => Ok(()),
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Debug for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl<T: std::fmt::Display + Send + Sync + 'static> std::error::Error for GoPointerError<T> {}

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
    if val.is::<AnonymousStruct1>() { return "struct {}" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>() { return "func() int" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "map[string]int" }
    if val.is::<Arc<GoCell<Option<Vec<String>>>>>() { return "[]string" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "[]int" }
    if val.is::<Arc<GoCell<Option<cell__int>>>>() { return "*main.cell[int]" }
    if val.is::<Arc<GoCell<Option<cell__string>>>>() { return "*main.cell[string]" }
    if val.is::<Arc<GoCell<Option<level>>>>() { return "*main.level" }
    if val.is::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return "*strings.Builder" }
    if val.is::<Arc<GoCell<Option<wrapped>>>>() { return "*main.wrapped" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<[i64; 3]>() { return "[3]int" }
    if val.is::<level>() { return "main.level" }
    if val.is::<name_>() { return "main.name" }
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
        if let Some(__v) = e.downcast_ref::<wrapped>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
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
        if let Some(__v) = e.downcast_ref::<wrapped>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<name_>(), target.downcast_ref::<name_>()) { return __a == __b; }
    false
}

#[derive(Debug)]
pub struct level(pub Arc<GoCell<Option<i64>>>);

impl Clone for level {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        level(Arc::new(GoCell::new(__value)))
    }
}

impl Default for level {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for level {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        if go_format_hidden_active() {
            return write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap());
        }
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for level {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for level {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for level {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<level> for i64 {
    fn eq(&self, other: &level) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<level> for i64 {
    fn partial_cmp(&self, other: &level) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for level {
    type Output = level;
    fn add(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for level {
    type Output = level;
    fn add(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<level> for i64 {
    type Output = level;
    fn add(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for level {
    type Output = level;
    fn sub(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for level {
    type Output = level;
    fn sub(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<level> for i64 {
    type Output = level;
    fn sub(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for level {
    type Output = level;
    fn mul(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for level {
    type Output = level;
    fn mul(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<level> for i64 {
    type Output = level;
    fn mul(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for level {
    type Output = level;
    fn div(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for level {
    type Output = level;
    fn div(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<level> for i64 {
    type Output = level;
    fn div(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for level {
    type Output = level;
    fn neg(self) -> level {
        level(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for level {
    type Output = level;
    fn rem(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for level {
    type Output = level;
    fn rem(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<level> for i64 {
    type Output = level;
    fn rem(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for level {
    type Output = level;
    fn bitand(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for level {
    type Output = level;
    fn bitand(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<level> for i64 {
    type Output = level;
    fn bitand(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for level {
    type Output = level;
    fn bitor(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for level {
    type Output = level;
    fn bitor(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<level> for i64 {
    type Output = level;
    fn bitor(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for level {
    type Output = level;
    fn bitxor(self, other: Self) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for level {
    type Output = level;
    fn bitxor(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<level> for i64 {
    type Output = level;
    fn bitxor(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for level {
    type Output = level;
    fn not(self) -> level {
        level(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for level {
    type Output = level;
    fn shl(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for level {
    type Output = level;
    fn shl(self, other: i32) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for level {
    type Output = level;
    fn shl(self, other: i8) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for level {
    type Output = level;
    fn shl(self, other: i16) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for level {
    type Output = level;
    fn shl(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for level {
    type Output = level;
    fn shl(self, other: u32) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for level {
    type Output = level;
    fn shl(self, other: u8) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for level {
    type Output = level;
    fn shl(self, other: u16) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for level {
    type Output = level;
    fn shl(self, other: u64) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for level {
    type Output = level;
    fn shl(self, other: usize) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for level {
    type Output = level;
    fn shr(self, other: level) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for level {
    type Output = level;
    fn shr(self, other: i32) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for level {
    type Output = level;
    fn shr(self, other: i8) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for level {
    type Output = level;
    fn shr(self, other: i16) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for level {
    type Output = level;
    fn shr(self, other: i64) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for level {
    type Output = level;
    fn shr(self, other: u32) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for level {
    type Output = level;
    fn shr(self, other: u8) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for level {
    type Output = level;
    fn shr(self, other: u16) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for level {
    type Output = level;
    fn shr(self, other: u64) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for level {
    type Output = level;
    fn shr(self, other: usize) -> level {
        level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for level {}

impl Ord for level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct name_(pub Arc<GoCell<Option<String>>>);

impl Clone for name_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        name_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for name_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for name_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for name_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for name_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for name_ {}

impl Ord for name_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for name_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for name_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for name_ {
    type Output = name_;
    fn add(self, other: Self) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for name_ {
    type Output = name_;
    fn add(self, other: String) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for name_ {
    type Output = name_;
    fn add(self, other: &str) -> name_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        name_(Arc::new(GoCell::new(Some(__joined))))
    }
}


pub trait maker: std::fmt::Display + Any {
    fn __go_clone_box_maker(&self) -> Box<dyn maker + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_maker(&self, other: &(dyn maker + Send + Sync)) -> bool;
    fn of(&self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn maker + Send + Sync> {
    fn clone(&self) -> Self {
        maker::__go_clone_box_maker(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct repeater {
    pub word: Arc<GoCell<Option<String>>>,
}

impl repeater {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.word.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            word: __go_clone_0_0,
        }
    }
}


impl Default for repeater {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            word: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for repeater {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.word.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for repeater {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.word.lock().unwrap().as_ref().cloned() }; let __right = { other.word.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for repeater {}

impl PartialOrd for repeater {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for repeater {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.word.lock().unwrap().as_ref().cloned() };
            let __right = { other.word.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


pub trait holder__string: std::fmt::Display + Any {
    fn __go_clone_box_holder__string(&self) -> Box<dyn holder__string + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_holder__string(&self, other: &(dyn holder__string + Send + Sync)) -> bool;
    fn get(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn holder__string + Send + Sync> {
    fn clone(&self) -> Self {
        holder__string::__go_clone_box_holder__string(self.as_ref())
    }
}

pub trait holder__level: std::fmt::Display + Any {
    fn __go_clone_box_holder__level(&self) -> Box<dyn holder__level + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_holder__level(&self, other: &(dyn holder__level + Send + Sync)) -> bool;
    fn get(&self) -> Arc<GoCell<Option<level>>>;
}

impl Clone for Box<dyn holder__level + Send + Sync> {
    fn clone(&self) -> Self {
        holder__level::__go_clone_box_holder__level(self.as_ref())
    }
}

pub trait holder__int: std::fmt::Display + Any {
    fn __go_clone_box_holder__int(&self) -> Box<dyn holder__int + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_holder__int(&self, other: &(dyn holder__int + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn holder__int + Send + Sync> {
    fn clone(&self) -> Self {
        holder__int::__go_clone_box_holder__int(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct cell__int {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl cell__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for cell__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for cell__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for cell__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for cell__int {}

impl PartialOrd for cell__int {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for cell__int {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.v.lock().unwrap().as_ref().cloned() };
            let __right = { other.v.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct cell__level {
    pub v: Arc<GoCell<Option<level>>>,
}

impl cell__level {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for cell__level {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(level(Arc::new(GoCell::new(Some(0)))))));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for cell__level {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __hidden = (*self.v.lock().unwrap().as_ref().unwrap()).0.clone(); let __hidden_value = (*__hidden.lock().unwrap().as_ref().unwrap()).clone(); format!("{}", __hidden_value) });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for cell__level {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for cell__level {}

impl PartialOrd for cell__level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for cell__level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.v.lock().unwrap().as_ref().cloned() };
            let __right = { other.v.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct cell__string {
    pub v: Arc<GoCell<Option<String>>>,
}

impl cell__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for cell__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for cell__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for cell__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for cell__string {}

impl PartialOrd for cell__string {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for cell__string {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.v.lock().unwrap().as_ref().cloned() };
            let __right = { other.v.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone, Default)]
pub struct wrapped {
    pub inner: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
}

impl wrapped {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.inner.clone();
        Self {
            inner: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for wrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl std::fmt::Debug for wrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
impl PartialEq for wrapped {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.inner.lock().unwrap().as_ref().cloned() }; let __right = { other.inner.lock().unwrap().as_ref().cloned() }; match (__left.as_ref(), __right.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }
        )
    }
}

impl Eq for wrapped {}

impl PartialOrd for wrapped {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for wrapped {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.inner.lock().unwrap().as_ref().cloned() };
            let __right = { other.inner.lock().unwrap().as_ref().cloned() };
            let __ord = match (__left.as_ref(), __right.as_ref()) {
                (Some(__l), Some(__r)) => if std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r) { std::cmp::Ordering::Equal } else { (__l.to_string(), std::ptr::addr_of!(**__l) as *const () as usize).cmp(&(__r.to_string(), std::ptr::addr_of!(**__r) as *const () as usize)) },
                (__l, __r) => __l.is_some().cmp(&__r.is_some()),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


impl level {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("level {}", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())))))
    }
}

impl name_ {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "bad ".to_string(), (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for name_ {}


impl repeater {
    pub fn of(&self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        strings::repeat(Arc::new(GoCell::new(Some({ let __selector_holder = self.word.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }
}

impl maker for repeater {
    fn of(&self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        repeater::of(self, n)
    }
    fn __go_clone_box_maker(&self) -> Box<dyn maker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn maker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_maker(&self, other: &(dyn maker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<repeater>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct repeaterPtr(pub Arc<GoCell<Option<repeater>>>);

impl std::fmt::Display for repeaterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl maker for repeaterPtr {
    fn of(&self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const repeater = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const repeater };
        let __recv = unsafe { &*__recv_ptr };
        repeater::of(__recv, n)
    }
    fn __go_clone_box_maker(&self) -> Box<dyn maker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn maker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_maker(&self, other: &(dyn maker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<repeaterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl cell__int {
    pub fn get(&self) -> i64 {
        return (*self.v.lock().unwrap().as_ref().unwrap());
    }
}

impl holder__int for cell__int {
    fn get(&self) -> i64 {
        cell__int::get(self)
    }
    fn __go_clone_box_holder__int(&self) -> Box<dyn holder__int + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__int + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_holder__int(&self, other: &(dyn holder__int + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__int>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct cell__intPtr(pub Arc<GoCell<Option<cell__int>>>);

impl std::fmt::Display for cell__intPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl holder__int for cell__intPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const cell__int = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const cell__int };
        let __recv = unsafe { &*__recv_ptr };
        cell__int::get(__recv)
    }
    fn __go_clone_box_holder__int(&self) -> Box<dyn holder__int + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__int + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_holder__int(&self, other: &(dyn holder__int + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__intPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl cell__level {
    pub fn get(&self) -> Arc<GoCell<Option<level>>> {
        return Arc::new(GoCell::new(Some(level(Arc::new(GoCell::new(Some({ let __named_value = (*(*self.v.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value })))))));
    }
}

impl holder__level for cell__level {
    fn get(&self) -> Arc<GoCell<Option<level>>> {
        cell__level::get(self)
    }
    fn __go_clone_box_holder__level(&self) -> Box<dyn holder__level + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__level + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_holder__level(&self, other: &(dyn holder__level + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__level>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct cell__levelPtr(pub Arc<GoCell<Option<cell__level>>>);

impl std::fmt::Display for cell__levelPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl holder__level for cell__levelPtr {
    fn get(&self) -> Arc<GoCell<Option<level>>> {
        let __recv_ptr: *const cell__level = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const cell__level };
        let __recv = unsafe { &*__recv_ptr };
        cell__level::get(__recv)
    }
    fn __go_clone_box_holder__level(&self) -> Box<dyn holder__level + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__level + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_holder__level(&self, other: &(dyn holder__level + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__levelPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl cell__string {
    pub fn get(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.v.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl holder__string for cell__string {
    fn get(&self) -> Arc<GoCell<Option<String>>> {
        cell__string::get(self)
    }
    fn __go_clone_box_holder__string(&self) -> Box<dyn holder__string + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__string + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_holder__string(&self, other: &(dyn holder__string + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__string>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct cell__stringPtr(pub Arc<GoCell<Option<cell__string>>>);

impl std::fmt::Display for cell__stringPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl holder__string for cell__stringPtr {
    fn get(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const cell__string = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const cell__string };
        let __recv = unsafe { &*__recv_ptr };
        cell__string::get(__recv)
    }
    fn __go_clone_box_holder__string(&self) -> Box<dyn holder__string + Send + Sync> {
        Box::new(self.clone()) as Box<dyn holder__string + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_holder__string(&self, other: &(dyn holder__string + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<cell__stringPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wrapped {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "wrapped ".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", self.inner.lock().unwrap().as_ref().unwrap())))).lock().unwrap().as_ref().unwrap())))));
    }

    pub fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __err_source = { let __field = self.inner.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
    }
}

impl StdError for wrapped {}


pub fn hold__level(v: Arc<GoCell<Option<level>>>) -> Arc<GoCell<Option<Box<dyn holder__level + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Box::new(cell__levelPtr(Arc::new(GoCell::new(Some(cell__level { v: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone())) as Box<dyn holder__level + Send + Sync>)))
}

pub fn hold__string(v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Box<dyn holder__string + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Box::new(cell__stringPtr(Arc::new(GoCell::new(Some(cell__string { v: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone())) as Box<dyn holder__string + Send + Sync>)))
}

pub fn hold__int(v: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn holder__int + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Box::new(cell__intPtr(Arc::new(GoCell::new(Some(cell__int { v: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }))).clone())) as Box<dyn holder__int + Send + Sync>)))
}

pub fn describe(mut v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
        let v = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "nil ".to_string()), format!("{}", { let __nil_result = (*v.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let mut v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let mut guard = v.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); };
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "int ".to_string()), format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        let mut p = v.clone();;
        { let __rhs = ("!".to_string()); (*p.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
        return Arc::new(GoCell::new(Some(format!("{}{}", "string ".to_string(), { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<name_>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<wrapped>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<name_>>>>()).is_some() {
        let v = if let Some(__err_handle) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()) { { let __err_source = __err_handle; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) } } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<name_>()) { Arc::new(GoCell::new(Some(Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync>))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<wrapped>>>>()) { Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<name_>>>>()) { Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))) } else { unreachable!("type switch error case matched no error payload") };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", "error ".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", v.lock().unwrap().as_ref().unwrap())))).lock().unwrap().as_ref().unwrap())))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<level>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<level>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>()).is_some() {
        let v: Arc<GoCell<Option<fmt_Stringer>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<fmt_Stringer>()) { Arc::new(GoCell::new(Some(typed_val.clone()))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<level>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display(typed_val.clone())))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<level>>>>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display_cell(typed_val.clone())))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>()) { Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_text_cell(typed_val.clone(), strings::builder::Builder::__go_pointer_text)))) } else { Arc::new(GoCell::new(None)) };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", "stringer ".to_string(), (*(*v.lock().unwrap().as_ref().unwrap()).string().lock().unwrap().as_ref().unwrap())))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>()).is_some() {
        let v = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}", { let __type_name = match v.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>()).is_some() {
        let v = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "func ".to_string()), format!("{}", {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = v.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<cell__stringPtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<cell__string>>>>()).is_some() {
        let v: Arc<GoCell<Option<Box<dyn holder__string + Send + Sync>>>> = if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<cell__stringPtr>()) {
            Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn holder__string + Send + Sync>)))
        } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<cell__string>>>>()) {
            Arc::new(GoCell::new(Some(Box::new(cell__stringPtr(typed_val.clone())) as Box<dyn holder__string + Send + Sync>)))
        } else {
            panic!("type switch interface case condition matched no concrete implementor")
        };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", "holder ".to_string(), (*{ let __recv = (*v.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }.lock().unwrap().as_ref().unwrap())))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<cell__int>>>>()).is_some() {
        let v = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<cell__int>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        { let __target = (*v.lock().unwrap().as_ref().unwrap()).v.clone(); let __rhs = 2; let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() * __rhs); };;
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "cell ".to_string()), format!("{}", { let __recv = v.clone(); let __recv_ptr: *const cell__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const cell__int }; let __result = unsafe { &*__recv_ptr }.get(); __result })))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<[i64; 3]>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<[i64; 3]>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let __idx = (0) as usize; let __rhs = 9; (*v.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };;
        return Arc::new(GoCell::new(Some(format!("{}", format!("{}", format_slice(&v))))));;
    } else {
        let v = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("other {}", { let __type_name = match v.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }))));;
    }
    }
    unreachable!();
}

pub fn kind__int(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let got = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("T {}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>()).is_some() {
        let got = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        let mut got = { let __slice_header = GoSliceHeader::go_slice_header(&got); Arc::new(GoCell::new(__slice_header)) };
        return Arc::new(GoCell::new(Some(format!("list of T {}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })))));;
    }
    }
    Arc::new(GoCell::new(Some("neither".to_string())))
}

pub fn kind__string(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
    if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let got = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("T {}", { let __v = (*got.lock().unwrap().as_ref().unwrap()).clone(); __v }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>()).is_some() {
        let got = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        let mut got = { let __slice_header = GoSliceHeader::go_slice_header(&got); Arc::new(GoCell::new(__slice_header)) };
        return Arc::new(GoCell::new(Some(format!("list of T {}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })))));;
    }
    }
    Arc::new(GoCell::new(Some("neither".to_string())))
}

pub fn kind__error(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
    if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<name_>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<wrapped>>>>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<name_>>>>()).is_some() {
        let got = if let Some(__err_handle) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()) { { let __err_source = __err_handle; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) } } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<name_>()) { Arc::new(GoCell::new(Some(Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync>))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<wrapped>>>>()) { Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))) } else if let Some(typed_val) = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<name_>>>>()) { Arc::new(GoCell::new(Some(Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync>))) } else { unreachable!("type switch error case matched no error payload") };
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("T {}", { let __text = match got.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>>()).is_some() {
        let got = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        let mut got = { let __slice_header = GoSliceHeader::go_slice_header(&got); Arc::new(GoCell::new(__slice_header)) };
        return Arc::new(GoCell::new(Some(format!("list of T {}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })))));;
    }
    }
    Arc::new(GoCell::new(Some("neither".to_string())))
}

pub fn kind__any(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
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
    if (!_ts_is_nil && _ts_val.is_some()) {
        let got = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("T {}", { let __text = match got.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Vec<Box<dyn Any + Send + Sync>>>()).is_some() {
        let got = Arc::new(GoCell::new({ let __case_slice = _ts_val.and_then(|__v| __v.downcast_ref::<Vec<Box<dyn Any + Send + Sync>>>()).unwrap().clone(); if __case_slice.is_nil() { None } else { Some(__case_slice) } }));
        std::mem::drop(_ts_guard);
        let mut got = { let __slice_header = GoSliceHeader::go_slice_header(&got); Arc::new(GoCell::new(__slice_header)) };
        return Arc::new(GoCell::new(Some(format!("list of T {}", ({ let __len = (*got.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })))));;
    }
    }
    Arc::new(GoCell::new(Some("neither".to_string())))
}

pub fn chain(mut v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    let mut out = Arc::new(GoCell::new(Some("".to_string())));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x < __tmp_y } {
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
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let new_val = Box::new({ let __v = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; *v.lock().unwrap() = Some(new_val); };;
        { let __rhs = ("i".to_string()); (*out.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        { let new_val = Box::new(Arc::new(GoCell::new(Some(vec![({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v })]))).clone()) as Box<dyn Any + Send + Sync>; *v.lock().unwrap() = Some(new_val); };;
        { let __rhs = ("s".to_string()); (*out.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Vec<String>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        let mut x = { let __slice_header = GoSliceHeader::go_slice_header(&x); Arc::new(GoCell::new(__slice_header)) };
        *v.lock().unwrap() = None;;
        { let __rhs = ("l".to_string()); (*out.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
    } else {
        let x = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        { let __rhs = ("n".to_string()); (*out.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };;
    }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __owned = out.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn caught(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut r = go_recover();
        print!("{} {}\n", format!("{}", { let __type_name = match r.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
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

pub fn same(a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, b: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    return go_any_eq(&a, &b);
}

pub fn panics(panicked: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<String>>> {
    let mut panic = Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "no panic ".to_string(), { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)));
    return {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = panic.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", format!("{}", { let __v = (*panicked.lock().unwrap().as_ref().unwrap()).clone(); __v })); __arg_value })))
        )
    };
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(name_(Arc::new(GoCell::new(Some("x".to_string()))))) as Arc<dyn StdError + Send + Sync>)));
    let mut s: Arc<GoCell<Option<fmt_Stringer>>> = Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display(level(Arc::new(GoCell::new(Some(3 as i64))))))));
    let mut m: Arc<GoCell<Option<Box<dyn maker + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(repeater { word: Arc::new(GoCell::new(Some("ab".to_string()))), ..Default::default() }) as Box<dyn maker + Send + Sync>)));
    let mut h: Arc<GoCell<Option<Box<dyn holder__level + Send + Sync>>>> = hold__level(Arc::new(GoCell::new(Some(level(Arc::new(GoCell::new(Some(5 as i64)))))))).clone();
    { let __go_print_arg_1 = { let __recv = (*m.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.of(Arc::new(GoCell::new(Some(2)))); __result }; let __go_print_arg_2 = { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }; let __go_print_arg_3 = panics(Arc::new(GoCell::new(Some(true)))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __text = match e.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", match s.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_3.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut errs = Arc::new(GoCell::new(Some(vec![
        Arc::new(GoCell::new(Some(Arc::new(name_(Arc::new(GoCell::new(Some("a".to_string()))))) as Arc<dyn StdError + Send + Sync>))),
        Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)),
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("b".to_string()))))),
        Arc::new(GoCell::new(Some(Arc::new(wrapped { inner: { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, ..Default::default() }) as Arc<dyn StdError + Send + Sync>))),
    ])));
    { let __go_print_arg_4 = Arc::new(GoCell::new(Some(({ let __len = (*errs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); let __go_print_arg_5 = Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __seq = { let __seq_holder = errs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = e.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))); let __go_print_value = println!("{} {} {} {}", format!("{}", { let __v = (*__go_print_arg_4.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __nil_result = (*{ let __seq = { let __seq_holder = errs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match { let __seq = { let __seq_holder = errs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __v = (*__go_print_arg_5.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut mixed = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([(GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(Box::new("one".to_string()) as Box<dyn Any + Send + Sync>)))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new("two".to_string()) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(Box::new(2i64) as Box<dyn Any + Send + Sync>)))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(level(Arc::new(GoCell::new(Some(3 as i64))))) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(Box::new(name_(Arc::new(GoCell::new(Some("c".to_string()))))) as Box<dyn Any + Send + Sync>)))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(120i32) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(None))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(1.5) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(Box::new(7u8) as Box<dyn Any + Send + Sync>))))]))));
    println!("{} {} {} {} {} {}", format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new("two".to_string()) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(level(Arc::new(GoCell::new(Some(3 as i64))))) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(120i32) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(1.5) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __map = { let __map_holder = mixed.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(3i64) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    { let __range_values = vec![
    Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
    Box::new(1i64) as Box<dyn Any + Send + Sync>,
    Box::new("s".to_string()) as Box<dyn Any + Send + Sync>,
    Box::new(name_(Arc::new(GoCell::new(Some("n".to_string()))))) as Box<dyn Any + Send + Sync>,
    Box::new(level(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync>,
    Box::new(Arc::new(GoCell::new(Some(vec![1i64]))).clone()) as Box<dyn Any + Send + Sync>,
    Box::new(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))).clone()) as Box<dyn Any + Send + Sync>,
    Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        7
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>,
    { let __iface_holder = hold__string(Arc::new(GoCell::new(Some("held".to_string())))).clone(); let __iface_guard = __iface_holder.lock().unwrap(); let __iface_opt = __iface_guard.as_ref(); match __iface_opt { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__iface) => { let __iface_any = (**__iface).__go_as_any(); if let Some(typed_val) = __iface_any.downcast_ref::<cell__stringPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else { Box::new((*__iface).clone()) as Box<dyn Any + Send + Sync> } } } },
    { let __iface_holder = hold__int(Arc::new(GoCell::new(Some(21)))).clone(); let __iface_guard = __iface_holder.lock().unwrap(); let __iface_opt = __iface_guard.as_ref(); match __iface_opt { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__iface) => { let __iface_any = (**__iface).__go_as_any(); if let Some(typed_val) = __iface_any.downcast_ref::<cell__intPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else { Box::new((*__iface).clone()) as Box<dyn Any + Send + Sync> } } } },
    Box::new({ let __array: [i64; 3] = [1i64, 2i64, 3i64]; __array }) as Box<dyn Any + Send + Sync>,
    Box::new(2.5) as Box<dyn Any + Send + Sync>,
    Box::new(AnonymousStruct1 {  }) as Box<dyn Any + Send + Sync>,
]; for v in __range_values.into_iter() {
        println!("{}", format!("{}", (*describe(Arc::new(GoCell::new(Some(go_any_clone(v.as_ref()))))).lock().unwrap().as_ref().unwrap())));
    } }
    println!("{} {} {} {} {}", format!("{}", (*kind__int(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind__int(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))).clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind__string(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind__error(Arc::new(GoCell::new(Some({ let __err_holder = e.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<name_>() { go_box_any_with_metadata(typed_val.clone(), "basic", true) } else if let Some(typed_val) = __err.downcast_ref::<wrapped>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind__any(Arc::new(GoCell::new(Some({ let __arg_value = match (*s.lock().unwrap()).as_ref() { Some(__stringer) => __stringer.__go_into_any(), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> }; __arg_value })))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*chain(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())));
    {
        let (mut n, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(match (*s.lock().unwrap()).as_ref() { Some(__stringer) => __stringer.__go_into_any(), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> }))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<level>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });;
        if ok && { let __tmp_x = ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = level(Arc::new(GoCell::new(Some(2 as i64)))); __tmp_x > __tmp_y } {
            println!("{} {} {}", format!("{}", "level".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok));;
        }
    }
    let (_, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(Box::new((*e.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { (Arc::new(GoCell::new(Some(typed_val.clone()))), true) } else if let Some(typed_val) = any_val.downcast_ref::<level>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display(typed_val.clone())))), true) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<level>>>>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display_cell(typed_val.clone())))), true) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_text_cell(typed_val.clone(), strings::builder::Builder::__go_pointer_text)))), true) } else { (Arc::new(GoCell::new(None::<fmt_Stringer>)), false) }
        } else {
            (Arc::new(GoCell::new(None::<fmt_Stringer>)), false)
        }
    });
    let (mut str, mut ok2) = ({
        let val = Arc::new(GoCell::new(Some(match (*s.lock().unwrap()).as_ref() { Some(__stringer) => __stringer.__go_into_any(), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> }))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { (Arc::new(GoCell::new(Some(typed_val.clone()))), true) } else if let Some(typed_val) = any_val.downcast_ref::<level>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display(typed_val.clone())))), true) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<level>>>>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_display_cell(typed_val.clone())))), true) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { (Arc::new(GoCell::new(Some(fmt_Stringer::__go_from_text_cell(typed_val.clone(), strings::builder::Builder::__go_pointer_text)))), true) } else { (Arc::new(GoCell::new(None::<fmt_Stringer>)), false) }
        } else {
            (Arc::new(GoCell::new(None::<fmt_Stringer>)), false)
        }
    });
    let (mut none, mut ok3) = ({
        let val = Arc::new(GoCell::new(Some(Box::new((*e.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<repeater>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn maker + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<repeaterPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn maker + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<repeater>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(repeaterPtr(typed_val.clone())) as Box<dyn maker + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn maker + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn maker + Send + Sync>>)), false)
        }
    });
    println!("{} {} {} {} {}", format!("{}", ok), format!("{}", match str.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", ok2), format!("{}", { let __nil_result = (*none.lock().unwrap()).is_none(); __nil_result }), format!("{}", ok3));
    println!("{} {} {} {} {}", format!("{}", same(Arc::new(GoCell::new(Some(Box::new("a".to_string()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new("a".to_string()) as Box<dyn Any + Send + Sync>))))), format!("{}", same(
        Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))),
        Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))
    )), format!("{}", same(
        Arc::new(GoCell::new(Some(Box::new(name_(Arc::new(GoCell::new(Some("a".to_string()))))) as Box<dyn Any + Send + Sync>))),
        Arc::new(GoCell::new(Some(Box::new("a".to_string()) as Box<dyn Any + Send + Sync>)))
    )), format!("{}", same(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)))), format!("{}", go_any_eq(&Arc::new(GoCell::new(Some(Box::new("t".to_string()) as Box<dyn Any + Send + Sync>))), &Arc::new(GoCell::new(Some(Box::new("t".to_string()) as Box<dyn Any + Send + Sync>))))));
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", "plain".to_string()), format!("{}", ('c' as i32)), format!("{}", (8i64)), { let __text = go_float_string((2.0) as f64, false); __text }, "<nil>".to_string(), format!("{}", true), format!("{}", format!("{}{}", "a".to_string(), "b".to_string())), format!("{}", "tail\n".to_string()), format!("{}", "raw \"text\"".to_string()));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new("text".to_string()) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(format!("{}{}", "joined ".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", 1))))).lock().unwrap().as_ref().unwrap()))) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(name_(Arc::new(GoCell::new(Some("named".to_string()))))) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(42i64) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let e_closure_clone = e.clone(); caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ let __err_holder = e_closure_clone.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => if let Some(typed_val) = __err.downcast_ref::<name_>() { go_box_any_with_metadata(typed_val.clone(), "basic", true) } else if let Some(typed_val) = __err.downcast_ref::<wrapped>() { go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) } else { Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } } });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(format!("{}", None));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        std::panic::panic_any(Box::new("later".to_string()) as Box<dyn Any + Send + Sync>);
    }));
        println!("{}", format!("{}", "first".to_string()));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let e_closure_clone = e.clone(); caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new((*e.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else if let Some(typed_val) = any_val.downcast_ref::<level>() { Ok(fmt_Stringer::__go_from_display(typed_val.clone())) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<level>>>>() { Ok(fmt_Stringer::__go_from_display_cell(typed_val.clone())) } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { Ok(fmt_Stringer::__go_from_text_cell(typed_val.clone(), strings::builder::Builder::__go_pointer_text)) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let s_closure_clone = s.clone(); caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(match (*s_closure_clone.lock().unwrap()).as_ref() { Some(__stringer) => __stringer.__go_into_any(), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> }))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            { if let Some(__err_handle) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { (*__err_handle.lock().unwrap()).clone().expect("type assertion failed") } else if let Some(typed_val) = any_val.downcast_ref::<name_>() { Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<wrapped>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<name_>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else { panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "error") } }
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "error")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        true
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
        std::cmp::Ordering::Equal
    }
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


impl GoValueClone for repeater {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for cell__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for cell__level {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for cell__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for wrapped {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
