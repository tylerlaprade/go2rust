#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use num::Complex;
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;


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
    } else if let Some(v) = value.downcast_ref::<num::Complex<f64>>() {
        go_display_value(v)
    } else if let Some(v) = value.downcast_ref::<num::Complex<f32>>() {
        go_display_value(v)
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
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct2>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct4>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct5>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct6>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Both>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.error().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Embeds>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>() {
        (*__go_nil_recv_err_ptr_int_error(v.clone()).lock().unwrap().as_ref().unwrap()).clone()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Int>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PanicsInt>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Point>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Sq>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<StrInt>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() {
        match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Array>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Bool>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Both>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Celsius>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Deep>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Embeds>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<EmbedsIface>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Empty>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<ErrInt>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<ErrPtrInt>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<F32>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<F64>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Fail>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GInt__string>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Gen__Point>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Gen__int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<GoStr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Hold>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<HoldMap>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Int16>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Int32>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Int64>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Int8>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Local>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Map>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Name>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Nested>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<One>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Panics>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<PanicsInt>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Point>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<PtrErr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<PtrStr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Slice>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Sq>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Str>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<StrInt>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uint>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uint16>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uint32>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uint64>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uint8>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Uptr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<ValErr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Vec<Box<dyn Any + Send + Sync>>>() {
        format!("[{}]", v.iter().map(|__e| format_any_nested(__e.as_ref())).collect::<Vec<_>>().join(" "))
    } else if let Some(v) = value.downcast_ref::<Wrap>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<WrongError>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<WrongString>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<[i64; 0]>() {
        format_slice_values(&v[..])
    } else if let Some(v) = value.downcast_ref::<[i64; 2]>() {
        format_slice_values(&v[..])
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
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
            __value.downcast_ref::<f64>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<f32>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<num::Complex<f64>>().map_or(false, |__c| __c.re.is_nan() || __c.im.is_nan()) || __value.downcast_ref::<num::Complex<f32>>().map_or(false, |__c| __c.re.is_nan() || __c.im.is_nan())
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
    if value.is::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { go_any_key_unhashable(map_is_empty, "func()"); }
    if value.is::<Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { go_any_key_unhashable(map_is_empty, "func() string"); }
    if value.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { go_any_key_unhashable(map_is_empty, "map[string]int"); }
    if value.is::<Arc<GoCell<Option<Vec<i64>>>>>() { go_any_key_unhashable(map_is_empty, "[]int"); }
    if value.is::<Func>() { go_any_key_unhashable(map_is_empty, "main.Func"); }
    if value.is::<HoldMap>() { go_any_key_unhashable(map_is_empty, "main.HoldMap"); }
    if value.is::<Map>() { go_any_key_unhashable(map_is_empty, "main.Map"); }
    if value.is::<Slice>() { go_any_key_unhashable(map_is_empty, "main.Slice"); }
    if value.is::<Vec<Box<dyn Any + Send + Sync>>>() { go_any_key_unhashable(map_is_empty, "[]interface {}"); }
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
    if let Some(v) = left.downcast_ref::<num::Complex<f64>>() { let r = right.downcast_ref::<num::Complex<f64>>().unwrap(); return v.re.go_key_cmp(&r.re).then_with(|| v.im.go_key_cmp(&r.im)); }
    if let Some(v) = left.downcast_ref::<num::Complex<f32>>() { let r = right.downcast_ref::<num::Complex<f32>>().unwrap(); return v.re.go_key_cmp(&r.re).then_with(|| v.im.go_key_cmp(&r.im)); }
    if let Some(v) = left.downcast_ref::<GoChannel<i64>>() { return v.go_identity().cmp(&right.downcast_ref::<GoChannel<i64>>().unwrap().go_identity()); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct1>() { let r = right.downcast_ref::<AnonymousStruct1>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct2>() { let r = right.downcast_ref::<AnonymousStruct2>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct4>() { let r = right.downcast_ref::<AnonymousStruct4>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct5>() { let r = right.downcast_ref::<AnonymousStruct5>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct6>() { let r = right.downcast_ref::<AnonymousStruct6>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Both>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Both>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Both>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| (Arc::as_ptr(__p) as *const () as usize); __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Embeds>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Embeds>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Empty>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Empty>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Empty>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<ErrPtrInt>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Int>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Int>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Int>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<LocalStruct>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<LocalStruct>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<LocalStruct>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<PanicsInt>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<PanicsInt>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<PanicsInt>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Point>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Point>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Point>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<PtrErr>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<PtrStr>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<Sq>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<Sq>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<Sq>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<StrInt>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<StrInt>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<StrInt>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<ValErr>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<ValErr>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<i64>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<i64>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<i64>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<regexp::onepass::onePassInst>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<regexp::r#mod::Regexp>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<strings::builder::Builder>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Array>() { let r = right.downcast_ref::<Array>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Bool>() { let r = right.downcast_ref::<Bool>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Both>() { let r = right.downcast_ref::<Both>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<C128>() { let r = right.downcast_ref::<C128>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<C64>() { let r = right.downcast_ref::<C64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Celsius>() { let r = right.downcast_ref::<Celsius>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Deep>() { let r = right.downcast_ref::<Deep>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Embeds>() { let r = right.downcast_ref::<Embeds>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<EmbedsIface>() { let r = right.downcast_ref::<EmbedsIface>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Empty>() { let r = right.downcast_ref::<Empty>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<ErrInt>() { let r = right.downcast_ref::<ErrInt>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<ErrPtrInt>() { let r = right.downcast_ref::<ErrPtrInt>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<F32>() { let r = right.downcast_ref::<F32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<F64>() { let r = right.downcast_ref::<F64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Fail>() { let r = right.downcast_ref::<Fail>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GInt__string>() { let r = right.downcast_ref::<GInt__string>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Gen__Point>() { let r = right.downcast_ref::<Gen__Point>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Gen__int>() { let r = right.downcast_ref::<Gen__int>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoChannel<i64>>() { let r = right.downcast_ref::<GoChannel<i64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoStr>() { let r = right.downcast_ref::<GoStr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Hold>() { let r = right.downcast_ref::<Hold>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Int>() { let r = right.downcast_ref::<Int>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Int16>() { let r = right.downcast_ref::<Int16>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Int32>() { let r = right.downcast_ref::<Int32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Int64>() { let r = right.downcast_ref::<Int64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Int8>() { let r = right.downcast_ref::<Int8>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Local>() { let r = right.downcast_ref::<Local>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Name>() { let r = right.downcast_ref::<Name>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Nested>() { let r = right.downcast_ref::<Nested>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<One>() { let r = right.downcast_ref::<One>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Panics>() { let r = right.downcast_ref::<Panics>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<PanicsInt>() { let r = right.downcast_ref::<PanicsInt>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Point>() { let r = right.downcast_ref::<Point>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<PtrErr>() { let r = right.downcast_ref::<PtrErr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<PtrStr>() { let r = right.downcast_ref::<PtrStr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Sq>() { let r = right.downcast_ref::<Sq>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Str>() { let r = right.downcast_ref::<Str>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<StrInt>() { let r = right.downcast_ref::<StrInt>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<UPtr>() { let r = right.downcast_ref::<UPtr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uint>() { let r = right.downcast_ref::<Uint>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uint16>() { let r = right.downcast_ref::<Uint16>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uint32>() { let r = right.downcast_ref::<Uint32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uint64>() { let r = right.downcast_ref::<Uint64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uint8>() { let r = right.downcast_ref::<Uint8>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Uptr>() { let r = right.downcast_ref::<Uptr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<ValErr>() { let r = right.downcast_ref::<ValErr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<Wrap>() { let r = right.downcast_ref::<Wrap>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<WrongError>() { let r = right.downcast_ref::<WrongError>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<WrongString>() { let r = right.downcast_ref::<WrongString>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<[i64; 0]>() { let r = right.downcast_ref::<[i64; 0]>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<[i64; 2]>() { let r = right.downcast_ref::<[i64; 2]>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<num::Complex<f32>>() { let r = right.downcast_ref::<num::Complex<f32>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<num::Complex<f64>>() { let r = right.downcast_ref::<num::Complex<f64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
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
    if let Some(v) = value.downcast_ref::<num::Complex<f64>>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f32>>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct2>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct4>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct5>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct6>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Both>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Embeds>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Int>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<LocalStruct>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PanicsInt>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Point>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Sq>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<StrInt>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Array>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Bool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Both>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<C128>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<C64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Celsius>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Deep>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Embeds>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<EmbedsIface>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Empty>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<ErrInt>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<ErrPtrInt>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<F32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<F64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Fail>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Func>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GInt__string>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Gen__Point>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Gen__int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoChannel<i64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoStr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Hold>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<HoldMap>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Int16>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Int32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Int64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Int8>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Local>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Map>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Name>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Nested>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<One>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Panics>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<PanicsInt>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Point>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<PtrErr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<PtrStr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Slice>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Sq>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Str>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<StrInt>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<UPtr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uint>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uint16>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uint32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uint64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uint8>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Uptr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<ValErr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Vec<Box<dyn Any + Send + Sync>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Wrap>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<WrongError>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<WrongString>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[i64; 0]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<[i64; 2]>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f32>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<num::Complex<f64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

struct WaitGroup {
    count: std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>,
}

impl WaitGroup {
    fn new() -> Self {
        WaitGroup {
            count: std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new())),
        }
    }

    fn add(&self, n: i64) {
        let (lock, _) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count += n;
    }

    fn done(&self) {
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count -= 1;
        if *count <= 0 {
            cvar.notify_all();
        }
    }

    fn wait(&self) {
        go_cell_check_none_held("a sync.WaitGroup");
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        while *count > 0 {
            count = cvar.wait(count).unwrap();
        }
    }
}

impl Clone for WaitGroup {
    fn clone(&self) -> Self {
        WaitGroup {
            count: self.count.clone(),
        }
    }
}

impl Default for WaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WaitGroup")
    }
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
    if val.is::<AnonymousStruct1>() { return "struct { A int; B int }" }
    if val.is::<AnonymousStruct2>() { return "struct { A struct {}; B struct {} }" }
    if val.is::<AnonymousStruct4>() { return "struct { E struct {}; P *int }" }
    if val.is::<AnonymousStruct5>() { return "main.LocalStruct" }
    if val.is::<AnonymousStruct6>() { return "struct { A int }" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return "func()" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return "func() string" }
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "map[string]int" }
    if val.is::<Arc<GoCell<Option<Both>>>>() { return "*main.Both" }
    if val.is::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() { return "*interface {}" }
    if val.is::<Arc<GoCell<Option<Embeds>>>>() { return "*main.Embeds" }
    if val.is::<Arc<GoCell<Option<Empty>>>>() { return "*main.Empty" }
    if val.is::<Arc<GoCell<Option<ErrPtrInt>>>>() { return "*main.ErrPtrInt" }
    if val.is::<Arc<GoCell<Option<Int>>>>() { return "*main.Int" }
    if val.is::<Arc<GoCell<Option<LocalStruct>>>>() { return "*main.LocalStruct" }
    if val.is::<Arc<GoCell<Option<PanicsInt>>>>() { return "*main.PanicsInt" }
    if val.is::<Arc<GoCell<Option<Point>>>>() { return "*main.Point" }
    if val.is::<Arc<GoCell<Option<PtrErr>>>>() { return "*main.PtrErr" }
    if val.is::<Arc<GoCell<Option<PtrStr>>>>() { return "*main.PtrStr" }
    if val.is::<Arc<GoCell<Option<Sq>>>>() { return "*main.Sq" }
    if val.is::<Arc<GoCell<Option<StrInt>>>>() { return "*main.StrInt" }
    if val.is::<Arc<GoCell<Option<ValErr>>>>() { return "*main.ValErr" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "[]int" }
    if val.is::<Arc<GoCell<Option<i64>>>>() { return "*int" }
    if val.is::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>() { return "*regexp.onePassInst" }
    if val.is::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>() { return "*regexp.Regexp" }
    if val.is::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return "*strings.Builder" }
    if val.is::<Array>() { return "main.Array" }
    if val.is::<Bool>() { return "main.Bool" }
    if val.is::<Both>() { return "main.Both" }
    if val.is::<C128>() { return "main.C128" }
    if val.is::<C64>() { return "main.C64" }
    if val.is::<Celsius>() { return "main.Celsius" }
    if val.is::<Deep>() { return "main.Deep" }
    if val.is::<Embeds>() { return "main.Embeds" }
    if val.is::<EmbedsIface>() { return "main.EmbedsIface" }
    if val.is::<Empty>() { return "main.Empty" }
    if val.is::<ErrInt>() { return "main.ErrInt" }
    if val.is::<ErrPtrInt>() { return "main.ErrPtrInt" }
    if val.is::<F32>() { return "main.F32" }
    if val.is::<F64>() { return "main.F64" }
    if val.is::<Fail>() { return "main.Fail" }
    if val.is::<Func>() { return "main.Func" }
    if val.is::<GInt__string>() { return "main.GInt[string]" }
    if val.is::<Gen__Point>() { return "main.Gen[main.Point]" }
    if val.is::<Gen__int>() { return "main.Gen[int]" }
    if val.is::<GoChannel<i64>>() { return "main.Chan" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<GoStr>() { return "main.GoStr" }
    if val.is::<Hold>() { return "main.Hold" }
    if val.is::<HoldMap>() { return "main.HoldMap" }
    if val.is::<Int>() { return "main.Int" }
    if val.is::<Int16>() { return "main.Int16" }
    if val.is::<Int32>() { return "main.Int32" }
    if val.is::<Int64>() { return "main.Int64" }
    if val.is::<Int8>() { return "main.Int8" }
    if val.is::<Local>() { return "main.Local" }
    if val.is::<Map>() { return "main.Map" }
    if val.is::<Name>() { return "main.Name" }
    if val.is::<Nested>() { return "main.Nested" }
    if val.is::<One>() { return "main.One" }
    if val.is::<Panics>() { return "main.Panics" }
    if val.is::<PanicsInt>() { return "main.PanicsInt" }
    if val.is::<Point>() { return "main.Point" }
    if val.is::<PtrErr>() { return "main.PtrErr" }
    if val.is::<PtrStr>() { return "main.PtrStr" }
    if val.is::<Slice>() { return "main.Slice" }
    if val.is::<Sq>() { return "main.Sq" }
    if val.is::<Str>() { return "main.Str" }
    if val.is::<StrInt>() { return "main.StrInt" }
    if val.is::<UPtr>() { return "main.UPtr" }
    if val.is::<Uint>() { return "main.Uint" }
    if val.is::<Uint16>() { return "main.Uint16" }
    if val.is::<Uint32>() { return "main.Uint32" }
    if val.is::<Uint64>() { return "main.Uint64" }
    if val.is::<Uint8>() { return "main.Uint8" }
    if val.is::<Uptr>() { return "main.Uptr" }
    if val.is::<ValErr>() { return "main.ValErr" }
    if val.is::<Vec<Box<dyn Any + Send + Sync>>>() { return "[]interface {}" }
    if val.is::<Wrap>() { return "main.Wrap" }
    if val.is::<WrongError>() { return "main.WrongError" }
    if val.is::<WrongString>() { return "main.WrongString" }
    if val.is::<[i64; 0]>() { return "[0]int" }
    if val.is::<[i64; 2]>() { return "[2]int" }
    if val.is::<num::Complex<f32>>() { return "complex64" }
    if val.is::<num::Complex<f64>>() { return "complex128" }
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
    if __name == "num_complex::Complex<f64>" || __name == "num_complex::Complex<f32>" {
        let __single = __name.ends_with("f32>");
        let (__re, __im) = if __single {
            let __parts = unsafe { &*(__value as *const T as *const [f32; 2]) };
            (__parts[0] as f64, __parts[1] as f64)
        } else {
            let __parts = unsafe { &*(__value as *const T as *const [f64; 2]) };
            (__parts[0], __parts[1])
        };
        let __im_text = go_float_string(__im, __single);
        let __plus = if __im_text.starts_with('-') || __im_text.starts_with('+') { "" } else { "+" };
        return format!("({}{}{}i)", go_float_string(__re, __single), __plus, __im_text);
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
        if let Some(__v) = e.downcast_ref::<strconv::number::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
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
        if let Some(__v) = e.downcast_ref::<strconv::number::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// A filesystem sentinel of the stub crate (fs.ErrNotExist, ErrExist,
// ErrPermission, and os's names for them): an I/O error of its kind with no
// OS code and Go's text, or none.
fn go_native_error_is_sentinel(e: &std::io::Error) -> bool {
    if e.raw_os_error().is_some() {
        return false;
    }
    let text = match e.kind() {
        std::io::ErrorKind::NotFound => "file does not exist",
        std::io::ErrorKind::AlreadyExists => "file already exists",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        _ => return false,
    };
    e.get_ref().map_or(true, |inner| inner.to_string() == text)
}

// Go compares syscall.Errno values by their numeric code. Its Is method
// additionally recognizes the filesystem sentinel of its kind when it is
// the target.
fn go_native_error_is(err: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    let (Some(err), Some(target)) = (
        err.downcast_ref::<std::io::Error>(),
        target.downcast_ref::<std::io::Error>(),
    ) else { return false; };
    if let Some(target_code) = target.raw_os_error() {
        return err.raw_os_error() == Some(target_code);
    }
    go_native_error_is_sentinel(target) && err.kind() == target.kind()
        && (err.raw_os_error().is_some() || go_native_error_is_sentinel(err))
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target) || go_native_error_is(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<Both>(), target.downcast_ref::<Both>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<ErrInt>(), target.downcast_ref::<ErrInt>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<Fail>(), target.downcast_ref::<Fail>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<Panics>(), target.downcast_ref::<Panics>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<ValErr>(), target.downcast_ref::<ValErr>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<PtrErr>(), target.downcast_ref::<PtrErr>()) { return Arc::ptr_eq(&__a.n, &__b.n); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<PtrErr>>(), target.downcast_ref::<GoPointerError<PtrErr>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<PtrErr>>(), target.downcast_ref::<PtrErr>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.n, &__b.n)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<PtrErr>(), target.downcast_ref::<GoPointerError<PtrErr>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.n, &__b.n)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<strconv::number::NumError>(), target.downcast_ref::<strconv::number::NumError>()) { return Arc::ptr_eq(&__a.func, &__b.func); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<strconv::number::NumError>>(), target.downcast_ref::<GoPointerError<strconv::number::NumError>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<strconv::number::NumError>>(), target.downcast_ref::<strconv::number::NumError>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.func, &__b.func)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<strconv::number::NumError>(), target.downcast_ref::<GoPointerError<strconv::number::NumError>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.func, &__b.func)); }
    false
}

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
        || __value.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()
        || __value.is::<Arc<GoCell<Option<Both>>>>()
        || __value.is::<Arc<GoCell<Option<Embeds>>>>()
        || __value.is::<Arc<GoCell<Option<ErrPtrInt>>>>()
        || __value.is::<Arc<GoCell<Option<PanicsInt>>>>()
        || __value.is::<Arc<GoCell<Option<PtrErr>>>>()
        || __value.is::<Arc<GoCell<Option<PtrStr>>>>()
        || __value.is::<Arc<GoCell<Option<StrInt>>>>()
        || __value.is::<Arc<GoCell<Option<ValErr>>>>()
        || __value.is::<Arc<GoCell<Option<regexp::onepass::onePassInst>>>>()
        || __value.is::<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>()
        || __value.is::<Arc<GoCell<Option<strings::builder::Builder>>>>()
        || __value.is::<Both>()
        || __value.is::<Embeds>()
        || __value.is::<EmbedsIface>()
        || __value.is::<ErrInt>()
        || __value.is::<Fail>()
        || __value.is::<Panics>()
        || __value.is::<PanicsInt>()
        || __value.is::<StrInt>()
        || __value.is::<ValErr>()
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(__v) = __value.downcast_ref::<Bool>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Both>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Celsius>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<ErrInt>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<ErrPtrInt>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<F32>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<F64>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Fail>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<GInt__string>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<GoStr>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Int>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Int16>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Int32>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Int64>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Int8>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Local>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Name>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Nested>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Panics>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<PanicsInt>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Sq>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Str>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<StrInt>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uint>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uint16>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uint32>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uint64>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uint8>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<Uptr>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<WrongError>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    if let Some(__v) = __value.downcast_ref::<WrongString>() {
        return Some(Box::new((*__v.0.lock().unwrap().as_ref().unwrap()).clone()));
    }
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct1>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct2>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct4>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct5>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<AnonymousStruct6>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<Empty>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<Point>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(__v) = __value.downcast_ref::<Deep>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Empty>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Gen__Point>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Gen__int>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Hold>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<HoldMap>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Point>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<PtrErr>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<PtrStr>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Wrap>() {
        return Some(format!("{:#}", __v));
    }
    None
}

// The elements of value, boxed, when it is an array of basic values.
fn go_format_elements(__value: &(dyn Any + Send + Sync)) -> Option<Vec<Box<dyn Any + Send + Sync>>> {
    if let Some(__v) = __value.downcast_ref::<[i64; 0]>() {
        return Some(__v.iter().map(|__e| Box::new(__e.clone()) as Box<dyn Any + Send + Sync>).collect());
    }
    if let Some(__v) = __value.downcast_ref::<[i64; 2]>() {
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
    use super::{format_any, __go_type_name, go_format_is_text, go_format_named_basic_value, go_format_fields_value, go_format_elements, GoFormatNil, GoNilAny};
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
    value.is::<GoFormatNil>() || value.is::<GoNilAny>()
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

#[derive(Debug, Clone)]
pub struct Gen__int {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl Gen__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Gen__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Gen__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Gen__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Gen__int {}

impl PartialOrd for Gen__int {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Gen__int {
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
pub struct Gen__Point {
    pub v: Arc<GoCell<Option<Point>>>,
}

impl Gen__Point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Gen__Point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Point::default())));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Gen__Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Gen__Point {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Gen__Point {}

impl PartialOrd for Gen__Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Gen__Point {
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


#[derive(Debug)]
pub struct GInt__string(pub Arc<GoCell<Option<i64>>>);

impl Clone for GInt__string {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        GInt__string(Arc::new(GoCell::new(__value)))
    }
}

impl Default for GInt__string {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for GInt__string {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for GInt__string {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for GInt__string {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for GInt__string {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for GInt__string {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<GInt__string> for i64 {
    fn eq(&self, other: &GInt__string) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<GInt__string> for i64 {
    fn partial_cmp(&self, other: &GInt__string) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for GInt__string {
    type Output = GInt__string;
    fn add(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for GInt__string {
    type Output = GInt__string;
    fn add(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<GInt__string> for i64 {
    type Output = GInt__string;
    fn add(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for GInt__string {
    type Output = GInt__string;
    fn sub(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for GInt__string {
    type Output = GInt__string;
    fn sub(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<GInt__string> for i64 {
    type Output = GInt__string;
    fn sub(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for GInt__string {
    type Output = GInt__string;
    fn mul(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for GInt__string {
    type Output = GInt__string;
    fn mul(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<GInt__string> for i64 {
    type Output = GInt__string;
    fn mul(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for GInt__string {
    type Output = GInt__string;
    fn div(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for GInt__string {
    type Output = GInt__string;
    fn div(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<GInt__string> for i64 {
    type Output = GInt__string;
    fn div(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for GInt__string {
    type Output = GInt__string;
    fn neg(self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for GInt__string {
    type Output = GInt__string;
    fn rem(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for GInt__string {
    type Output = GInt__string;
    fn rem(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<GInt__string> for i64 {
    type Output = GInt__string;
    fn rem(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for GInt__string {
    type Output = GInt__string;
    fn bitand(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for GInt__string {
    type Output = GInt__string;
    fn bitand(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<GInt__string> for i64 {
    type Output = GInt__string;
    fn bitand(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for GInt__string {
    type Output = GInt__string;
    fn bitor(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for GInt__string {
    type Output = GInt__string;
    fn bitor(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<GInt__string> for i64 {
    type Output = GInt__string;
    fn bitor(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for GInt__string {
    type Output = GInt__string;
    fn bitxor(self, other: Self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for GInt__string {
    type Output = GInt__string;
    fn bitxor(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<GInt__string> for i64 {
    type Output = GInt__string;
    fn bitxor(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for GInt__string {
    type Output = GInt__string;
    fn not(self) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: i32) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: i8) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: i16) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: u32) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: u8) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: u16) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: u64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for GInt__string {
    type Output = GInt__string;
    fn shl(self, other: usize) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: GInt__string) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: i32) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: i8) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: i16) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: i64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: u32) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: u8) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: u16) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: u64) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for GInt__string {
    type Output = GInt__string;
    fn shr(self, other: usize) -> GInt__string {
        GInt__string(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for GInt__string {}

impl Ord for GInt__string {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Bool(pub Arc<GoCell<Option<bool>>>);

impl Clone for Bool {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Bool(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Bool {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Bool {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Bool {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Bool {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Bool {}

impl Ord for Bool {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Int(pub Arc<GoCell<Option<i64>>>);

impl Clone for Int {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Int(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Int {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Int {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Int {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Int {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Int {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Int> for i64 {
    fn eq(&self, other: &Int) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Int> for i64 {
    fn partial_cmp(&self, other: &Int) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Int {
    type Output = Int;
    fn add(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Int {
    type Output = Int;
    fn add(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Int> for i64 {
    type Output = Int;
    fn add(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Int {
    type Output = Int;
    fn sub(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Int {
    type Output = Int;
    fn sub(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Int> for i64 {
    type Output = Int;
    fn sub(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Int {
    type Output = Int;
    fn mul(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Int {
    type Output = Int;
    fn mul(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Int> for i64 {
    type Output = Int;
    fn mul(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Int {
    type Output = Int;
    fn div(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Int {
    type Output = Int;
    fn div(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Int> for i64 {
    type Output = Int;
    fn div(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Int {
    type Output = Int;
    fn neg(self) -> Int {
        Int(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Int {
    type Output = Int;
    fn rem(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Int {
    type Output = Int;
    fn rem(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Int> for i64 {
    type Output = Int;
    fn rem(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Int {
    type Output = Int;
    fn bitand(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Int {
    type Output = Int;
    fn bitand(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Int> for i64 {
    type Output = Int;
    fn bitand(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Int {
    type Output = Int;
    fn bitor(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Int {
    type Output = Int;
    fn bitor(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Int> for i64 {
    type Output = Int;
    fn bitor(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Int {
    type Output = Int;
    fn bitxor(self, other: Self) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Int {
    type Output = Int;
    fn bitxor(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Int> for i64 {
    type Output = Int;
    fn bitxor(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Int {
    type Output = Int;
    fn not(self) -> Int {
        Int(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Int {
    type Output = Int;
    fn shl(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Int {
    type Output = Int;
    fn shl(self, other: i32) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Int {
    type Output = Int;
    fn shl(self, other: i8) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Int {
    type Output = Int;
    fn shl(self, other: i16) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Int {
    type Output = Int;
    fn shl(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Int {
    type Output = Int;
    fn shl(self, other: u32) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Int {
    type Output = Int;
    fn shl(self, other: u8) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Int {
    type Output = Int;
    fn shl(self, other: u16) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Int {
    type Output = Int;
    fn shl(self, other: u64) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Int {
    type Output = Int;
    fn shl(self, other: usize) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Int {
    type Output = Int;
    fn shr(self, other: Int) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Int {
    type Output = Int;
    fn shr(self, other: i32) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Int {
    type Output = Int;
    fn shr(self, other: i8) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Int {
    type Output = Int;
    fn shr(self, other: i16) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Int {
    type Output = Int;
    fn shr(self, other: i64) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Int {
    type Output = Int;
    fn shr(self, other: u32) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Int {
    type Output = Int;
    fn shr(self, other: u8) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Int {
    type Output = Int;
    fn shr(self, other: u16) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Int {
    type Output = Int;
    fn shr(self, other: u64) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Int {
    type Output = Int;
    fn shr(self, other: usize) -> Int {
        Int(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Int {}

impl Ord for Int {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Int8(pub Arc<GoCell<Option<i8>>>);

impl Clone for Int8 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Int8(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Int8 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Int8 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Int8 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i8> for Int8 {
    fn eq(&self, other: &i8) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Int8 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i8> for Int8 {
    fn partial_cmp(&self, other: &i8) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Int8> for i8 {
    fn eq(&self, other: &Int8) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Int8> for i8 {
    fn partial_cmp(&self, other: &Int8) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Int8 {
    type Output = Int8;
    fn add(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i8> for Int8 {
    type Output = Int8;
    fn add(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Int8> for i8 {
    type Output = Int8;
    fn add(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Int8 {
    type Output = Int8;
    fn sub(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i8> for Int8 {
    type Output = Int8;
    fn sub(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Int8> for i8 {
    type Output = Int8;
    fn sub(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Int8 {
    type Output = Int8;
    fn mul(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i8> for Int8 {
    type Output = Int8;
    fn mul(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Int8> for i8 {
    type Output = Int8;
    fn mul(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Int8 {
    type Output = Int8;
    fn div(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i8> for Int8 {
    type Output = Int8;
    fn div(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Int8> for i8 {
    type Output = Int8;
    fn div(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Int8 {
    type Output = Int8;
    fn neg(self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Int8 {
    type Output = Int8;
    fn rem(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i8> for Int8 {
    type Output = Int8;
    fn rem(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Int8> for i8 {
    type Output = Int8;
    fn rem(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(i8::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Int8 {
    type Output = Int8;
    fn bitand(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i8> for Int8 {
    type Output = Int8;
    fn bitand(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Int8> for i8 {
    type Output = Int8;
    fn bitand(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Int8 {
    type Output = Int8;
    fn bitor(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i8> for Int8 {
    type Output = Int8;
    fn bitor(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Int8> for i8 {
    type Output = Int8;
    fn bitor(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Int8 {
    type Output = Int8;
    fn bitxor(self, other: Self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i8> for Int8 {
    type Output = Int8;
    fn bitxor(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Int8> for i8 {
    type Output = Int8;
    fn bitxor(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Int8 {
    type Output = Int8;
    fn not(self) -> Int8 {
        Int8(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Int8 {
    type Output = Int8;
    fn shl(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Int8 {
    type Output = Int8;
    fn shl(self, other: i32) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Int8 {
    type Output = Int8;
    fn shl(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Int8 {
    type Output = Int8;
    fn shl(self, other: i16) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Int8 {
    type Output = Int8;
    fn shl(self, other: i64) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Int8 {
    type Output = Int8;
    fn shl(self, other: u32) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Int8 {
    type Output = Int8;
    fn shl(self, other: u8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Int8 {
    type Output = Int8;
    fn shl(self, other: u16) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Int8 {
    type Output = Int8;
    fn shl(self, other: u64) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Int8 {
    type Output = Int8;
    fn shl(self, other: usize) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Int8 {
    type Output = Int8;
    fn shr(self, other: Int8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Int8 {
    type Output = Int8;
    fn shr(self, other: i32) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Int8 {
    type Output = Int8;
    fn shr(self, other: i8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Int8 {
    type Output = Int8;
    fn shr(self, other: i16) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Int8 {
    type Output = Int8;
    fn shr(self, other: i64) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Int8 {
    type Output = Int8;
    fn shr(self, other: u32) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Int8 {
    type Output = Int8;
    fn shr(self, other: u8) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Int8 {
    type Output = Int8;
    fn shr(self, other: u16) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Int8 {
    type Output = Int8;
    fn shr(self, other: u64) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Int8 {
    type Output = Int8;
    fn shr(self, other: usize) -> Int8 {
        Int8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Int8 {}

impl Ord for Int8 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Int16(pub Arc<GoCell<Option<i16>>>);

impl Clone for Int16 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Int16(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Int16 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Int16 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Int16 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i16> for Int16 {
    fn eq(&self, other: &i16) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Int16 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i16> for Int16 {
    fn partial_cmp(&self, other: &i16) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Int16> for i16 {
    fn eq(&self, other: &Int16) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Int16> for i16 {
    fn partial_cmp(&self, other: &Int16) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Int16 {
    type Output = Int16;
    fn add(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i16> for Int16 {
    type Output = Int16;
    fn add(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Int16> for i16 {
    type Output = Int16;
    fn add(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Int16 {
    type Output = Int16;
    fn sub(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i16> for Int16 {
    type Output = Int16;
    fn sub(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Int16> for i16 {
    type Output = Int16;
    fn sub(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Int16 {
    type Output = Int16;
    fn mul(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i16> for Int16 {
    type Output = Int16;
    fn mul(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Int16> for i16 {
    type Output = Int16;
    fn mul(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Int16 {
    type Output = Int16;
    fn div(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i16> for Int16 {
    type Output = Int16;
    fn div(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Int16> for i16 {
    type Output = Int16;
    fn div(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Int16 {
    type Output = Int16;
    fn neg(self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Int16 {
    type Output = Int16;
    fn rem(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i16> for Int16 {
    type Output = Int16;
    fn rem(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Int16> for i16 {
    type Output = Int16;
    fn rem(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(i16::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Int16 {
    type Output = Int16;
    fn bitand(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i16> for Int16 {
    type Output = Int16;
    fn bitand(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Int16> for i16 {
    type Output = Int16;
    fn bitand(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Int16 {
    type Output = Int16;
    fn bitor(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i16> for Int16 {
    type Output = Int16;
    fn bitor(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Int16> for i16 {
    type Output = Int16;
    fn bitor(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Int16 {
    type Output = Int16;
    fn bitxor(self, other: Self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i16> for Int16 {
    type Output = Int16;
    fn bitxor(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Int16> for i16 {
    type Output = Int16;
    fn bitxor(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Int16 {
    type Output = Int16;
    fn not(self) -> Int16 {
        Int16(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Int16 {
    type Output = Int16;
    fn shl(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Int16 {
    type Output = Int16;
    fn shl(self, other: i32) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Int16 {
    type Output = Int16;
    fn shl(self, other: i8) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Int16 {
    type Output = Int16;
    fn shl(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Int16 {
    type Output = Int16;
    fn shl(self, other: i64) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Int16 {
    type Output = Int16;
    fn shl(self, other: u32) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Int16 {
    type Output = Int16;
    fn shl(self, other: u8) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Int16 {
    type Output = Int16;
    fn shl(self, other: u16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Int16 {
    type Output = Int16;
    fn shl(self, other: u64) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Int16 {
    type Output = Int16;
    fn shl(self, other: usize) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Int16 {
    type Output = Int16;
    fn shr(self, other: Int16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Int16 {
    type Output = Int16;
    fn shr(self, other: i32) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Int16 {
    type Output = Int16;
    fn shr(self, other: i8) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Int16 {
    type Output = Int16;
    fn shr(self, other: i16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Int16 {
    type Output = Int16;
    fn shr(self, other: i64) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Int16 {
    type Output = Int16;
    fn shr(self, other: u32) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Int16 {
    type Output = Int16;
    fn shr(self, other: u8) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Int16 {
    type Output = Int16;
    fn shr(self, other: u16) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Int16 {
    type Output = Int16;
    fn shr(self, other: u64) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Int16 {
    type Output = Int16;
    fn shr(self, other: usize) -> Int16 {
        Int16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Int16 {}

impl Ord for Int16 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Int32(pub Arc<GoCell<Option<i32>>>);

impl Clone for Int32 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Int32(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Int32 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Int32 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Int32 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i32> for Int32 {
    fn eq(&self, other: &i32) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Int32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i32> for Int32 {
    fn partial_cmp(&self, other: &i32) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Int32> for i32 {
    fn eq(&self, other: &Int32) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Int32> for i32 {
    fn partial_cmp(&self, other: &Int32) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Int32 {
    type Output = Int32;
    fn add(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i32> for Int32 {
    type Output = Int32;
    fn add(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Int32> for i32 {
    type Output = Int32;
    fn add(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Int32 {
    type Output = Int32;
    fn sub(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i32> for Int32 {
    type Output = Int32;
    fn sub(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Int32> for i32 {
    type Output = Int32;
    fn sub(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Int32 {
    type Output = Int32;
    fn mul(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i32> for Int32 {
    type Output = Int32;
    fn mul(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Int32> for i32 {
    type Output = Int32;
    fn mul(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Int32 {
    type Output = Int32;
    fn div(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i32> for Int32 {
    type Output = Int32;
    fn div(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Int32> for i32 {
    type Output = Int32;
    fn div(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Int32 {
    type Output = Int32;
    fn neg(self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Int32 {
    type Output = Int32;
    fn rem(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i32> for Int32 {
    type Output = Int32;
    fn rem(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Int32> for i32 {
    type Output = Int32;
    fn rem(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(i32::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Int32 {
    type Output = Int32;
    fn bitand(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i32> for Int32 {
    type Output = Int32;
    fn bitand(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Int32> for i32 {
    type Output = Int32;
    fn bitand(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Int32 {
    type Output = Int32;
    fn bitor(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i32> for Int32 {
    type Output = Int32;
    fn bitor(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Int32> for i32 {
    type Output = Int32;
    fn bitor(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Int32 {
    type Output = Int32;
    fn bitxor(self, other: Self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i32> for Int32 {
    type Output = Int32;
    fn bitxor(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Int32> for i32 {
    type Output = Int32;
    fn bitxor(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Int32 {
    type Output = Int32;
    fn not(self) -> Int32 {
        Int32(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Int32 {
    type Output = Int32;
    fn shl(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Int32 {
    type Output = Int32;
    fn shl(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Int32 {
    type Output = Int32;
    fn shl(self, other: i8) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Int32 {
    type Output = Int32;
    fn shl(self, other: i16) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Int32 {
    type Output = Int32;
    fn shl(self, other: i64) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Int32 {
    type Output = Int32;
    fn shl(self, other: u32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Int32 {
    type Output = Int32;
    fn shl(self, other: u8) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Int32 {
    type Output = Int32;
    fn shl(self, other: u16) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Int32 {
    type Output = Int32;
    fn shl(self, other: u64) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Int32 {
    type Output = Int32;
    fn shl(self, other: usize) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Int32 {
    type Output = Int32;
    fn shr(self, other: Int32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Int32 {
    type Output = Int32;
    fn shr(self, other: i32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Int32 {
    type Output = Int32;
    fn shr(self, other: i8) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Int32 {
    type Output = Int32;
    fn shr(self, other: i16) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Int32 {
    type Output = Int32;
    fn shr(self, other: i64) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Int32 {
    type Output = Int32;
    fn shr(self, other: u32) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Int32 {
    type Output = Int32;
    fn shr(self, other: u8) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Int32 {
    type Output = Int32;
    fn shr(self, other: u16) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Int32 {
    type Output = Int32;
    fn shr(self, other: u64) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Int32 {
    type Output = Int32;
    fn shr(self, other: usize) -> Int32 {
        Int32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Int32 {}

impl Ord for Int32 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Int64(pub Arc<GoCell<Option<i64>>>);

impl Clone for Int64 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Int64(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Int64 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Int64 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Int64 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Int64 {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Int64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Int64 {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Int64> for i64 {
    fn eq(&self, other: &Int64) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Int64> for i64 {
    fn partial_cmp(&self, other: &Int64) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Int64 {
    type Output = Int64;
    fn add(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Int64 {
    type Output = Int64;
    fn add(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Int64> for i64 {
    type Output = Int64;
    fn add(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Int64 {
    type Output = Int64;
    fn sub(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Int64 {
    type Output = Int64;
    fn sub(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Int64> for i64 {
    type Output = Int64;
    fn sub(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Int64 {
    type Output = Int64;
    fn mul(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Int64 {
    type Output = Int64;
    fn mul(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Int64> for i64 {
    type Output = Int64;
    fn mul(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Int64 {
    type Output = Int64;
    fn div(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Int64 {
    type Output = Int64;
    fn div(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Int64> for i64 {
    type Output = Int64;
    fn div(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Int64 {
    type Output = Int64;
    fn neg(self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Int64 {
    type Output = Int64;
    fn rem(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Int64 {
    type Output = Int64;
    fn rem(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Int64> for i64 {
    type Output = Int64;
    fn rem(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Int64 {
    type Output = Int64;
    fn bitand(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Int64 {
    type Output = Int64;
    fn bitand(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Int64> for i64 {
    type Output = Int64;
    fn bitand(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Int64 {
    type Output = Int64;
    fn bitor(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Int64 {
    type Output = Int64;
    fn bitor(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Int64> for i64 {
    type Output = Int64;
    fn bitor(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Int64 {
    type Output = Int64;
    fn bitxor(self, other: Self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Int64 {
    type Output = Int64;
    fn bitxor(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Int64> for i64 {
    type Output = Int64;
    fn bitxor(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Int64 {
    type Output = Int64;
    fn not(self) -> Int64 {
        Int64(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Int64 {
    type Output = Int64;
    fn shl(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Int64 {
    type Output = Int64;
    fn shl(self, other: i32) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Int64 {
    type Output = Int64;
    fn shl(self, other: i8) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Int64 {
    type Output = Int64;
    fn shl(self, other: i16) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Int64 {
    type Output = Int64;
    fn shl(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Int64 {
    type Output = Int64;
    fn shl(self, other: u32) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Int64 {
    type Output = Int64;
    fn shl(self, other: u8) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Int64 {
    type Output = Int64;
    fn shl(self, other: u16) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Int64 {
    type Output = Int64;
    fn shl(self, other: u64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Int64 {
    type Output = Int64;
    fn shl(self, other: usize) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Int64 {
    type Output = Int64;
    fn shr(self, other: Int64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Int64 {
    type Output = Int64;
    fn shr(self, other: i32) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Int64 {
    type Output = Int64;
    fn shr(self, other: i8) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Int64 {
    type Output = Int64;
    fn shr(self, other: i16) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Int64 {
    type Output = Int64;
    fn shr(self, other: i64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Int64 {
    type Output = Int64;
    fn shr(self, other: u32) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Int64 {
    type Output = Int64;
    fn shr(self, other: u8) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Int64 {
    type Output = Int64;
    fn shr(self, other: u16) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Int64 {
    type Output = Int64;
    fn shr(self, other: u64) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Int64 {
    type Output = Int64;
    fn shr(self, other: usize) -> Int64 {
        Int64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Int64 {}

impl Ord for Int64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uint(pub Arc<GoCell<Option<u64>>>);

impl Clone for Uint {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uint(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uint {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uint {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uint {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for Uint {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for Uint {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uint> for u64 {
    fn eq(&self, other: &Uint) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uint> for u64 {
    fn partial_cmp(&self, other: &Uint) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uint {
    type Output = Uint;
    fn add(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for Uint {
    type Output = Uint;
    fn add(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uint> for u64 {
    type Output = Uint;
    fn add(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uint {
    type Output = Uint;
    fn sub(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for Uint {
    type Output = Uint;
    fn sub(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uint> for u64 {
    type Output = Uint;
    fn sub(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uint {
    type Output = Uint;
    fn mul(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for Uint {
    type Output = Uint;
    fn mul(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uint> for u64 {
    type Output = Uint;
    fn mul(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uint {
    type Output = Uint;
    fn div(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for Uint {
    type Output = Uint;
    fn div(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uint> for u64 {
    type Output = Uint;
    fn div(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uint {
    type Output = Uint;
    fn rem(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for Uint {
    type Output = Uint;
    fn rem(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uint> for u64 {
    type Output = Uint;
    fn rem(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uint {
    type Output = Uint;
    fn bitand(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for Uint {
    type Output = Uint;
    fn bitand(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uint> for u64 {
    type Output = Uint;
    fn bitand(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uint {
    type Output = Uint;
    fn bitor(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for Uint {
    type Output = Uint;
    fn bitor(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uint> for u64 {
    type Output = Uint;
    fn bitor(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uint {
    type Output = Uint;
    fn bitxor(self, other: Self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for Uint {
    type Output = Uint;
    fn bitxor(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uint> for u64 {
    type Output = Uint;
    fn bitxor(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uint {
    type Output = Uint;
    fn not(self) -> Uint {
        Uint(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uint {
    type Output = Uint;
    fn shl(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uint {
    type Output = Uint;
    fn shl(self, other: i32) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uint {
    type Output = Uint;
    fn shl(self, other: i8) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uint {
    type Output = Uint;
    fn shl(self, other: i16) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uint {
    type Output = Uint;
    fn shl(self, other: i64) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uint {
    type Output = Uint;
    fn shl(self, other: u32) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uint {
    type Output = Uint;
    fn shl(self, other: u8) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uint {
    type Output = Uint;
    fn shl(self, other: u16) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uint {
    type Output = Uint;
    fn shl(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uint {
    type Output = Uint;
    fn shl(self, other: usize) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uint {
    type Output = Uint;
    fn shr(self, other: Uint) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uint {
    type Output = Uint;
    fn shr(self, other: i32) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uint {
    type Output = Uint;
    fn shr(self, other: i8) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uint {
    type Output = Uint;
    fn shr(self, other: i16) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uint {
    type Output = Uint;
    fn shr(self, other: i64) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uint {
    type Output = Uint;
    fn shr(self, other: u32) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uint {
    type Output = Uint;
    fn shr(self, other: u8) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uint {
    type Output = Uint;
    fn shr(self, other: u16) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uint {
    type Output = Uint;
    fn shr(self, other: u64) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uint {
    type Output = Uint;
    fn shr(self, other: usize) -> Uint {
        Uint(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uint {}

impl Ord for Uint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uint8(pub Arc<GoCell<Option<u8>>>);

impl Clone for Uint8 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uint8(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uint8 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uint8 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uint8 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for Uint8 {
    fn eq(&self, other: &u8) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uint8 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for Uint8 {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uint8> for u8 {
    fn eq(&self, other: &Uint8) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uint8> for u8 {
    fn partial_cmp(&self, other: &Uint8) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uint8 {
    type Output = Uint8;
    fn add(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for Uint8 {
    type Output = Uint8;
    fn add(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uint8> for u8 {
    type Output = Uint8;
    fn add(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uint8 {
    type Output = Uint8;
    fn sub(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for Uint8 {
    type Output = Uint8;
    fn sub(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uint8> for u8 {
    type Output = Uint8;
    fn sub(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uint8 {
    type Output = Uint8;
    fn mul(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for Uint8 {
    type Output = Uint8;
    fn mul(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uint8> for u8 {
    type Output = Uint8;
    fn mul(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uint8 {
    type Output = Uint8;
    fn div(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for Uint8 {
    type Output = Uint8;
    fn div(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uint8> for u8 {
    type Output = Uint8;
    fn div(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uint8 {
    type Output = Uint8;
    fn rem(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for Uint8 {
    type Output = Uint8;
    fn rem(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uint8> for u8 {
    type Output = Uint8;
    fn rem(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uint8 {
    type Output = Uint8;
    fn bitand(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for Uint8 {
    type Output = Uint8;
    fn bitand(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uint8> for u8 {
    type Output = Uint8;
    fn bitand(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uint8 {
    type Output = Uint8;
    fn bitor(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for Uint8 {
    type Output = Uint8;
    fn bitor(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uint8> for u8 {
    type Output = Uint8;
    fn bitor(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uint8 {
    type Output = Uint8;
    fn bitxor(self, other: Self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for Uint8 {
    type Output = Uint8;
    fn bitxor(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uint8> for u8 {
    type Output = Uint8;
    fn bitxor(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uint8 {
    type Output = Uint8;
    fn not(self) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uint8 {
    type Output = Uint8;
    fn shl(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: i32) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: i8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: i16) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: i64) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: u32) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: u16) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: u64) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uint8 {
    type Output = Uint8;
    fn shl(self, other: usize) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uint8 {
    type Output = Uint8;
    fn shr(self, other: Uint8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: i32) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: i8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: i16) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: i64) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: u32) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: u8) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: u16) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: u64) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uint8 {
    type Output = Uint8;
    fn shr(self, other: usize) -> Uint8 {
        Uint8(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uint8 {}

impl Ord for Uint8 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uint16(pub Arc<GoCell<Option<u16>>>);

impl Clone for Uint16 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uint16(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uint16 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uint16 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uint16 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u16> for Uint16 {
    fn eq(&self, other: &u16) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uint16 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u16> for Uint16 {
    fn partial_cmp(&self, other: &u16) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uint16> for u16 {
    fn eq(&self, other: &Uint16) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uint16> for u16 {
    fn partial_cmp(&self, other: &Uint16) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uint16 {
    type Output = Uint16;
    fn add(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u16> for Uint16 {
    type Output = Uint16;
    fn add(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uint16> for u16 {
    type Output = Uint16;
    fn add(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uint16 {
    type Output = Uint16;
    fn sub(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u16> for Uint16 {
    type Output = Uint16;
    fn sub(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uint16> for u16 {
    type Output = Uint16;
    fn sub(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uint16 {
    type Output = Uint16;
    fn mul(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u16> for Uint16 {
    type Output = Uint16;
    fn mul(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uint16> for u16 {
    type Output = Uint16;
    fn mul(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uint16 {
    type Output = Uint16;
    fn div(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u16> for Uint16 {
    type Output = Uint16;
    fn div(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uint16> for u16 {
    type Output = Uint16;
    fn div(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uint16 {
    type Output = Uint16;
    fn rem(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u16> for Uint16 {
    type Output = Uint16;
    fn rem(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uint16> for u16 {
    type Output = Uint16;
    fn rem(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uint16 {
    type Output = Uint16;
    fn bitand(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u16> for Uint16 {
    type Output = Uint16;
    fn bitand(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uint16> for u16 {
    type Output = Uint16;
    fn bitand(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uint16 {
    type Output = Uint16;
    fn bitor(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u16> for Uint16 {
    type Output = Uint16;
    fn bitor(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uint16> for u16 {
    type Output = Uint16;
    fn bitor(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uint16 {
    type Output = Uint16;
    fn bitxor(self, other: Self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u16> for Uint16 {
    type Output = Uint16;
    fn bitxor(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uint16> for u16 {
    type Output = Uint16;
    fn bitxor(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uint16 {
    type Output = Uint16;
    fn not(self) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uint16 {
    type Output = Uint16;
    fn shl(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: i32) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: i8) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: i16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: i64) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: u32) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: u8) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: u64) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uint16 {
    type Output = Uint16;
    fn shl(self, other: usize) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uint16 {
    type Output = Uint16;
    fn shr(self, other: Uint16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: i32) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: i8) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: i16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: i64) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: u32) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: u8) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: u16) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: u64) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uint16 {
    type Output = Uint16;
    fn shr(self, other: usize) -> Uint16 {
        Uint16(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uint16 {}

impl Ord for Uint16 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uint32(pub Arc<GoCell<Option<u32>>>);

impl Clone for Uint32 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uint32(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uint32 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uint32 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uint32 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u32> for Uint32 {
    fn eq(&self, other: &u32) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uint32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u32> for Uint32 {
    fn partial_cmp(&self, other: &u32) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uint32> for u32 {
    fn eq(&self, other: &Uint32) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uint32> for u32 {
    fn partial_cmp(&self, other: &Uint32) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uint32 {
    type Output = Uint32;
    fn add(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u32> for Uint32 {
    type Output = Uint32;
    fn add(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uint32> for u32 {
    type Output = Uint32;
    fn add(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uint32 {
    type Output = Uint32;
    fn sub(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u32> for Uint32 {
    type Output = Uint32;
    fn sub(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uint32> for u32 {
    type Output = Uint32;
    fn sub(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uint32 {
    type Output = Uint32;
    fn mul(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u32> for Uint32 {
    type Output = Uint32;
    fn mul(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uint32> for u32 {
    type Output = Uint32;
    fn mul(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uint32 {
    type Output = Uint32;
    fn div(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u32> for Uint32 {
    type Output = Uint32;
    fn div(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uint32> for u32 {
    type Output = Uint32;
    fn div(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uint32 {
    type Output = Uint32;
    fn rem(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u32> for Uint32 {
    type Output = Uint32;
    fn rem(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uint32> for u32 {
    type Output = Uint32;
    fn rem(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uint32 {
    type Output = Uint32;
    fn bitand(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u32> for Uint32 {
    type Output = Uint32;
    fn bitand(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uint32> for u32 {
    type Output = Uint32;
    fn bitand(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uint32 {
    type Output = Uint32;
    fn bitor(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u32> for Uint32 {
    type Output = Uint32;
    fn bitor(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uint32> for u32 {
    type Output = Uint32;
    fn bitor(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uint32 {
    type Output = Uint32;
    fn bitxor(self, other: Self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u32> for Uint32 {
    type Output = Uint32;
    fn bitxor(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uint32> for u32 {
    type Output = Uint32;
    fn bitxor(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uint32 {
    type Output = Uint32;
    fn not(self) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uint32 {
    type Output = Uint32;
    fn shl(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: i32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: i8) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: i16) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: i64) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: u8) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: u16) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: u64) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uint32 {
    type Output = Uint32;
    fn shl(self, other: usize) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uint32 {
    type Output = Uint32;
    fn shr(self, other: Uint32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: i32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: i8) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: i16) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: i64) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: u32) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: u8) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: u16) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: u64) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uint32 {
    type Output = Uint32;
    fn shr(self, other: usize) -> Uint32 {
        Uint32(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uint32 {}

impl Ord for Uint32 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uint64(pub Arc<GoCell<Option<u64>>>);

impl Clone for Uint64 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uint64(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uint64 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uint64 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uint64 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for Uint64 {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uint64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for Uint64 {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uint64> for u64 {
    fn eq(&self, other: &Uint64) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uint64> for u64 {
    fn partial_cmp(&self, other: &Uint64) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uint64 {
    type Output = Uint64;
    fn add(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for Uint64 {
    type Output = Uint64;
    fn add(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uint64> for u64 {
    type Output = Uint64;
    fn add(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uint64 {
    type Output = Uint64;
    fn sub(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for Uint64 {
    type Output = Uint64;
    fn sub(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uint64> for u64 {
    type Output = Uint64;
    fn sub(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uint64 {
    type Output = Uint64;
    fn mul(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for Uint64 {
    type Output = Uint64;
    fn mul(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uint64> for u64 {
    type Output = Uint64;
    fn mul(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uint64 {
    type Output = Uint64;
    fn div(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for Uint64 {
    type Output = Uint64;
    fn div(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uint64> for u64 {
    type Output = Uint64;
    fn div(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uint64 {
    type Output = Uint64;
    fn rem(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for Uint64 {
    type Output = Uint64;
    fn rem(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uint64> for u64 {
    type Output = Uint64;
    fn rem(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uint64 {
    type Output = Uint64;
    fn bitand(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for Uint64 {
    type Output = Uint64;
    fn bitand(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uint64> for u64 {
    type Output = Uint64;
    fn bitand(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uint64 {
    type Output = Uint64;
    fn bitor(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for Uint64 {
    type Output = Uint64;
    fn bitor(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uint64> for u64 {
    type Output = Uint64;
    fn bitor(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uint64 {
    type Output = Uint64;
    fn bitxor(self, other: Self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for Uint64 {
    type Output = Uint64;
    fn bitxor(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uint64> for u64 {
    type Output = Uint64;
    fn bitxor(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uint64 {
    type Output = Uint64;
    fn not(self) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uint64 {
    type Output = Uint64;
    fn shl(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: i32) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: i8) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: i16) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: i64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: u32) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: u8) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: u16) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uint64 {
    type Output = Uint64;
    fn shl(self, other: usize) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uint64 {
    type Output = Uint64;
    fn shr(self, other: Uint64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: i32) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: i8) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: i16) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: i64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: u32) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: u8) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: u16) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: u64) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uint64 {
    type Output = Uint64;
    fn shr(self, other: usize) -> Uint64 {
        Uint64(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uint64 {}

impl Ord for Uint64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Uptr(pub Arc<GoCell<Option<usize>>>);

impl Clone for Uptr {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Uptr(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Uptr {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Uptr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Uptr {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<usize> for Uptr {
    fn eq(&self, other: &usize) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Uptr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<usize> for Uptr {
    fn partial_cmp(&self, other: &usize) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Uptr> for usize {
    fn eq(&self, other: &Uptr) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Uptr> for usize {
    fn partial_cmp(&self, other: &Uptr) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Uptr {
    type Output = Uptr;
    fn add(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<usize> for Uptr {
    type Output = Uptr;
    fn add(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Uptr> for usize {
    type Output = Uptr;
    fn add(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Uptr {
    type Output = Uptr;
    fn sub(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<usize> for Uptr {
    type Output = Uptr;
    fn sub(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Uptr> for usize {
    type Output = Uptr;
    fn sub(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Uptr {
    type Output = Uptr;
    fn mul(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<usize> for Uptr {
    type Output = Uptr;
    fn mul(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Uptr> for usize {
    type Output = Uptr;
    fn mul(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Uptr {
    type Output = Uptr;
    fn div(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<usize> for Uptr {
    type Output = Uptr;
    fn div(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Uptr> for usize {
    type Output = Uptr;
    fn div(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Uptr {
    type Output = Uptr;
    fn rem(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<usize> for Uptr {
    type Output = Uptr;
    fn rem(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Uptr> for usize {
    type Output = Uptr;
    fn rem(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Uptr {
    type Output = Uptr;
    fn bitand(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<usize> for Uptr {
    type Output = Uptr;
    fn bitand(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Uptr> for usize {
    type Output = Uptr;
    fn bitand(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Uptr {
    type Output = Uptr;
    fn bitor(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<usize> for Uptr {
    type Output = Uptr;
    fn bitor(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Uptr> for usize {
    type Output = Uptr;
    fn bitor(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Uptr {
    type Output = Uptr;
    fn bitxor(self, other: Self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<usize> for Uptr {
    type Output = Uptr;
    fn bitxor(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Uptr> for usize {
    type Output = Uptr;
    fn bitxor(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Uptr {
    type Output = Uptr;
    fn not(self) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Uptr {
    type Output = Uptr;
    fn shl(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Uptr {
    type Output = Uptr;
    fn shl(self, other: i32) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Uptr {
    type Output = Uptr;
    fn shl(self, other: i8) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Uptr {
    type Output = Uptr;
    fn shl(self, other: i16) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Uptr {
    type Output = Uptr;
    fn shl(self, other: i64) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Uptr {
    type Output = Uptr;
    fn shl(self, other: u32) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Uptr {
    type Output = Uptr;
    fn shl(self, other: u8) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Uptr {
    type Output = Uptr;
    fn shl(self, other: u16) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Uptr {
    type Output = Uptr;
    fn shl(self, other: u64) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Uptr {
    type Output = Uptr;
    fn shl(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Uptr {
    type Output = Uptr;
    fn shr(self, other: Uptr) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Uptr {
    type Output = Uptr;
    fn shr(self, other: i32) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Uptr {
    type Output = Uptr;
    fn shr(self, other: i8) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Uptr {
    type Output = Uptr;
    fn shr(self, other: i16) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Uptr {
    type Output = Uptr;
    fn shr(self, other: i64) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Uptr {
    type Output = Uptr;
    fn shr(self, other: u32) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Uptr {
    type Output = Uptr;
    fn shr(self, other: u8) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Uptr {
    type Output = Uptr;
    fn shr(self, other: u16) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Uptr {
    type Output = Uptr;
    fn shr(self, other: u64) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Uptr {
    type Output = Uptr;
    fn shr(self, other: usize) -> Uptr {
        Uptr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Uptr {}

impl Ord for Uptr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct F32(pub Arc<GoCell<Option<f32>>>);

impl Clone for F32 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        F32(Arc::new(GoCell::new(__value)))
    }
}

impl Default for F32 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for F32 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, true))
    }
}

impl PartialEq for F32 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f32> for F32 {
    fn eq(&self, other: &f32) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for F32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f32> for F32 {
    fn partial_cmp(&self, other: &f32) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<F32> for f32 {
    fn eq(&self, other: &F32) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<F32> for f32 {
    fn partial_cmp(&self, other: &F32) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for F32 {
    type Output = F32;
    fn add(self, other: Self) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f32> for F32 {
    type Output = F32;
    fn add(self, other: f32) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<F32> for f32 {
    type Output = F32;
    fn add(self, other: F32) -> F32 {
        F32(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for F32 {
    type Output = F32;
    fn sub(self, other: Self) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f32> for F32 {
    type Output = F32;
    fn sub(self, other: f32) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<F32> for f32 {
    type Output = F32;
    fn sub(self, other: F32) -> F32 {
        F32(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for F32 {
    type Output = F32;
    fn mul(self, other: Self) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f32> for F32 {
    type Output = F32;
    fn mul(self, other: f32) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<F32> for f32 {
    type Output = F32;
    fn mul(self, other: F32) -> F32 {
        F32(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for F32 {
    type Output = F32;
    fn div(self, other: Self) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f32> for F32 {
    type Output = F32;
    fn div(self, other: f32) -> F32 {
        F32(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<F32> for f32 {
    type Output = F32;
    fn div(self, other: F32) -> F32 {
        F32(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for F32 {
    type Output = F32;
    fn neg(self) -> F32 {
        F32(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct F64(pub Arc<GoCell<Option<f64>>>);

impl Clone for F64 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        F64(Arc::new(GoCell::new(__value)))
    }
}

impl Default for F64 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for F64 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for F64 {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for F64 {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for F64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for F64 {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<F64> for f64 {
    fn eq(&self, other: &F64) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<F64> for f64 {
    fn partial_cmp(&self, other: &F64) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for F64 {
    type Output = F64;
    fn add(self, other: Self) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for F64 {
    type Output = F64;
    fn add(self, other: f64) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<F64> for f64 {
    type Output = F64;
    fn add(self, other: F64) -> F64 {
        F64(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for F64 {
    type Output = F64;
    fn sub(self, other: Self) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for F64 {
    type Output = F64;
    fn sub(self, other: f64) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<F64> for f64 {
    type Output = F64;
    fn sub(self, other: F64) -> F64 {
        F64(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for F64 {
    type Output = F64;
    fn mul(self, other: Self) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for F64 {
    type Output = F64;
    fn mul(self, other: f64) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<F64> for f64 {
    type Output = F64;
    fn mul(self, other: F64) -> F64 {
        F64(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for F64 {
    type Output = F64;
    fn div(self, other: Self) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for F64 {
    type Output = F64;
    fn div(self, other: f64) -> F64 {
        F64(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<F64> for f64 {
    type Output = F64;
    fn div(self, other: F64) -> F64 {
        F64(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for F64 {
    type Output = F64;
    fn neg(self) -> F64 {
        F64(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct C64(pub Arc<GoCell<Option<num::Complex<f32>>>>);

impl Clone for C64 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        C64(Arc::new(GoCell::new(__value)))
    }
}

impl Default for C64 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}


#[derive(Debug)]
pub struct C128(pub Arc<GoCell<Option<num::Complex<f64>>>>);

impl Clone for C128 {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        C128(Arc::new(GoCell::new(__value)))
    }
}

impl Default for C128 {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}


#[derive(Debug)]
pub struct Str(pub Arc<GoCell<Option<String>>>);

impl Clone for Str {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Str(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Str {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Str {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Str {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Str {}

impl Ord for Str {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Str {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Str {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Str {
    type Output = Str;
    fn add(self, other: Self) -> Str {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Str(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Str {
    type Output = Str;
    fn add(self, other: String) -> Str {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Str(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Str {
    type Output = Str;
    fn add(self, other: &str) -> Str {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Str(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone, Default)]
pub struct Slice(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for Slice {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct Array(pub Arc<GoCell<Option<[i64; 2]>>>);

impl Default for Array {
    fn default() -> Self {
        Array(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl Array {
    pub fn __go_value_clone(&self) -> Self {
        Array(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Array {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Array {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct One(pub Arc<GoCell<Option<[i64; 1]>>>);

impl Default for One {
    fn default() -> Self {
        One(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl One {
    pub fn __go_value_clone(&self) -> Self {
        One(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for One {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for One {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone, Default)]
pub struct Map(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>);

impl Display for Map {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_map(&self.0))
    }
}


pub type Chan = GoChannel<i64>;


pub type Func = Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>;


#[derive(Debug, Clone, Default)]
pub struct Ptr(pub Arc<GoCell<Option<i64>>>);


#[derive(Debug, Clone, Default)]
pub struct UPtr(pub Arc<GoCell<Option<usize>>>);


#[derive(Debug, Clone)]
pub struct Point {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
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
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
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
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.y.lock().unwrap().as_ref().cloned() };
            let __right = { other.y.lock().unwrap().as_ref().cloned() };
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
impl PartialEq for Empty {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl Eq for Empty {}

impl PartialOrd for Empty {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Empty {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone, Default)]
pub struct Wrap {
    pub p: Arc<GoCell<Option<i64>>>,
}

impl Wrap {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.p.clone();
        Self {
            p: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Wrap {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.p.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Wrap {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.p.lock().unwrap().is_some(); let __right_some = other.p.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.p, &other.p)) }
        )
    }
}

impl Eq for Wrap {}

impl PartialOrd for Wrap {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Wrap {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left_some = self.p.lock().unwrap().is_some();
            let __right_some = other.p.lock().unwrap().is_some();
            let __ord = match (__left_some, __right_some) {
                (false, false) => std::cmp::Ordering::Equal,
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => (Arc::as_ptr(&self.p) as usize).cmp(&(Arc::as_ptr(&other.p) as usize)),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug)]
pub struct Nested(pub Arc<GoCell<Option<i64>>>);

impl Clone for Nested {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Nested(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Nested {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Nested {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Nested {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Nested {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Nested {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Nested {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Nested> for i64 {
    fn eq(&self, other: &Nested) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Nested> for i64 {
    fn partial_cmp(&self, other: &Nested) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Nested {
    type Output = Nested;
    fn add(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Nested {
    type Output = Nested;
    fn add(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Nested> for i64 {
    type Output = Nested;
    fn add(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Nested {
    type Output = Nested;
    fn sub(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Nested {
    type Output = Nested;
    fn sub(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Nested> for i64 {
    type Output = Nested;
    fn sub(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Nested {
    type Output = Nested;
    fn mul(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Nested {
    type Output = Nested;
    fn mul(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Nested> for i64 {
    type Output = Nested;
    fn mul(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Nested {
    type Output = Nested;
    fn div(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Nested {
    type Output = Nested;
    fn div(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Nested> for i64 {
    type Output = Nested;
    fn div(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Nested {
    type Output = Nested;
    fn neg(self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Nested {
    type Output = Nested;
    fn rem(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Nested {
    type Output = Nested;
    fn rem(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Nested> for i64 {
    type Output = Nested;
    fn rem(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Nested {
    type Output = Nested;
    fn bitand(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Nested {
    type Output = Nested;
    fn bitand(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Nested> for i64 {
    type Output = Nested;
    fn bitand(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Nested {
    type Output = Nested;
    fn bitor(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Nested {
    type Output = Nested;
    fn bitor(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Nested> for i64 {
    type Output = Nested;
    fn bitor(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Nested {
    type Output = Nested;
    fn bitxor(self, other: Self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Nested {
    type Output = Nested;
    fn bitxor(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Nested> for i64 {
    type Output = Nested;
    fn bitxor(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Nested {
    type Output = Nested;
    fn not(self) -> Nested {
        Nested(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Nested {
    type Output = Nested;
    fn shl(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Nested {
    type Output = Nested;
    fn shl(self, other: i32) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Nested {
    type Output = Nested;
    fn shl(self, other: i8) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Nested {
    type Output = Nested;
    fn shl(self, other: i16) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Nested {
    type Output = Nested;
    fn shl(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Nested {
    type Output = Nested;
    fn shl(self, other: u32) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Nested {
    type Output = Nested;
    fn shl(self, other: u8) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Nested {
    type Output = Nested;
    fn shl(self, other: u16) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Nested {
    type Output = Nested;
    fn shl(self, other: u64) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Nested {
    type Output = Nested;
    fn shl(self, other: usize) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Nested {
    type Output = Nested;
    fn shr(self, other: Nested) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Nested {
    type Output = Nested;
    fn shr(self, other: i32) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Nested {
    type Output = Nested;
    fn shr(self, other: i8) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Nested {
    type Output = Nested;
    fn shr(self, other: i16) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Nested {
    type Output = Nested;
    fn shr(self, other: i64) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Nested {
    type Output = Nested;
    fn shr(self, other: u32) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Nested {
    type Output = Nested;
    fn shr(self, other: u8) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Nested {
    type Output = Nested;
    fn shr(self, other: u16) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Nested {
    type Output = Nested;
    fn shr(self, other: u64) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Nested {
    type Output = Nested;
    fn shr(self, other: usize) -> Nested {
        Nested(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Nested {}

impl Ord for Nested {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct ErrInt(pub Arc<GoCell<Option<i64>>>);

impl Clone for ErrInt {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        ErrInt(Arc::new(GoCell::new(__value)))
    }
}

impl Default for ErrInt {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for ErrInt {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for ErrInt {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for ErrInt {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for ErrInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for ErrInt {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<ErrInt> for i64 {
    fn eq(&self, other: &ErrInt) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<ErrInt> for i64 {
    fn partial_cmp(&self, other: &ErrInt) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for ErrInt {
    type Output = ErrInt;
    fn add(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for ErrInt {
    type Output = ErrInt;
    fn add(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<ErrInt> for i64 {
    type Output = ErrInt;
    fn add(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for ErrInt {
    type Output = ErrInt;
    fn sub(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for ErrInt {
    type Output = ErrInt;
    fn sub(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<ErrInt> for i64 {
    type Output = ErrInt;
    fn sub(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for ErrInt {
    type Output = ErrInt;
    fn mul(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for ErrInt {
    type Output = ErrInt;
    fn mul(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<ErrInt> for i64 {
    type Output = ErrInt;
    fn mul(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for ErrInt {
    type Output = ErrInt;
    fn div(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for ErrInt {
    type Output = ErrInt;
    fn div(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<ErrInt> for i64 {
    type Output = ErrInt;
    fn div(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for ErrInt {
    type Output = ErrInt;
    fn neg(self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for ErrInt {
    type Output = ErrInt;
    fn rem(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for ErrInt {
    type Output = ErrInt;
    fn rem(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<ErrInt> for i64 {
    type Output = ErrInt;
    fn rem(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for ErrInt {
    type Output = ErrInt;
    fn bitand(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for ErrInt {
    type Output = ErrInt;
    fn bitand(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<ErrInt> for i64 {
    type Output = ErrInt;
    fn bitand(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for ErrInt {
    type Output = ErrInt;
    fn bitor(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for ErrInt {
    type Output = ErrInt;
    fn bitor(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<ErrInt> for i64 {
    type Output = ErrInt;
    fn bitor(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for ErrInt {
    type Output = ErrInt;
    fn bitxor(self, other: Self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for ErrInt {
    type Output = ErrInt;
    fn bitxor(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<ErrInt> for i64 {
    type Output = ErrInt;
    fn bitxor(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for ErrInt {
    type Output = ErrInt;
    fn not(self) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: i32) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: i8) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: i16) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: u32) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: u8) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: u16) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: u64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for ErrInt {
    type Output = ErrInt;
    fn shl(self, other: usize) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: ErrInt) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: i32) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: i8) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: i16) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: i64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: u32) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: u8) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: u16) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: u64) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for ErrInt {
    type Output = ErrInt;
    fn shr(self, other: usize) -> ErrInt {
        ErrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for ErrInt {}

impl Ord for ErrInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct StrInt(pub Arc<GoCell<Option<i64>>>);

impl Clone for StrInt {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        StrInt(Arc::new(GoCell::new(__value)))
    }
}

impl Default for StrInt {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for StrInt {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for StrInt {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for StrInt {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for StrInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for StrInt {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<StrInt> for i64 {
    fn eq(&self, other: &StrInt) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<StrInt> for i64 {
    fn partial_cmp(&self, other: &StrInt) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for StrInt {
    type Output = StrInt;
    fn add(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for StrInt {
    type Output = StrInt;
    fn add(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<StrInt> for i64 {
    type Output = StrInt;
    fn add(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for StrInt {
    type Output = StrInt;
    fn sub(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for StrInt {
    type Output = StrInt;
    fn sub(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<StrInt> for i64 {
    type Output = StrInt;
    fn sub(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for StrInt {
    type Output = StrInt;
    fn mul(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for StrInt {
    type Output = StrInt;
    fn mul(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<StrInt> for i64 {
    type Output = StrInt;
    fn mul(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for StrInt {
    type Output = StrInt;
    fn div(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for StrInt {
    type Output = StrInt;
    fn div(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<StrInt> for i64 {
    type Output = StrInt;
    fn div(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for StrInt {
    type Output = StrInt;
    fn neg(self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for StrInt {
    type Output = StrInt;
    fn rem(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for StrInt {
    type Output = StrInt;
    fn rem(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<StrInt> for i64 {
    type Output = StrInt;
    fn rem(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for StrInt {
    type Output = StrInt;
    fn bitand(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for StrInt {
    type Output = StrInt;
    fn bitand(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<StrInt> for i64 {
    type Output = StrInt;
    fn bitand(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for StrInt {
    type Output = StrInt;
    fn bitor(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for StrInt {
    type Output = StrInt;
    fn bitor(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<StrInt> for i64 {
    type Output = StrInt;
    fn bitor(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for StrInt {
    type Output = StrInt;
    fn bitxor(self, other: Self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for StrInt {
    type Output = StrInt;
    fn bitxor(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<StrInt> for i64 {
    type Output = StrInt;
    fn bitxor(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for StrInt {
    type Output = StrInt;
    fn not(self) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for StrInt {
    type Output = StrInt;
    fn shl(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for StrInt {
    type Output = StrInt;
    fn shl(self, other: i32) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for StrInt {
    type Output = StrInt;
    fn shl(self, other: i8) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for StrInt {
    type Output = StrInt;
    fn shl(self, other: i16) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for StrInt {
    type Output = StrInt;
    fn shl(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for StrInt {
    type Output = StrInt;
    fn shl(self, other: u32) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for StrInt {
    type Output = StrInt;
    fn shl(self, other: u8) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for StrInt {
    type Output = StrInt;
    fn shl(self, other: u16) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for StrInt {
    type Output = StrInt;
    fn shl(self, other: u64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for StrInt {
    type Output = StrInt;
    fn shl(self, other: usize) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for StrInt {
    type Output = StrInt;
    fn shr(self, other: StrInt) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for StrInt {
    type Output = StrInt;
    fn shr(self, other: i32) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for StrInt {
    type Output = StrInt;
    fn shr(self, other: i8) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for StrInt {
    type Output = StrInt;
    fn shr(self, other: i16) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for StrInt {
    type Output = StrInt;
    fn shr(self, other: i64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for StrInt {
    type Output = StrInt;
    fn shr(self, other: u32) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for StrInt {
    type Output = StrInt;
    fn shr(self, other: u8) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for StrInt {
    type Output = StrInt;
    fn shr(self, other: u16) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for StrInt {
    type Output = StrInt;
    fn shr(self, other: u64) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for StrInt {
    type Output = StrInt;
    fn shr(self, other: usize) -> StrInt {
        StrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for StrInt {}

impl Ord for StrInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Both(pub Arc<GoCell<Option<String>>>);

impl Clone for Both {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Both(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Both {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Both {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Both {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Both {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Both {}

impl Ord for Both {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Both {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Both {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Both {
    type Output = Both;
    fn add(self, other: Self) -> Both {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Both(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Both {
    type Output = Both;
    fn add(self, other: String) -> Both {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Both(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Both {
    type Output = Both;
    fn add(self, other: &str) -> Both {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Both(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone)]
pub struct PtrErr {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl PtrErr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for PtrErr {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for PtrErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for PtrErr {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for PtrErr {}

impl PartialOrd for PtrErr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for PtrErr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.n.lock().unwrap().as_ref().cloned() };
            let __right = { other.n.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct PtrStr {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl PtrStr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for PtrStr {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl PtrStr {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}

impl std::fmt::Display for PtrStr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for PtrStr {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for PtrStr {}

impl PartialOrd for PtrStr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for PtrStr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.n.lock().unwrap().as_ref().cloned() };
            let __right = { other.n.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct ValErr {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl ValErr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for ValErr {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for ValErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for ValErr {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for ValErr {}

impl PartialOrd for ValErr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for ValErr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.n.lock().unwrap().as_ref().cloned() };
            let __right = { other.n.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug)]
pub struct ErrPtrInt(pub Arc<GoCell<Option<i64>>>);

impl Clone for ErrPtrInt {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        ErrPtrInt(Arc::new(GoCell::new(__value)))
    }
}

impl Default for ErrPtrInt {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for ErrPtrInt {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for ErrPtrInt {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for ErrPtrInt {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for ErrPtrInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for ErrPtrInt {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<ErrPtrInt> for i64 {
    fn eq(&self, other: &ErrPtrInt) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<ErrPtrInt> for i64 {
    fn partial_cmp(&self, other: &ErrPtrInt) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for ErrPtrInt {
    type Output = ErrPtrInt;
    fn add(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn add(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn add(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for ErrPtrInt {
    type Output = ErrPtrInt;
    fn sub(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn sub(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn sub(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for ErrPtrInt {
    type Output = ErrPtrInt;
    fn mul(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn mul(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn mul(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for ErrPtrInt {
    type Output = ErrPtrInt;
    fn div(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn div(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn div(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for ErrPtrInt {
    type Output = ErrPtrInt;
    fn neg(self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for ErrPtrInt {
    type Output = ErrPtrInt;
    fn rem(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn rem(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn rem(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitand(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitand(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn bitand(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitor(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitor(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn bitor(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitxor(self, other: Self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn bitxor(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<ErrPtrInt> for i64 {
    type Output = ErrPtrInt;
    fn bitxor(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for ErrPtrInt {
    type Output = ErrPtrInt;
    fn not(self) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: i32) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: i8) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: i16) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: u32) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: u8) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: u16) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: u64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shl(self, other: usize) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: ErrPtrInt) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: i32) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: i8) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: i16) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: i64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: u32) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: u8) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: u16) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: u64) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for ErrPtrInt {
    type Output = ErrPtrInt;
    fn shr(self, other: usize) -> ErrPtrInt {
        ErrPtrInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for ErrPtrInt {}

impl Ord for ErrPtrInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct Embeds {
    pub err_int: Arc<GoCell<Option<ErrInt>>>,
}

impl Embeds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.err_int.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            err_int: __go_clone_0_0,
        }
    }
}


impl Default for Embeds {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(ErrInt(Arc::new(GoCell::new(Some(0)))))));
        Self {
            err_int: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Embeds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.err_int.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Embeds {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.err_int.lock().unwrap().as_ref().cloned() }; let __right = { other.err_int.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Embeds {}

impl PartialOrd for Embeds {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Embeds {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.err_int.lock().unwrap().as_ref().cloned() };
            let __right = { other.err_int.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone, Default)]
pub struct EmbedsIface {
    pub error: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
}

impl EmbedsIface {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.error.clone();
        Self {
            error: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for EmbedsIface {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl std::fmt::Debug for EmbedsIface {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
impl PartialEq for EmbedsIface {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.error.lock().unwrap().as_ref().cloned() }; let __right = { other.error.lock().unwrap().as_ref().cloned() }; match (__left.as_ref(), __right.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }
        )
    }
}

impl Eq for EmbedsIface {}

impl PartialOrd for EmbedsIface {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for EmbedsIface {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.error.lock().unwrap().as_ref().cloned() };
            let __right = { other.error.lock().unwrap().as_ref().cloned() };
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


#[derive(Debug)]
pub struct WrongError(pub Arc<GoCell<Option<i64>>>);

impl Clone for WrongError {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        WrongError(Arc::new(GoCell::new(__value)))
    }
}

impl Default for WrongError {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for WrongError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for WrongError {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for WrongError {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for WrongError {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for WrongError {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<WrongError> for i64 {
    fn eq(&self, other: &WrongError) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<WrongError> for i64 {
    fn partial_cmp(&self, other: &WrongError) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for WrongError {
    type Output = WrongError;
    fn add(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for WrongError {
    type Output = WrongError;
    fn add(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<WrongError> for i64 {
    type Output = WrongError;
    fn add(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for WrongError {
    type Output = WrongError;
    fn sub(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for WrongError {
    type Output = WrongError;
    fn sub(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<WrongError> for i64 {
    type Output = WrongError;
    fn sub(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for WrongError {
    type Output = WrongError;
    fn mul(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for WrongError {
    type Output = WrongError;
    fn mul(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<WrongError> for i64 {
    type Output = WrongError;
    fn mul(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for WrongError {
    type Output = WrongError;
    fn div(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for WrongError {
    type Output = WrongError;
    fn div(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<WrongError> for i64 {
    type Output = WrongError;
    fn div(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for WrongError {
    type Output = WrongError;
    fn neg(self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for WrongError {
    type Output = WrongError;
    fn rem(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for WrongError {
    type Output = WrongError;
    fn rem(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<WrongError> for i64 {
    type Output = WrongError;
    fn rem(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for WrongError {
    type Output = WrongError;
    fn bitand(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for WrongError {
    type Output = WrongError;
    fn bitand(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<WrongError> for i64 {
    type Output = WrongError;
    fn bitand(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for WrongError {
    type Output = WrongError;
    fn bitor(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for WrongError {
    type Output = WrongError;
    fn bitor(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<WrongError> for i64 {
    type Output = WrongError;
    fn bitor(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for WrongError {
    type Output = WrongError;
    fn bitxor(self, other: Self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for WrongError {
    type Output = WrongError;
    fn bitxor(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<WrongError> for i64 {
    type Output = WrongError;
    fn bitxor(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for WrongError {
    type Output = WrongError;
    fn not(self) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for WrongError {
    type Output = WrongError;
    fn shl(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for WrongError {
    type Output = WrongError;
    fn shl(self, other: i32) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for WrongError {
    type Output = WrongError;
    fn shl(self, other: i8) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for WrongError {
    type Output = WrongError;
    fn shl(self, other: i16) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for WrongError {
    type Output = WrongError;
    fn shl(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for WrongError {
    type Output = WrongError;
    fn shl(self, other: u32) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for WrongError {
    type Output = WrongError;
    fn shl(self, other: u8) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for WrongError {
    type Output = WrongError;
    fn shl(self, other: u16) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for WrongError {
    type Output = WrongError;
    fn shl(self, other: u64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for WrongError {
    type Output = WrongError;
    fn shl(self, other: usize) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for WrongError {
    type Output = WrongError;
    fn shr(self, other: WrongError) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for WrongError {
    type Output = WrongError;
    fn shr(self, other: i32) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for WrongError {
    type Output = WrongError;
    fn shr(self, other: i8) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for WrongError {
    type Output = WrongError;
    fn shr(self, other: i16) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for WrongError {
    type Output = WrongError;
    fn shr(self, other: i64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for WrongError {
    type Output = WrongError;
    fn shr(self, other: u32) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for WrongError {
    type Output = WrongError;
    fn shr(self, other: u8) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for WrongError {
    type Output = WrongError;
    fn shr(self, other: u16) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for WrongError {
    type Output = WrongError;
    fn shr(self, other: u64) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for WrongError {
    type Output = WrongError;
    fn shr(self, other: usize) -> WrongError {
        WrongError(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for WrongError {}

impl Ord for WrongError {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct WrongString(pub Arc<GoCell<Option<i64>>>);

impl Clone for WrongString {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        WrongString(Arc::new(GoCell::new(__value)))
    }
}

impl Default for WrongString {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for WrongString {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for WrongString {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for WrongString {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for WrongString {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for WrongString {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<WrongString> for i64 {
    fn eq(&self, other: &WrongString) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<WrongString> for i64 {
    fn partial_cmp(&self, other: &WrongString) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for WrongString {
    type Output = WrongString;
    fn add(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for WrongString {
    type Output = WrongString;
    fn add(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<WrongString> for i64 {
    type Output = WrongString;
    fn add(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for WrongString {
    type Output = WrongString;
    fn sub(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for WrongString {
    type Output = WrongString;
    fn sub(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<WrongString> for i64 {
    type Output = WrongString;
    fn sub(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for WrongString {
    type Output = WrongString;
    fn mul(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for WrongString {
    type Output = WrongString;
    fn mul(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<WrongString> for i64 {
    type Output = WrongString;
    fn mul(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for WrongString {
    type Output = WrongString;
    fn div(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for WrongString {
    type Output = WrongString;
    fn div(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<WrongString> for i64 {
    type Output = WrongString;
    fn div(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for WrongString {
    type Output = WrongString;
    fn neg(self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for WrongString {
    type Output = WrongString;
    fn rem(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for WrongString {
    type Output = WrongString;
    fn rem(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<WrongString> for i64 {
    type Output = WrongString;
    fn rem(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for WrongString {
    type Output = WrongString;
    fn bitand(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for WrongString {
    type Output = WrongString;
    fn bitand(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<WrongString> for i64 {
    type Output = WrongString;
    fn bitand(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for WrongString {
    type Output = WrongString;
    fn bitor(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for WrongString {
    type Output = WrongString;
    fn bitor(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<WrongString> for i64 {
    type Output = WrongString;
    fn bitor(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for WrongString {
    type Output = WrongString;
    fn bitxor(self, other: Self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for WrongString {
    type Output = WrongString;
    fn bitxor(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<WrongString> for i64 {
    type Output = WrongString;
    fn bitxor(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for WrongString {
    type Output = WrongString;
    fn not(self) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for WrongString {
    type Output = WrongString;
    fn shl(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for WrongString {
    type Output = WrongString;
    fn shl(self, other: i32) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for WrongString {
    type Output = WrongString;
    fn shl(self, other: i8) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for WrongString {
    type Output = WrongString;
    fn shl(self, other: i16) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for WrongString {
    type Output = WrongString;
    fn shl(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for WrongString {
    type Output = WrongString;
    fn shl(self, other: u32) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for WrongString {
    type Output = WrongString;
    fn shl(self, other: u8) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for WrongString {
    type Output = WrongString;
    fn shl(self, other: u16) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for WrongString {
    type Output = WrongString;
    fn shl(self, other: u64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for WrongString {
    type Output = WrongString;
    fn shl(self, other: usize) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for WrongString {
    type Output = WrongString;
    fn shr(self, other: WrongString) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for WrongString {
    type Output = WrongString;
    fn shr(self, other: i32) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for WrongString {
    type Output = WrongString;
    fn shr(self, other: i8) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for WrongString {
    type Output = WrongString;
    fn shr(self, other: i16) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for WrongString {
    type Output = WrongString;
    fn shr(self, other: i64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for WrongString {
    type Output = WrongString;
    fn shr(self, other: u32) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for WrongString {
    type Output = WrongString;
    fn shr(self, other: u8) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for WrongString {
    type Output = WrongString;
    fn shr(self, other: u16) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for WrongString {
    type Output = WrongString;
    fn shr(self, other: u64) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for WrongString {
    type Output = WrongString;
    fn shr(self, other: usize) -> WrongString {
        WrongString(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for WrongString {}

impl Ord for WrongString {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct GoStr(pub Arc<GoCell<Option<i64>>>);

impl Clone for GoStr {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        GoStr(Arc::new(GoCell::new(__value)))
    }
}

impl Default for GoStr {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for GoStr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for GoStr {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for GoStr {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for GoStr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for GoStr {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<GoStr> for i64 {
    fn eq(&self, other: &GoStr) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<GoStr> for i64 {
    fn partial_cmp(&self, other: &GoStr) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for GoStr {
    type Output = GoStr;
    fn add(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for GoStr {
    type Output = GoStr;
    fn add(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<GoStr> for i64 {
    type Output = GoStr;
    fn add(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for GoStr {
    type Output = GoStr;
    fn sub(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for GoStr {
    type Output = GoStr;
    fn sub(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<GoStr> for i64 {
    type Output = GoStr;
    fn sub(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for GoStr {
    type Output = GoStr;
    fn mul(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for GoStr {
    type Output = GoStr;
    fn mul(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<GoStr> for i64 {
    type Output = GoStr;
    fn mul(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for GoStr {
    type Output = GoStr;
    fn div(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for GoStr {
    type Output = GoStr;
    fn div(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<GoStr> for i64 {
    type Output = GoStr;
    fn div(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for GoStr {
    type Output = GoStr;
    fn neg(self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for GoStr {
    type Output = GoStr;
    fn rem(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for GoStr {
    type Output = GoStr;
    fn rem(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<GoStr> for i64 {
    type Output = GoStr;
    fn rem(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for GoStr {
    type Output = GoStr;
    fn bitand(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for GoStr {
    type Output = GoStr;
    fn bitand(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<GoStr> for i64 {
    type Output = GoStr;
    fn bitand(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for GoStr {
    type Output = GoStr;
    fn bitor(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for GoStr {
    type Output = GoStr;
    fn bitor(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<GoStr> for i64 {
    type Output = GoStr;
    fn bitor(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for GoStr {
    type Output = GoStr;
    fn bitxor(self, other: Self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for GoStr {
    type Output = GoStr;
    fn bitxor(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<GoStr> for i64 {
    type Output = GoStr;
    fn bitxor(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for GoStr {
    type Output = GoStr;
    fn not(self) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for GoStr {
    type Output = GoStr;
    fn shl(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for GoStr {
    type Output = GoStr;
    fn shl(self, other: i32) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for GoStr {
    type Output = GoStr;
    fn shl(self, other: i8) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for GoStr {
    type Output = GoStr;
    fn shl(self, other: i16) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for GoStr {
    type Output = GoStr;
    fn shl(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for GoStr {
    type Output = GoStr;
    fn shl(self, other: u32) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for GoStr {
    type Output = GoStr;
    fn shl(self, other: u8) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for GoStr {
    type Output = GoStr;
    fn shl(self, other: u16) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for GoStr {
    type Output = GoStr;
    fn shl(self, other: u64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for GoStr {
    type Output = GoStr;
    fn shl(self, other: usize) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for GoStr {
    type Output = GoStr;
    fn shr(self, other: GoStr) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for GoStr {
    type Output = GoStr;
    fn shr(self, other: i32) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for GoStr {
    type Output = GoStr;
    fn shr(self, other: i8) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for GoStr {
    type Output = GoStr;
    fn shr(self, other: i16) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for GoStr {
    type Output = GoStr;
    fn shr(self, other: i64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for GoStr {
    type Output = GoStr;
    fn shr(self, other: u32) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for GoStr {
    type Output = GoStr;
    fn shr(self, other: u8) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for GoStr {
    type Output = GoStr;
    fn shr(self, other: u16) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for GoStr {
    type Output = GoStr;
    fn shr(self, other: u64) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for GoStr {
    type Output = GoStr;
    fn shr(self, other: usize) -> GoStr {
        GoStr(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for GoStr {}

impl Ord for GoStr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub type Alias = Arc<GoCell<Option<Int>>>;


#[derive(Debug)]
pub struct Panics(pub Arc<GoCell<Option<i64>>>);

impl Clone for Panics {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Panics(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Panics {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Panics {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Panics {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Panics {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Panics {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Panics {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Panics> for i64 {
    fn eq(&self, other: &Panics) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Panics> for i64 {
    fn partial_cmp(&self, other: &Panics) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Panics {
    type Output = Panics;
    fn add(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Panics {
    type Output = Panics;
    fn add(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Panics> for i64 {
    type Output = Panics;
    fn add(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Panics {
    type Output = Panics;
    fn sub(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Panics {
    type Output = Panics;
    fn sub(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Panics> for i64 {
    type Output = Panics;
    fn sub(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Panics {
    type Output = Panics;
    fn mul(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Panics {
    type Output = Panics;
    fn mul(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Panics> for i64 {
    type Output = Panics;
    fn mul(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Panics {
    type Output = Panics;
    fn div(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Panics {
    type Output = Panics;
    fn div(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Panics> for i64 {
    type Output = Panics;
    fn div(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Panics {
    type Output = Panics;
    fn neg(self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Panics {
    type Output = Panics;
    fn rem(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Panics {
    type Output = Panics;
    fn rem(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Panics> for i64 {
    type Output = Panics;
    fn rem(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Panics {
    type Output = Panics;
    fn bitand(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Panics {
    type Output = Panics;
    fn bitand(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Panics> for i64 {
    type Output = Panics;
    fn bitand(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Panics {
    type Output = Panics;
    fn bitor(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Panics {
    type Output = Panics;
    fn bitor(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Panics> for i64 {
    type Output = Panics;
    fn bitor(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Panics {
    type Output = Panics;
    fn bitxor(self, other: Self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Panics {
    type Output = Panics;
    fn bitxor(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Panics> for i64 {
    type Output = Panics;
    fn bitxor(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Panics {
    type Output = Panics;
    fn not(self) -> Panics {
        Panics(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Panics {
    type Output = Panics;
    fn shl(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Panics {
    type Output = Panics;
    fn shl(self, other: i32) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Panics {
    type Output = Panics;
    fn shl(self, other: i8) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Panics {
    type Output = Panics;
    fn shl(self, other: i16) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Panics {
    type Output = Panics;
    fn shl(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Panics {
    type Output = Panics;
    fn shl(self, other: u32) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Panics {
    type Output = Panics;
    fn shl(self, other: u8) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Panics {
    type Output = Panics;
    fn shl(self, other: u16) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Panics {
    type Output = Panics;
    fn shl(self, other: u64) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Panics {
    type Output = Panics;
    fn shl(self, other: usize) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Panics {
    type Output = Panics;
    fn shr(self, other: Panics) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Panics {
    type Output = Panics;
    fn shr(self, other: i32) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Panics {
    type Output = Panics;
    fn shr(self, other: i8) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Panics {
    type Output = Panics;
    fn shr(self, other: i16) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Panics {
    type Output = Panics;
    fn shr(self, other: i64) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Panics {
    type Output = Panics;
    fn shr(self, other: u32) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Panics {
    type Output = Panics;
    fn shr(self, other: u8) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Panics {
    type Output = Panics;
    fn shr(self, other: u16) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Panics {
    type Output = Panics;
    fn shr(self, other: u64) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Panics {
    type Output = Panics;
    fn shr(self, other: usize) -> Panics {
        Panics(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Panics {}

impl Ord for Panics {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct PanicsInt(pub Arc<GoCell<Option<i64>>>);

impl Clone for PanicsInt {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        PanicsInt(Arc::new(GoCell::new(__value)))
    }
}

impl Default for PanicsInt {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for PanicsInt {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for PanicsInt {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for PanicsInt {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for PanicsInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for PanicsInt {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<PanicsInt> for i64 {
    fn eq(&self, other: &PanicsInt) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<PanicsInt> for i64 {
    fn partial_cmp(&self, other: &PanicsInt) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for PanicsInt {
    type Output = PanicsInt;
    fn add(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for PanicsInt {
    type Output = PanicsInt;
    fn add(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn add(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for PanicsInt {
    type Output = PanicsInt;
    fn sub(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for PanicsInt {
    type Output = PanicsInt;
    fn sub(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn sub(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for PanicsInt {
    type Output = PanicsInt;
    fn mul(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for PanicsInt {
    type Output = PanicsInt;
    fn mul(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn mul(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for PanicsInt {
    type Output = PanicsInt;
    fn div(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for PanicsInt {
    type Output = PanicsInt;
    fn div(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn div(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for PanicsInt {
    type Output = PanicsInt;
    fn neg(self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for PanicsInt {
    type Output = PanicsInt;
    fn rem(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for PanicsInt {
    type Output = PanicsInt;
    fn rem(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn rem(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for PanicsInt {
    type Output = PanicsInt;
    fn bitand(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for PanicsInt {
    type Output = PanicsInt;
    fn bitand(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn bitand(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for PanicsInt {
    type Output = PanicsInt;
    fn bitor(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for PanicsInt {
    type Output = PanicsInt;
    fn bitor(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn bitor(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for PanicsInt {
    type Output = PanicsInt;
    fn bitxor(self, other: Self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for PanicsInt {
    type Output = PanicsInt;
    fn bitxor(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<PanicsInt> for i64 {
    type Output = PanicsInt;
    fn bitxor(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for PanicsInt {
    type Output = PanicsInt;
    fn not(self) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: i32) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: i8) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: i16) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: u32) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: u8) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: u16) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: u64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for PanicsInt {
    type Output = PanicsInt;
    fn shl(self, other: usize) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: PanicsInt) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: i32) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: i8) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: i16) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: i64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: u32) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: u8) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: u16) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: u64) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for PanicsInt {
    type Output = PanicsInt;
    fn shr(self, other: usize) -> PanicsInt {
        PanicsInt(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for PanicsInt {}

impl Ord for PanicsInt {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Celsius(pub Arc<GoCell<Option<f64>>>);

impl Clone for Celsius {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Celsius(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Celsius {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Celsius {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for Celsius {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for Celsius {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Celsius {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for Celsius {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Celsius> for f64 {
    fn eq(&self, other: &Celsius) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Celsius> for f64 {
    fn partial_cmp(&self, other: &Celsius) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Celsius {
    type Output = Celsius;
    fn add(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for Celsius {
    type Output = Celsius;
    fn add(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Celsius> for f64 {
    type Output = Celsius;
    fn add(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Celsius {
    type Output = Celsius;
    fn sub(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for Celsius {
    type Output = Celsius;
    fn sub(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Celsius> for f64 {
    type Output = Celsius;
    fn sub(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Celsius {
    type Output = Celsius;
    fn mul(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for Celsius {
    type Output = Celsius;
    fn mul(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Celsius> for f64 {
    type Output = Celsius;
    fn mul(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Celsius {
    type Output = Celsius;
    fn div(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for Celsius {
    type Output = Celsius;
    fn div(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Celsius> for f64 {
    type Output = Celsius;
    fn div(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for Celsius {
    type Output = Celsius;
    fn neg(self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct Name(pub Arc<GoCell<Option<String>>>);

impl Clone for Name {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Name(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Name {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Name {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Name {}

impl Ord for Name {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Name {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Name {
    type Output = Name;
    fn add(self, other: Self) -> Name {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Name(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Name {
    type Output = Name;
    fn add(self, other: String) -> Name {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Name(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Name {
    type Output = Name;
    fn add(self, other: &str) -> Name {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Name(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone, Default)]
pub struct Hold {
    pub p: Arc<GoCell<Option<i64>>>,
}

impl Hold {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.p.clone();
        Self {
            p: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Hold {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.p.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Hold {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.p.lock().unwrap().is_some(); let __right_some = other.p.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.p, &other.p)) }
        )
    }
}

impl Eq for Hold {}

impl PartialOrd for Hold {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Hold {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left_some = self.p.lock().unwrap().is_some();
            let __right_some = other.p.lock().unwrap().is_some();
            let __ord = match (__left_some, __right_some) {
                (false, false) => std::cmp::Ordering::Equal,
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => (Arc::as_ptr(&self.p) as usize).cmp(&(Arc::as_ptr(&other.p) as usize)),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone, Default)]
pub struct HoldMap {
    pub m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
}

impl HoldMap {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.m.clone();
        Self {
            m: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for HoldMap {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.m));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct Fail(pub Arc<GoCell<Option<i64>>>);

impl Clone for Fail {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Fail(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Fail {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Fail {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Fail {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Fail {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Fail {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Fail {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Fail> for i64 {
    fn eq(&self, other: &Fail) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Fail> for i64 {
    fn partial_cmp(&self, other: &Fail) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Fail {
    type Output = Fail;
    fn add(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Fail {
    type Output = Fail;
    fn add(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Fail> for i64 {
    type Output = Fail;
    fn add(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Fail {
    type Output = Fail;
    fn sub(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Fail {
    type Output = Fail;
    fn sub(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Fail> for i64 {
    type Output = Fail;
    fn sub(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Fail {
    type Output = Fail;
    fn mul(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Fail {
    type Output = Fail;
    fn mul(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Fail> for i64 {
    type Output = Fail;
    fn mul(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Fail {
    type Output = Fail;
    fn div(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Fail {
    type Output = Fail;
    fn div(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Fail> for i64 {
    type Output = Fail;
    fn div(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Fail {
    type Output = Fail;
    fn neg(self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Fail {
    type Output = Fail;
    fn rem(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Fail {
    type Output = Fail;
    fn rem(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Fail> for i64 {
    type Output = Fail;
    fn rem(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Fail {
    type Output = Fail;
    fn bitand(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Fail {
    type Output = Fail;
    fn bitand(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Fail> for i64 {
    type Output = Fail;
    fn bitand(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Fail {
    type Output = Fail;
    fn bitor(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Fail {
    type Output = Fail;
    fn bitor(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Fail> for i64 {
    type Output = Fail;
    fn bitor(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Fail {
    type Output = Fail;
    fn bitxor(self, other: Self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Fail {
    type Output = Fail;
    fn bitxor(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Fail> for i64 {
    type Output = Fail;
    fn bitxor(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Fail {
    type Output = Fail;
    fn not(self) -> Fail {
        Fail(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Fail {
    type Output = Fail;
    fn shl(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Fail {
    type Output = Fail;
    fn shl(self, other: i32) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Fail {
    type Output = Fail;
    fn shl(self, other: i8) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Fail {
    type Output = Fail;
    fn shl(self, other: i16) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Fail {
    type Output = Fail;
    fn shl(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Fail {
    type Output = Fail;
    fn shl(self, other: u32) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Fail {
    type Output = Fail;
    fn shl(self, other: u8) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Fail {
    type Output = Fail;
    fn shl(self, other: u16) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Fail {
    type Output = Fail;
    fn shl(self, other: u64) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Fail {
    type Output = Fail;
    fn shl(self, other: usize) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Fail {
    type Output = Fail;
    fn shr(self, other: Fail) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Fail {
    type Output = Fail;
    fn shr(self, other: i32) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Fail {
    type Output = Fail;
    fn shr(self, other: i8) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Fail {
    type Output = Fail;
    fn shr(self, other: i16) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Fail {
    type Output = Fail;
    fn shr(self, other: i64) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Fail {
    type Output = Fail;
    fn shr(self, other: u32) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Fail {
    type Output = Fail;
    fn shr(self, other: u8) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Fail {
    type Output = Fail;
    fn shr(self, other: u16) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Fail {
    type Output = Fail;
    fn shr(self, other: u64) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Fail {
    type Output = Fail;
    fn shr(self, other: usize) -> Fail {
        Fail(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Fail {}

impl Ord for Fail {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct Deep {
    pub r#in: Arc<GoCell<Option<Hold>>>,
}

impl Deep {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#in.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r#in: __go_clone_0_0,
        }
    }
}


impl Default for Deep {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Hold::default())));
        Self {
            r#in: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Deep {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#in.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Deep {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r#in.lock().unwrap().as_ref().cloned() }; let __right = { other.r#in.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Deep {}

impl PartialOrd for Deep {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Deep {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.r#in.lock().unwrap().as_ref().cloned() };
            let __right = { other.r#in.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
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
    fn area(&self) -> i64;
}

impl Clone for Box<dyn Shape + Send + Sync> {
    fn clone(&self) -> Self {
        Shape::__go_clone_box_shape(self.as_ref())
    }
}

#[derive(Debug)]
pub struct Sq(pub Arc<GoCell<Option<i64>>>);

impl Clone for Sq {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Sq(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Sq {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Sq {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Sq {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Sq {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Sq {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Sq {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Sq> for i64 {
    fn eq(&self, other: &Sq) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Sq> for i64 {
    fn partial_cmp(&self, other: &Sq) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Sq {
    type Output = Sq;
    fn add(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Sq {
    type Output = Sq;
    fn add(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Sq> for i64 {
    type Output = Sq;
    fn add(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Sq {
    type Output = Sq;
    fn sub(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Sq {
    type Output = Sq;
    fn sub(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Sq> for i64 {
    type Output = Sq;
    fn sub(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Sq {
    type Output = Sq;
    fn mul(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Sq {
    type Output = Sq;
    fn mul(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Sq> for i64 {
    type Output = Sq;
    fn mul(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Sq {
    type Output = Sq;
    fn div(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Sq {
    type Output = Sq;
    fn div(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Sq> for i64 {
    type Output = Sq;
    fn div(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Sq {
    type Output = Sq;
    fn neg(self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Sq {
    type Output = Sq;
    fn rem(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Sq {
    type Output = Sq;
    fn rem(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Sq> for i64 {
    type Output = Sq;
    fn rem(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Sq {
    type Output = Sq;
    fn bitand(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Sq {
    type Output = Sq;
    fn bitand(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Sq> for i64 {
    type Output = Sq;
    fn bitand(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Sq {
    type Output = Sq;
    fn bitor(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Sq {
    type Output = Sq;
    fn bitor(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Sq> for i64 {
    type Output = Sq;
    fn bitor(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Sq {
    type Output = Sq;
    fn bitxor(self, other: Self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Sq {
    type Output = Sq;
    fn bitxor(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Sq> for i64 {
    type Output = Sq;
    fn bitxor(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Sq {
    type Output = Sq;
    fn not(self) -> Sq {
        Sq(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Sq {
    type Output = Sq;
    fn shl(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Sq {
    type Output = Sq;
    fn shl(self, other: i32) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Sq {
    type Output = Sq;
    fn shl(self, other: i8) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Sq {
    type Output = Sq;
    fn shl(self, other: i16) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Sq {
    type Output = Sq;
    fn shl(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Sq {
    type Output = Sq;
    fn shl(self, other: u32) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Sq {
    type Output = Sq;
    fn shl(self, other: u8) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Sq {
    type Output = Sq;
    fn shl(self, other: u16) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Sq {
    type Output = Sq;
    fn shl(self, other: u64) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Sq {
    type Output = Sq;
    fn shl(self, other: usize) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Sq {
    type Output = Sq;
    fn shr(self, other: Sq) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Sq {
    type Output = Sq;
    fn shr(self, other: i32) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Sq {
    type Output = Sq;
    fn shr(self, other: i8) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Sq {
    type Output = Sq;
    fn shr(self, other: i16) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Sq {
    type Output = Sq;
    fn shr(self, other: i64) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Sq {
    type Output = Sq;
    fn shr(self, other: u32) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Sq {
    type Output = Sq;
    fn shr(self, other: u8) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Sq {
    type Output = Sq;
    fn shr(self, other: u16) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Sq {
    type Output = Sq;
    fn shr(self, other: u64) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Sq {
    type Output = Sq;
    fn shr(self, other: usize) -> Sq {
        Sq(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Sq {}

impl Ord for Sq {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub(crate) static one: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static cases: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static address_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *one.lock().unwrap() = Some(0);
    *cases.lock().unwrap() = Some(Vec::nil());
    *address_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *one.lock().unwrap() = Some(1);
    {
        let mut __go_slice = Vec::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>::with_capacity(35);
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Hold>("main.Hold", |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Hold>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Hold>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Hold { p: Default::default() }) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<HoldMap>("main.HoldMap", |__value| { let __typed = __value.downcast_ref::<HoldMap>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<HoldMap>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(HoldMap { m: Default::default() }) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new({ let __array: [Arc<GoCell<Option<i64>>>; 1] = [Arc::new(GoCell::new(None::<i64>))]; __array }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Deep>("main.Deep", |__value| { let __typed = __value.downcast_ref::<Deep>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Deep>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Deep>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Deep>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Deep { r#in: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new({ let __array: [i64; 0] = []; __array }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("second".to_string()))))) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Celsius>("main.Celsius", |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Celsius>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Celsius>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Celsius(Arc::new(GoCell::new(Some(1.5 as f64))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("a\nb".to_string()))))) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        go_recover();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Celsius>("main.Celsius", |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Celsius>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Celsius>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Celsius(Arc::new(GoCell::new(Some(1.5 as f64))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut r = go_recover();
        std::panic::panic_any({ let __any_holder = r.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Celsius>("main.Celsius", |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Celsius>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Celsius>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Celsius(Arc::new(GoCell::new(Some(2.0 as f64))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut r = go_recover();
        std::panic::panic_any(Box::new({ let __v = Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("x".to_string()))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        go_recover();
        std::panic::panic_any({ go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Fail(Arc::new(GoCell::new(Some(2 as i64))))) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Fail(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        raise___celsius(Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(3.0 as f64))))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        raise__string(Arc::new(GoCell::new(Some("text".to_string()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        raise__int8(Arc::new(GoCell::new(Some(3 as i8))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut s: Arc<GoCell<Option<Box<dyn Shape + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(Sq(Arc::new(GoCell::new(Some(4 as i64 as i64))))) as Box<dyn Shape + Send + Sync>)));
        std::panic::panic_any({ let __iface_holder = s.clone(); let __iface_guard = __iface_holder.lock().unwrap(); let __iface_opt = __iface_guard.as_ref(); match __iface_opt { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__iface) => { let __iface_any = (**__iface).__go_as_any(); if let Some(typed_val) = __iface_any.downcast_ref::<Sq>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<SqPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else { Box::new((*__iface).clone()) as Box<dyn Any + Send + Sync> } } } });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(Fail(Arc::new(GoCell::new(Some(4 as i64 as i64))))) as Arc<dyn StdError + Send + Sync>)));
        std::panic::panic_any({
            let __err_holder = e.clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
        std::panic::panic_any({
            let __err_holder = e.clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut done = GoChannel::<i64>::new();
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("in goroutine".to_string()))))) as Box<dyn Any + Send + Sync> });;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        done.recv().unwrap_or_default();
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut m: Arc<GoCell<Option<BTreeMap<Name, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        { let __map_key = Name(Arc::new(GoCell::new(Some("a".to_string())))); let __map_value = Arc::new(GoCell::new(Some(1))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Celsius>("main.Celsius", |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Celsius>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Celsius>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Celsius(Arc::new(GoCell::new(Some(1.0 as f64))))) as Box<dyn Any + Send + Sync> })));
        let _ = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Name>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "main.Name")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "main.Name")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));
        let mut i = Arc::new(GoCell::new(Some(5i64)));
        let _ = { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([]))));
        { let __map_key = { let _ = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(vec![1i64]))).clone()) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "[]int") }; let __map_value = Arc::new(GoCell::new(Some(1))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut z = Arc::new(GoCell::new(Some(0i64)));
        let _ = { let __tmp_x = 1; let __tmp_y = { let __v = (*z.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({
            let __err_holder = Arc::new(GoCell::new(go_errors_join(vec![{ let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("one".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("two".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }]))).clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("tab\tnul\u{0}bell\u{7}".to_string()))))) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new({ let __v = Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some(vec![0xff as u8, ('\n' as u8), 0xfe as u8]))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = Fail(Arc::new(GoCell::new(Some(-1 as i64)))); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.error() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({
            let __err_holder = os::ErrNotExist().clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({
            let __err_holder = Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)).clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        type T = AnonymousStruct1;
        std::panic::panic_any(Box::new(AnonymousStruct1 { ..Default::default() }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(((*None.lock().unwrap().as_ref().unwrap()).clone()).__go_into_any());
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("third".to_string()))))) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("second".to_string()))))) as Box<dyn Any + Send + Sync> });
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
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Name>("main.Name", |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Name>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Name>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Name>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Name(Arc::new(GoCell::new(Some("first".to_string()))))) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        go_recover();
        std::panic::panic_any({ go_register_any_runtime_type::<Hold>("main.Hold", |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Hold>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Hold>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Hold { p: one.clone().clone(), ..Default::default() }) as Box<dyn Any + Send + Sync> });
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        std::panic::panic_any({ go_register_any_runtime_type::<Hold>("main.Hold", |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Hold>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Hold>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Hold { p: one.clone().clone(), ..Default::default() }) as Box<dyn Any + Send + Sync> });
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
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        {
            let __go_print_arg_0 = (if { let __nil_result = (*Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Hold>("main.Hold", |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Hold>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Hold>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Hold>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Hold { p: Default::default() }) as Box<dyn Any + Send + Sync> }))).lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } { "(0x0,0x0)" } else { "(0xc000008000,0xc000010000)" });
            let __go_print_arg_1 = (if { let __nil_result = (*Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Deep>("main.Deep", |__value| { let __typed = __value.downcast_ref::<Deep>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Deep>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Deep>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Deep>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Deep { r#in: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync> }))).lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } { "(0x0,0x0)" } else { "(0xc000008000,0xc000010000)" });
            let __go_print_arg_2 = (if { let __nil_result = (*Arc::new(GoCell::new(Some(Box::new((*one.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } { "(0x0,0x0)" } else { "(0xc000008000,0xc000010000)" });
            let __go_print_arg_3 = (if { let __nil_result = (*Arc::new(GoCell::new(Some(Box::new(Sq(Arc::new(GoCell::new(Some(1 as i64 as i64))))) as Box<dyn Shape + Send + Sync>))).lock().unwrap()).is_none(); __nil_result } { "(0x0,0x0)" } else { "(0xc000008000,0xc000010000)" });
            eprintln!("{} {} {} {}", __go_print_arg_0, __go_print_arg_1, __go_print_arg_2, __go_print_arg_3)
        };
        os::exit(0);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(AnonymousStruct2 { ..AnonymousStruct2::default() }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        __go_slice.push(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(Box::new(AnonymousStruct4 { ..AnonymousStruct4::default() }) as Box<dyn Any + Send + Sync>);
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *cases.lock().unwrap() = Some(__go_slice);
    }
    *address_1.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("0x[0-9a-f]+".to_string())))));
}


impl ErrInt {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "errint ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64; __arg_value })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for ErrInt {}


impl StrInt {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "strint ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64; __arg_value })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl Both {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("from Error".to_string())))
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("from String".to_string())))
    }
}

impl StdError for Both {}


impl PtrErr {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "ptrerr ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __selector_holder = self.n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for PtrErr {}


impl PtrStr {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "ptrstr ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __selector_holder = self.n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl ValErr {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "valerr\nsecond ".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __selector_holder = self.n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for ValErr {}


impl ErrPtrInt {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("errptrint".to_string())))
    }
}

impl StdError for ErrPtrInt {}


impl WrongError {
    pub fn error(&self) -> i64 {
        1
    }
}

impl WrongString {
    pub fn string(&self, x: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("no".to_string())))
    }
}

impl GoStr {
    pub fn go_string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("gostring".to_string())))
    }
}

impl Panics {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        std::panic::panic_any(Box::new("inside".to_string()) as Box<dyn Any + Send + Sync>);
    }
}

impl StdError for Panics {}


impl PanicsInt {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        std::panic::panic_any({ go_register_any_runtime_type::<Int>("main.Int", |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int(Arc::new(GoCell::new(Some(4 as i64))))) as Box<dyn Any + Send + Sync> });
    }
}

impl Fail {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", "fail\n".to_string(), (*strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_value = { let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64; __arg_value })))).lock().unwrap().as_ref().unwrap())))));
    }
}

impl StdError for Fail {}


impl Sq {
    pub fn area(&self) -> i64 {
        (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())
    }
}

impl Shape for Sq {
    fn area(&self) -> i64 {
        Sq::area(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Sq>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct SqPtr(pub Arc<GoCell<Option<Sq>>>);

impl std::fmt::Display for SqPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Shape for SqPtr {
    fn area(&self) -> i64 {
        let __recv_ptr: *const Sq = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Sq };
        let __recv = unsafe { &*__recv_ptr };
        Sq::area(__recv)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn Shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn Shape + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<SqPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Embeds {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.err_int.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.error()
    }
}

impl EmbedsIface {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}", (*self.error.lock().unwrap().as_ref().unwrap())))))
    }
}

impl StdError for EmbedsIface {}


pub fn raise___celsius(v: Arc<GoCell<Option<Celsius>>>) {
    std::panic::panic_any({ go_register_any_runtime_type::<Celsius>("main.Celsius", |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Celsius>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Celsius>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Celsius>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync> });
}

pub fn raise__string(v: Arc<GoCell<Option<String>>>) {
    std::panic::panic_any(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>);
}

pub fn raise__int8(v: Arc<GoCell<Option<i8>>>) {
    std::panic::panic_any(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>);
}

pub fn values() -> Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>> {
    let mut n = Arc::new(GoCell::new(Some(7i64)));
    
    type LocalStruct = AnonymousStruct5;
    let mut ei = Arc::new(GoCell::new(Some(ErrPtrInt(Arc::new(GoCell::new(Some(3 as i64)))))));
    let mut i = Arc::new(GoCell::new(Some(Int(Arc::new(GoCell::new(Some(5 as i64)))))));
    return Arc::new(GoCell::new(Some(vec![
        { go_register_any_runtime_type::<Bool>("main.Bool", |__value| { let __typed = __value.downcast_ref::<Bool>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Bool>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Bool>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Bool>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Bool(Arc::new(GoCell::new(Some(true))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int>("main.Int", |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int(Arc::new(GoCell::new(Some(-3 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int8>("main.Int8", |__value| { let __typed = __value.downcast_ref::<Int8>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int8>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int8>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int8>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int8(Arc::new(GoCell::new(Some(-8 as i8))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int16>("main.Int16", |__value| { let __typed = __value.downcast_ref::<Int16>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int16>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int16>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int16>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int16(Arc::new(GoCell::new(Some(-16 as i16))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int32>("main.Int32", |__value| { let __typed = __value.downcast_ref::<Int32>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int32>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int32>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int32>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int32(Arc::new(GoCell::new(Some(-32 as i32))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int64>("main.Int64", |__value| { let __typed = __value.downcast_ref::<Int64>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int64>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int64>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int64>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int64(Arc::new(GoCell::new(Some(-64 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint>("main.Uint", |__value| { let __typed = __value.downcast_ref::<Uint>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint(Arc::new(GoCell::new(Some(3 as u64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint8>("main.Uint8", |__value| { let __typed = __value.downcast_ref::<Uint8>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint8>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint8>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint8>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint8(Arc::new(GoCell::new(Some(8 as u8))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint16>("main.Uint16", |__value| { let __typed = __value.downcast_ref::<Uint16>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint16>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint16>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint16>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint16(Arc::new(GoCell::new(Some(16 as u16))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint32>("main.Uint32", |__value| { let __typed = __value.downcast_ref::<Uint32>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint32>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint32>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint32>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint32(Arc::new(GoCell::new(Some(32 as u32))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint64>("main.Uint64", |__value| { let __typed = __value.downcast_ref::<Uint64>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint64>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint64>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint64>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint64(Arc::new(GoCell::new(Some(((1 as u64) << (63 as u64)) as u64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uptr>("main.Uptr", |__value| { let __typed = __value.downcast_ref::<Uptr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uptr>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uptr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uptr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uptr(Arc::new(GoCell::new(Some(99 as usize))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<F32>("main.F32", |__value| { let __typed = __value.downcast_ref::<F32>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<F32>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<F32>().expect("registered interface equality type mismatch"); __right.downcast_ref::<F32>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(F32(Arc::new(GoCell::new(Some(1.5 as f32))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<F64>("main.F64", |__value| { let __typed = __value.downcast_ref::<F64>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<F64>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<F64>().expect("registered interface equality type mismatch"); __right.downcast_ref::<F64>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(F64(Arc::new(GoCell::new(Some((-2.25e+100) as f64))))) as Box<dyn Any + Send + Sync> },
        Box::new(C64(Arc::new(GoCell::new(Some(num::Complex::<f32>::new(1.0 as f32, 2.0 as f32)))))) as Box<dyn Any + Send + Sync>,
        Box::new(C128(Arc::new(GoCell::new(Some(num::Complex::<f64>::new((-1.5) as f64, (-2.0) as f64)))))) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Str>("main.Str", |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Str>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Str>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Str(Arc::new(GoCell::new(Some("plain".to_string()))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Str>("main.Str", |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Str>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Str>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Str(Arc::new(GoCell::new(Some("two\nlines".to_string()))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Str>("main.Str", |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Str>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Str>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Str(Arc::new(GoCell::new(Some(String::from_utf8_lossy(&[0x71u8, 0x75u8, 0x6fu8, 0x74u8, 0x65u8, 0x22u8, 0x20u8, 0x61u8, 0x6eu8, 0x64u8, 0x20u8, 0xffu8, 0x20u8, 0x62u8, 0x79u8, 0x74u8, 0x65u8]).into_owned().to_string()))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Str>("main.Str", |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Str>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Str>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Str>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Str(Arc::new(GoCell::new(Some("".to_string()))))) as Box<dyn Any + Send + Sync> },
        Box::new(true) as Box<dyn Any + Send + Sync>,
        Box::new(-3i64) as Box<dyn Any + Send + Sync>,
        Box::new(-8i8) as Box<dyn Any + Send + Sync>,
        Box::new(-16i16) as Box<dyn Any + Send + Sync>,
        Box::new(120i32) as Box<dyn Any + Send + Sync>,
        Box::new(-64i64) as Box<dyn Any + Send + Sync>,
        Box::new(3u64) as Box<dyn Any + Send + Sync>,
        Box::new(8u8) as Box<dyn Any + Send + Sync>,
        Box::new(16u16) as Box<dyn Any + Send + Sync>,
        Box::new(32u32) as Box<dyn Any + Send + Sync>,
        Box::new(64u64) as Box<dyn Any + Send + Sync>,
        Box::new(99usize) as Box<dyn Any + Send + Sync>,
        Box::new((*Arc::new(GoCell::new(Some(0.1 as f32))).lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(1e21) as Box<dyn Any + Send + Sync>,
        Box::new((*Arc::new(GoCell::new(Some({ let __z = num::Complex::<f32>::new(1.0 as f32, 2.0 as f32); num::Complex::<f32>::new(__z.re as f32, __z.im as f32) }))).lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(num::Complex::<f64>::new(1.0 as f64, 2.0 as f64)) as Box<dyn Any + Send + Sync>,
        Box::new("plain".to_string()) as Box<dyn Any + Send + Sync>,
        Box::new("two\nlines".to_string()) as Box<dyn Any + Send + Sync>,
        Box::new(String::from_utf8_lossy(&[0x72u8, 0x61u8, 0x77u8, 0x20u8, 0xffu8, 0x20u8, 0x62u8, 0x79u8, 0x74u8, 0x65u8]).into_owned().to_string()) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Slice>("main.Slice", |__value| { let __typed = __value.downcast_ref::<Slice>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Slice>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(Slice(Arc::new(GoCell::new(Some(vec![1i64]))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Array>("main.Array", |__value| { let __typed = __value.downcast_ref::<Array>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Array>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Array>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Array>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Array(Arc::new(GoCell::new(Some([1i64, 2i64]))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<One>("main.One", |__value| { let __typed = __value.downcast_ref::<One>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<One>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<One>().expect("registered interface equality type mismatch"); __right.downcast_ref::<One>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(One(Arc::new(GoCell::new(Some([1i64]))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Map>("main.Map", |__value| { let __typed = __value.downcast_ref::<Map>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Map>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(Map(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))])))))) as Box<dyn Any + Send + Sync> },
        Box::new(GoChannel::<i64>::new().clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Ptr(Arc::new(GoCell::new(Some(n.clone())))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(UPtr(Arc::new(GoCell::new(Some((*n.clone().lock().unwrap().as_ref().unwrap())))))) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Point>("main.Point", |__value| { let __typed = __value.downcast_ref::<Point>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Point>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Point>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Point>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<Point>>>>("*main.Point", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Point>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(Point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Empty>("main.Empty", |__value| { let __typed = __value.downcast_ref::<Empty>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Empty>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Empty>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Empty>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Empty {  }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<Empty>>>>("*main.Empty", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Empty>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Empty>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Empty>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Empty>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(Empty {  }))).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Wrap>("main.Wrap", |__value| { let __typed = __value.downcast_ref::<Wrap>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Wrap>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Wrap>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Wrap>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Wrap { p: n.clone().clone(), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Gen__int>("main.Gen[int]", |__value| { let __typed = __value.downcast_ref::<Gen__int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Gen__int>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Gen__int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Gen__int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Gen__int { v: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Gen__Point>("main.Gen[main.Point]", |__value| { let __typed = __value.downcast_ref::<Gen__Point>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Gen__Point>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Gen__Point>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Gen__Point>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Gen__Point { v: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<GInt__string>("main.GInt[string]", |__value| { let __typed = __value.downcast_ref::<GInt__string>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<GInt__string>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<GInt__string>().expect("registered interface equality type mismatch"); __right.downcast_ref::<GInt__string>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(GInt__string(Arc::new(GoCell::new(Some(4 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Nested>("main.Nested", |__value| { let __typed = __value.downcast_ref::<Nested>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Nested>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Nested>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Nested>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Nested(Arc::new(GoCell::new(Some(6 as i64))))) as Box<dyn Any + Send + Sync> },
        Box::new(Arc::new(GoCell::new(Some(vec![1i64]))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new({ let __array: [i64; 2] = [1i64, 2i64]; __array }) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(GoChannel::<i64>::new().clone()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>,
        Box::new((*Arc::new(GoCell::new(Some(Arc::as_ptr(&n.clone()) as usize))).lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(AnonymousStruct6 { a: Arc::new(GoCell::new(Some(1))) }) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Slice>("main.Slice", |__value| { let __typed = __value.downcast_ref::<Slice>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Slice>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(Slice(Arc::new(GoCell::new(None::<Vec<i64>>)))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Map>("main.Map", |__value| { let __typed = __value.downcast_ref::<Map>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Map>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(Map(Arc::new(GoCell::new(None::<BTreeMap<String, Arc<GoCell<Option<i64>>>>>)))) as Box<dyn Any + Send + Sync> },
        Box::new(GoChannel::<i64>::default()) as Box<dyn Any + Send + Sync>,
        Box::new(Arc::new(GoCell::new(None::<Arc<dyn Fn() -> () + Send + Sync>>))) as Box<dyn Any + Send + Sync>,
        Box::new(Ptr(Arc::new(GoCell::new(None::<i64>))).clone()) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Arc<GoCell<Option<Point>>>>("*main.Point", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Point>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Point>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(None::<Point>)).clone()) as Box<dyn Any + Send + Sync> },
        Box::new(Arc::new(GoCell::new(None::<i64>)).clone()) as Box<dyn Any + Send + Sync>,
        Box::new(UPtr(Arc::new(GoCell::new(Some(None))))) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(ErrInt(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<StrInt>("main.StrInt", |__value| { let __typed = __value.downcast_ref::<StrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<StrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<StrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<StrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(StrInt(Arc::new(GoCell::new(Some(2 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Both(Arc::new(GoCell::new(Some("b".to_string()))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(PtrErr { n: Arc::new(GoCell::new(Some(3))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<PtrErr>("main.PtrErr", |__value| { let __typed = __value.downcast_ref::<PtrErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<PtrErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<PtrErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<PtrErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(PtrErr { n: Arc::new(GoCell::new(Some(3))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrStr>>>>("*main.PtrStr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrStr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(PtrStr { n: Arc::new(GoCell::new(Some(4))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<PtrStr>("main.PtrStr", |__value| { let __typed = __value.downcast_ref::<PtrStr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<PtrStr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<PtrStr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<PtrStr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(PtrStr { n: Arc::new(GoCell::new(Some(4))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(ValErr { n: Arc::new(GoCell::new(Some(5))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<ValErr>>>>("*main.ValErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(ValErr { n: Arc::new(GoCell::new(Some(6))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<ErrPtrInt>("main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<ErrPtrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrPtrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<ErrPtrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrPtrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __element = (*ei.lock().unwrap().as_ref().unwrap()).clone(); __element }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(ei.clone().clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Embeds { err_int: Arc::new(GoCell::new(Some(ErrInt(Arc::new(GoCell::new(Some(9 as i64))))))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Arc<GoCell<Option<Embeds>>>>("*main.Embeds", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Embeds>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new({
            let __owner = Arc::new(GoCell::new(Some(Embeds { err_int: Arc::new(GoCell::new(Some(ErrInt(Arc::new(GoCell::new(Some(9 as i64))))))), ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().err_int.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }.clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(EmbedsIface { error: Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("inner".to_string()))))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<WrongError>("main.WrongError", |__value| { let __typed = __value.downcast_ref::<WrongError>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<WrongError>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<WrongError>().expect("registered interface equality type mismatch"); __right.downcast_ref::<WrongError>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(WrongError(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<WrongString>("main.WrongString", |__value| { let __typed = __value.downcast_ref::<WrongString>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<WrongString>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<WrongString>().expect("registered interface equality type mismatch"); __right.downcast_ref::<WrongString>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(WrongString(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<GoStr>("main.GoStr", |__value| { let __typed = __value.downcast_ref::<GoStr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<GoStr>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<GoStr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<GoStr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(GoStr(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int>("main.Int", |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int(Arc::new(GoCell::new(Some(8 as i64))))) as Box<dyn Any + Send + Sync> },
        {
            let __err_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("plain error".to_string()))))).clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        },
        {
            let __err_holder = Arc::new(GoCell::new(Some(go_error_wrap(format!("wrapped: {}", match { let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("x".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() }), vec![{ let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("x".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }])))).clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        },
        { go_register_any_runtime_type::<Local>("main.Local", |__value| { let __typed = __value.downcast_ref::<Local>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Local>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Local>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Local>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Local(Arc::new(GoCell::new(Some(2 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<AnonymousStruct5>("main.LocalStruct", |__value| { let __typed = __value.downcast_ref::<AnonymousStruct5>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<AnonymousStruct5>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<AnonymousStruct5>().expect("registered interface equality type mismatch"); __right.downcast_ref::<AnonymousStruct5>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(LocalStruct { a: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn Any + Send + Sync> },
        Box::new(Arc::new(GoCell::new(Some(LocalStruct { a: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Arc<GoCell<Option<Int>>>>("*main.Int", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Int>>>>().expect("registered interface formatter type mismatch"); if __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(__typed)) } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<Int>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<Int>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<Int>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(i.clone().clone()) as Box<dyn Any + Send + Sync> },
        Box::new(Arc::new(GoCell::new(Some(Box::<dyn Any + Send + Sync>::default()))).clone()) as Box<dyn Any + Send + Sync>,
        Box::new({ let __slice_holder = Arc::new(GoCell::new(Some(vec![{ go_register_any_runtime_type::<Int>("main.Int", |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> }]))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().cloned().unwrap_or_else(Vec::nil) }) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Panics(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<PanicsInt>("main.PanicsInt", |__value| { let __typed = __value.downcast_ref::<PanicsInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<PanicsInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<PanicsInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<PanicsInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(PanicsInt(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync> },
        Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
        { go_register_any_runtime_type::<Arc<GoCell<Option<ValErr>>>>("*main.ValErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ValErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(None::<ValErr>)).clone()) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<F64>("main.F64", |__value| { let __typed = __value.downcast_ref::<F64>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<F64>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<F64>().expect("registered interface equality type mismatch"); __right.downcast_ref::<F64>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(F64(Arc::new(GoCell::new(Some(0.0 as f64))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<F32>("main.F32", |__value| { let __typed = __value.downcast_ref::<F32>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<F32>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<F32>().expect("registered interface equality type mismatch"); __right.downcast_ref::<F32>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(F32(Arc::new(GoCell::new(Some(3.4e+38 as f32))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Uint8>("main.Uint8", |__value| { let __typed = __value.downcast_ref::<Uint8>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Uint8>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Uint8>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Uint8>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Uint8(Arc::new(GoCell::new(Some(0 as u8))))) as Box<dyn Any + Send + Sync> },
        { go_register_any_runtime_type::<Int32>("main.Int32", |__value| { let __typed = __value.downcast_ref::<Int32>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Int32>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Int32>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Int32>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Int32(Arc::new(GoCell::new(Some(('a' as i32) as i32))))) as Box<dyn Any + Send + Sync> },
    ])));
}

pub fn ending(self_: Arc<GoCell<Option<String>>>, kind: Arc<GoCell<Option<String>>>, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    let (mut out, mut err) = {
        let __recv = exec::command({ let __arg_holder = self_.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, (kind.clone(), strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).combined_output();
        __result
    };
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    let (mut text, _, _) = strings::cut(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value }))), Arc::new(GoCell::new(Some("\ngoroutine ".to_string()))));
    { let new_val = { let __recv = { let __global_ptr = (*address_1.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string_func(
        Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> {
        if { let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "0x0".to_string(); __tmp_x == __tmp_y } {
        return { let __owned = s.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
        Arc::new(GoCell::new(Some("ADDRESS".to_string())))
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))),
    ); __result }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *text.lock().unwrap() = __moved_val; };
    return Arc::new(GoCell::new(Some(format!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new({ let __arg_holder = kind.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg: Box<dyn Any + Send + Sync> = if { let __nil_result = (*err.lock().unwrap()).is_none(); __nil_result } { Box::new(GoFormatNil) } else { {
        let __err_holder = err.clone();
        let __err_guard = __err_holder.lock().unwrap();
        match __err_guard.as_ref() {
            None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
            Some(__err) => {
                if let Some(typed_val) = __err.downcast_ref::<Both>() {
                    { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                    { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                    { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                    { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                    { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                    { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                    { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                    { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                    { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                } else {
                    Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                }
            }
        }
    } }; __go_format_arg }]; let __go_format = "%s %d: %q %v".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))));
}

pub fn print_endings(self_: Arc<GoCell<Option<String>>>, kind: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) {
    let mut endings = Arc::new(GoCell::new(Some(vec!["".to_string(); ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize])));
    let mut next = GoChannel::<i64>::new();
    let mut workers = WaitGroup::new();
    for _ in 0..((4) as i64) {
        let endings_closure_clone = endings.clone(); let kind_closure_clone = kind.clone(); let next_closure_clone = next.clone(); let self_closure_clone = self_.clone(); workers.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for i in next_closure_clone.clone() {
        { let __idx = (i) as usize; let __rhs = (*ending(Arc::new(GoCell::new(Some({ let __arg_holder = self_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = kind_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(i)))).lock().unwrap().as_ref().unwrap()).clone(); (*endings_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
    for i in 0..(({ let __range_len = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __send_chan = &next; let __send_value = i; __send_chan.send(__send_value); }
    }
    next.close();
    workers.wait();
    println!("{}", format!("{}", (*strings::join(endings.clone(), Arc::new(GoCell::new(Some("\n".to_string())))).lock().unwrap().as_ref().unwrap())));
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 3; __tmp_x == __tmp_y } {
        let (mut i, _) = strconv::atoi(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }))));
        if {
            let __tmp_x = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            let __tmp_y = "value".to_string();
            __tmp_x == __tmp_y
        } {
        std::panic::panic_any({ let __seq_operand_0 = values(); let __idx = (i) as usize; let __seq_holder = __seq_operand_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) });
    }
        { let __f_holder = { let __seq = { let __seq_holder = cases.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }; let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        return;
    }
    let (mut self_, mut err) = os::executable();
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({
            let __err_holder = err.clone();
            let __err_guard = __err_holder.lock().unwrap();
            match __err_guard.as_ref() {
                None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>,
                Some(__err) => {
                    if let Some(typed_val) = __err.downcast_ref::<Both>() {
                        { go_register_any_runtime_type::<Both>("main.Both", |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Both>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Embeds>() {
                        { go_register_any_runtime_type::<Embeds>("main.Embeds", |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Embeds>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Embeds>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Embeds>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<EmbedsIface>() {
                        { go_register_any_runtime_type::<EmbedsIface>("main.EmbedsIface", |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<EmbedsIface>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<EmbedsIface>().expect("registered interface equality type mismatch"); __right.downcast_ref::<EmbedsIface>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrInt>() {
                        { go_register_any_runtime_type::<ErrInt>("main.ErrInt", |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ErrInt>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ErrInt>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ErrInt>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ErrPtrInt>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<ErrPtrInt>>>>("*main.ErrPtrInt", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface formatter type mismatch"); (*__go_nil_recv_err_ptr_int_error(__typed.clone()).lock().unwrap().as_ref().unwrap()).clone() }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<ErrPtrInt>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Fail>() {
                        { go_register_any_runtime_type::<Fail>("main.Fail", |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Fail>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Fail>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Fail>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<Panics>() {
                        { go_register_any_runtime_type::<Panics>("main.Panics", |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Panics>().expect("registered interface error type mismatch"); Arc::new(__typed.clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Panics>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Panics>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "basic", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<PtrErr>() {
                        { go_register_any_runtime_type::<Arc<GoCell<Option<PtrErr>>>>("*main.PtrErr", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface formatter type mismatch"); match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() } }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface error type mismatch"); Arc::new(GoPointerError::new(__typed.clone())) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<PtrErr>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); go_box_any_with_metadata(Arc::new(GoCell::new(Some(typed_val.clone()))), "pointer", true) }
                    } else if let Some(typed_val) = __err.downcast_ref::<ValErr>() {
                        { go_register_any_runtime_type::<ValErr>("main.ValErr", |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, Some(|__value| { let __typed = __value.downcast_ref::<ValErr>().expect("registered interface error type mismatch"); Arc::new(__typed.__go_value_clone()) as Arc<dyn StdError + Send + Sync> }), Some(|__left, __right| { let __l = __left.downcast_ref::<ValErr>().expect("registered interface equality type mismatch"); __right.downcast_ref::<ValErr>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); go_box_any_with_metadata(typed_val.clone(), "struct", true) }
                    } else {
                        Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync>
                    }
                }
            }
        });
    }
    { let __call_arg2 = Arc::new(GoCell::new(Some({ let __arg_value = ({ let __len = (*values().lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value }))); print_endings(
    Arc::new(GoCell::new(Some({ let __arg_holder = self_.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    Arc::new(GoCell::new(Some("value".to_string()))),
    __call_arg2
) };
    print_endings(
        Arc::new(GoCell::new(Some({ let __arg_holder = self_.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
        Arc::new(GoCell::new(Some("case".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = ({ let __len = (*cases.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value })))
    );
}

pub fn __go_nil_recv_err_ptr_int_error(e: Arc<GoCell<Option<ErrPtrInt>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("errptrint".to_string())))
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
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
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub a: Arc<GoCell<Option<AnonymousStruct3>>>,
    pub b: Arc<GoCell<Option<AnonymousStruct3>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct2 {}

impl PartialOrd for AnonymousStruct2 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct2 {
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
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(AnonymousStruct3::default())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(AnonymousStruct3::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct3 {
}
impl PartialEq for AnonymousStruct3 {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl Eq for AnonymousStruct3 {}

impl PartialOrd for AnonymousStruct3 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct3 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct4 {
    pub e: Arc<GoCell<Option<AnonymousStruct3>>>,
    pub p: Arc<GoCell<Option<i64>>>,
}
impl PartialEq for AnonymousStruct4 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.e.lock().unwrap().as_ref().cloned() }; let __right = { other.e.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.p.lock().unwrap().is_some(); let __right_some = other.p.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.p, &other.p)) }
        )
    }
}

impl Eq for AnonymousStruct4 {}

impl PartialOrd for AnonymousStruct4 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct4 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.e.lock().unwrap().as_ref().cloned() };
            let __right = { other.e.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left_some = self.p.lock().unwrap().is_some();
            let __right_some = other.p.lock().unwrap().is_some();
            let __ord = match (__left_some, __right_some) {
                (false, false) => std::cmp::Ordering::Equal,
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => (Arc::as_ptr(&self.p) as usize).cmp(&(Arc::as_ptr(&other.p) as usize)),
            };
            match __ord {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.e.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.p.clone();
        Self {
            e: __go_clone_0_0,
            p: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct4 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(AnonymousStruct3::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            e: __go_default_0_0,
            p: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.e.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.p.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct5 {
    pub a: Arc<GoCell<Option<String>>>,
}
impl PartialEq for AnonymousStruct5 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct5 {}

impl PartialOrd for AnonymousStruct5 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct5 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct5 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct5 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct6 {
    pub a: Arc<GoCell<Option<i64>>>,
}
impl PartialEq for AnonymousStruct6 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct6 {}

impl PartialOrd for AnonymousStruct6 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct6 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct6 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct6 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct6 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct Local(pub Arc<GoCell<Option<i64>>>);

impl Clone for Local {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Local(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Local {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Local {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Local {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Local {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Local {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Local {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Local> for i64 {
    fn eq(&self, other: &Local) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Local> for i64 {
    fn partial_cmp(&self, other: &Local) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Local {
    type Output = Local;
    fn add(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Local {
    type Output = Local;
    fn add(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Local> for i64 {
    type Output = Local;
    fn add(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Local {
    type Output = Local;
    fn sub(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Local {
    type Output = Local;
    fn sub(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Local> for i64 {
    type Output = Local;
    fn sub(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Local {
    type Output = Local;
    fn mul(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Local {
    type Output = Local;
    fn mul(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Local> for i64 {
    type Output = Local;
    fn mul(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Local {
    type Output = Local;
    fn div(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Local {
    type Output = Local;
    fn div(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Local> for i64 {
    type Output = Local;
    fn div(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Local {
    type Output = Local;
    fn neg(self) -> Local {
        Local(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Local {
    type Output = Local;
    fn rem(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Local {
    type Output = Local;
    fn rem(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Local> for i64 {
    type Output = Local;
    fn rem(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Local {
    type Output = Local;
    fn bitand(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Local {
    type Output = Local;
    fn bitand(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Local> for i64 {
    type Output = Local;
    fn bitand(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Local {
    type Output = Local;
    fn bitor(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Local {
    type Output = Local;
    fn bitor(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Local> for i64 {
    type Output = Local;
    fn bitor(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Local {
    type Output = Local;
    fn bitxor(self, other: Self) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Local {
    type Output = Local;
    fn bitxor(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Local> for i64 {
    type Output = Local;
    fn bitxor(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Local {
    type Output = Local;
    fn not(self) -> Local {
        Local(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Local {
    type Output = Local;
    fn shl(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Local {
    type Output = Local;
    fn shl(self, other: i32) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Local {
    type Output = Local;
    fn shl(self, other: i8) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Local {
    type Output = Local;
    fn shl(self, other: i16) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Local {
    type Output = Local;
    fn shl(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Local {
    type Output = Local;
    fn shl(self, other: u32) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Local {
    type Output = Local;
    fn shl(self, other: u8) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Local {
    type Output = Local;
    fn shl(self, other: u16) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Local {
    type Output = Local;
    fn shl(self, other: u64) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Local {
    type Output = Local;
    fn shl(self, other: usize) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Local {
    type Output = Local;
    fn shr(self, other: Local) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Local {
    type Output = Local;
    fn shr(self, other: i32) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Local {
    type Output = Local;
    fn shr(self, other: i8) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Local {
    type Output = Local;
    fn shr(self, other: i16) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Local {
    type Output = Local;
    fn shr(self, other: i64) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Local {
    type Output = Local;
    fn shr(self, other: u32) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Local {
    type Output = Local;
    fn shr(self, other: u8) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Local {
    type Output = Local;
    fn shr(self, other: u16) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Local {
    type Output = Local;
    fn shr(self, other: u64) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Local {
    type Output = Local;
    fn shr(self, other: usize) -> Local {
        Local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Local {}

impl Ord for Local {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Gen__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Gen__Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Point {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Empty {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Wrap {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for PtrErr {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for PtrStr {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for ValErr {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Embeds {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for EmbedsIface {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Hold {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for HoldMap {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Deep {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
