#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;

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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<String>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<bool>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<both>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.error().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<celsius>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<code_>>>>() {
        { let __pointee = (*v.lock().unwrap()).as_ref().map(|__n| { let mut __shared = __n.clone(); __shared.0 = __n.0.clone(); __shared }); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<counter>>>>() {
        { let __pointee = (*v.lock().unwrap()).as_ref().map(|__n| { let mut __shared = __n.clone(); __shared.0 = __n.0.clone(); __shared }); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<gauge>>>>() {
        { let __pointee = (*v.lock().unwrap()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().lock().unwrap().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<items_>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<label_>>>>() {
        (*__go_nil_recv_label___lower_string(v.clone()).lock().unwrap().as_ref().unwrap()).clone()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<level>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<mark>>>>() {
        (*__go_nil_recv_mark_string(v.clone()).lock().unwrap().as_ref().unwrap()).clone()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<names>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<rank>>>>() {
        (*__go_nil_recv_rank_string(v.clone()).lock().unwrap().as_ref().unwrap()).clone()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ratio>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<tagged>>>>() {
        if v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false) { "<nil>".to_string() } else { format!("{:p}", Arc::as_ptr(v)) }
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
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<String>>>>() { return right.downcast_ref::<Arc<GoCell<Option<String>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<bool>>>>() { return right.downcast_ref::<Arc<GoCell<Option<bool>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<both>>>>() { return right.downcast_ref::<Arc<GoCell<Option<both>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<celsius>>>>() { return right.downcast_ref::<Arc<GoCell<Option<celsius>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<code_>>>>() { return right.downcast_ref::<Arc<GoCell<Option<code_>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<counter>>>>() { return right.downcast_ref::<Arc<GoCell<Option<counter>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<f64>>>>() { return right.downcast_ref::<Arc<GoCell<Option<f64>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<gauge>>>>() { return right.downcast_ref::<Arc<GoCell<Option<gauge>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<i64>>>>() { return right.downcast_ref::<Arc<GoCell<Option<i64>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<items_>>>>() { return right.downcast_ref::<Arc<GoCell<Option<items_>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<label_>>>>() { return right.downcast_ref::<Arc<GoCell<Option<label_>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<level>>>>() { return right.downcast_ref::<Arc<GoCell<Option<level>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<mark>>>>() { return right.downcast_ref::<Arc<GoCell<Option<mark>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<names>>>>() { return right.downcast_ref::<Arc<GoCell<Option<names>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<rank>>>>() { return right.downcast_ref::<Arc<GoCell<Option<rank>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<ratio>>>>() { return right.downcast_ref::<Arc<GoCell<Option<ratio>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<tagged>>>>() { return right.downcast_ref::<Arc<GoCell<Option<tagged>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    panic!("interface comparison with uncomparable dynamic type")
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<String>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<bool>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<both>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<celsius>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<code_>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<counter>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<f64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<gauge>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<i64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<items_>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<label_>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<level>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<mark>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<names>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<rank>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ratio>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<tagged>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<Arc<GoCell<Option<String>>>>() { return "*string" }
    if val.is::<Arc<GoCell<Option<bool>>>>() { return "*bool" }
    if val.is::<Arc<GoCell<Option<both>>>>() { return "*main.both" }
    if val.is::<Arc<GoCell<Option<celsius>>>>() { return "*main.celsius" }
    if val.is::<Arc<GoCell<Option<code_>>>>() { return "*main.code" }
    if val.is::<Arc<GoCell<Option<counter>>>>() { return "*main.counter" }
    if val.is::<Arc<GoCell<Option<f64>>>>() { return "*float64" }
    if val.is::<Arc<GoCell<Option<gauge>>>>() { return "*main.gauge" }
    if val.is::<Arc<GoCell<Option<i64>>>>() { return "*int" }
    if val.is::<Arc<GoCell<Option<items_>>>>() { return "*main.items" }
    if val.is::<Arc<GoCell<Option<label_>>>>() { return "*main.label" }
    if val.is::<Arc<GoCell<Option<level>>>>() { return "*main.level" }
    if val.is::<Arc<GoCell<Option<mark>>>>() { return "*main.mark" }
    if val.is::<Arc<GoCell<Option<names>>>>() { return "*main.names" }
    if val.is::<Arc<GoCell<Option<rank>>>>() { return "*main.rank" }
    if val.is::<Arc<GoCell<Option<ratio>>>>() { return "*main.ratio" }
    if val.is::<Arc<GoCell<Option<tagged>>>>() { return "*main.tagged" }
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
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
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


#[derive(Debug, Clone, Default)]
pub struct names(pub Arc<GoCell<Option<Vec<String>>>>);

impl Display for names {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug)]
pub struct ratio(pub Arc<GoCell<Option<f64>>>);

impl Clone for ratio {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        ratio(Arc::new(GoCell::new(__value)))
    }
}

impl Default for ratio {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for ratio {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", go_float_string(*self.0.lock().unwrap().as_ref().unwrap() as f64, false))
    }
}

impl PartialEq for ratio {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for ratio {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for ratio {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for ratio {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<ratio> for f64 {
    fn eq(&self, other: &ratio) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<ratio> for f64 {
    fn partial_cmp(&self, other: &ratio) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for ratio {
    type Output = ratio;
    fn add(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for ratio {
    type Output = ratio;
    fn add(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<ratio> for f64 {
    type Output = ratio;
    fn add(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for ratio {
    type Output = ratio;
    fn sub(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for ratio {
    type Output = ratio;
    fn sub(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<ratio> for f64 {
    type Output = ratio;
    fn sub(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for ratio {
    type Output = ratio;
    fn mul(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for ratio {
    type Output = ratio;
    fn mul(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<ratio> for f64 {
    type Output = ratio;
    fn mul(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for ratio {
    type Output = ratio;
    fn div(self, other: Self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for ratio {
    type Output = ratio;
    fn div(self, other: f64) -> ratio {
        ratio(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<ratio> for f64 {
    type Output = ratio;
    fn div(self, other: ratio) -> ratio {
        ratio(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for ratio {
    type Output = ratio;
    fn neg(self) -> ratio {
        ratio(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct celsius(pub Arc<GoCell<Option<f64>>>);

impl Clone for celsius {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        celsius(Arc::new(GoCell::new(__value)))
    }
}

impl Default for celsius {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for celsius {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for celsius {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for celsius {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for celsius {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for celsius {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<celsius> for f64 {
    fn eq(&self, other: &celsius) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<celsius> for f64 {
    fn partial_cmp(&self, other: &celsius) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for celsius {
    type Output = celsius;
    fn add(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for celsius {
    type Output = celsius;
    fn add(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<celsius> for f64 {
    type Output = celsius;
    fn add(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for celsius {
    type Output = celsius;
    fn sub(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for celsius {
    type Output = celsius;
    fn sub(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<celsius> for f64 {
    type Output = celsius;
    fn sub(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for celsius {
    type Output = celsius;
    fn mul(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for celsius {
    type Output = celsius;
    fn mul(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<celsius> for f64 {
    type Output = celsius;
    fn mul(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for celsius {
    type Output = celsius;
    fn div(self, other: Self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for celsius {
    type Output = celsius;
    fn div(self, other: f64) -> celsius {
        celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<celsius> for f64 {
    type Output = celsius;
    fn div(self, other: celsius) -> celsius {
        celsius(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for celsius {
    type Output = celsius;
    fn neg(self) -> celsius {
        celsius(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug)]
pub struct code_(pub Arc<GoCell<Option<i64>>>);

impl Clone for code_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        code_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for code_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl code_ {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}


impl Display for code_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for code_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for code_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for code_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for code_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<code_> for i64 {
    fn eq(&self, other: &code_) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<code_> for i64 {
    fn partial_cmp(&self, other: &code_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for code_ {
    type Output = code_;
    fn add(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for code_ {
    type Output = code_;
    fn add(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<code_> for i64 {
    type Output = code_;
    fn add(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for code_ {
    type Output = code_;
    fn sub(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for code_ {
    type Output = code_;
    fn sub(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<code_> for i64 {
    type Output = code_;
    fn sub(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for code_ {
    type Output = code_;
    fn mul(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for code_ {
    type Output = code_;
    fn mul(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<code_> for i64 {
    type Output = code_;
    fn mul(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for code_ {
    type Output = code_;
    fn div(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for code_ {
    type Output = code_;
    fn div(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<code_> for i64 {
    type Output = code_;
    fn div(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for code_ {
    type Output = code_;
    fn neg(self) -> code_ {
        code_(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for code_ {
    type Output = code_;
    fn rem(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for code_ {
    type Output = code_;
    fn rem(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<code_> for i64 {
    type Output = code_;
    fn rem(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for code_ {
    type Output = code_;
    fn bitand(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for code_ {
    type Output = code_;
    fn bitand(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<code_> for i64 {
    type Output = code_;
    fn bitand(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for code_ {
    type Output = code_;
    fn bitor(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for code_ {
    type Output = code_;
    fn bitor(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<code_> for i64 {
    type Output = code_;
    fn bitor(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for code_ {
    type Output = code_;
    fn bitxor(self, other: Self) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for code_ {
    type Output = code_;
    fn bitxor(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<code_> for i64 {
    type Output = code_;
    fn bitxor(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for code_ {
    type Output = code_;
    fn not(self) -> code_ {
        code_(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for code_ {
    type Output = code_;
    fn shl(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for code_ {
    type Output = code_;
    fn shl(self, other: i32) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for code_ {
    type Output = code_;
    fn shl(self, other: i8) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for code_ {
    type Output = code_;
    fn shl(self, other: i16) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for code_ {
    type Output = code_;
    fn shl(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for code_ {
    type Output = code_;
    fn shl(self, other: u32) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for code_ {
    type Output = code_;
    fn shl(self, other: u8) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for code_ {
    type Output = code_;
    fn shl(self, other: u16) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for code_ {
    type Output = code_;
    fn shl(self, other: u64) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for code_ {
    type Output = code_;
    fn shl(self, other: usize) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for code_ {
    type Output = code_;
    fn shr(self, other: code_) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for code_ {
    type Output = code_;
    fn shr(self, other: i32) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for code_ {
    type Output = code_;
    fn shr(self, other: i8) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for code_ {
    type Output = code_;
    fn shr(self, other: i16) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for code_ {
    type Output = code_;
    fn shr(self, other: i64) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for code_ {
    type Output = code_;
    fn shr(self, other: u32) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for code_ {
    type Output = code_;
    fn shr(self, other: u8) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for code_ {
    type Output = code_;
    fn shr(self, other: u16) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for code_ {
    type Output = code_;
    fn shr(self, other: u64) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for code_ {
    type Output = code_;
    fn shr(self, other: usize) -> code_ {
        code_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for code_ {}

impl Ord for code_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct counter(pub Arc<GoCell<Option<i64>>>);

impl Clone for counter {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        counter(Arc::new(GoCell::new(__value)))
    }
}

impl Default for counter {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl counter {
    pub fn __go_pointer_text(&self) -> String {
        let mut __self = self.clone();
        let __text = (*__self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}


impl Display for counter {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for counter {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for counter {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for counter {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for counter {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<counter> for i64 {
    fn eq(&self, other: &counter) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<counter> for i64 {
    fn partial_cmp(&self, other: &counter) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for counter {
    type Output = counter;
    fn add(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for counter {
    type Output = counter;
    fn add(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<counter> for i64 {
    type Output = counter;
    fn add(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for counter {
    type Output = counter;
    fn sub(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for counter {
    type Output = counter;
    fn sub(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<counter> for i64 {
    type Output = counter;
    fn sub(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for counter {
    type Output = counter;
    fn mul(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for counter {
    type Output = counter;
    fn mul(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<counter> for i64 {
    type Output = counter;
    fn mul(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for counter {
    type Output = counter;
    fn div(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for counter {
    type Output = counter;
    fn div(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<counter> for i64 {
    type Output = counter;
    fn div(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for counter {
    type Output = counter;
    fn neg(self) -> counter {
        counter(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for counter {
    type Output = counter;
    fn rem(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for counter {
    type Output = counter;
    fn rem(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<counter> for i64 {
    type Output = counter;
    fn rem(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for counter {
    type Output = counter;
    fn bitand(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for counter {
    type Output = counter;
    fn bitand(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<counter> for i64 {
    type Output = counter;
    fn bitand(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for counter {
    type Output = counter;
    fn bitor(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for counter {
    type Output = counter;
    fn bitor(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<counter> for i64 {
    type Output = counter;
    fn bitor(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for counter {
    type Output = counter;
    fn bitxor(self, other: Self) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for counter {
    type Output = counter;
    fn bitxor(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<counter> for i64 {
    type Output = counter;
    fn bitxor(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for counter {
    type Output = counter;
    fn not(self) -> counter {
        counter(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for counter {
    type Output = counter;
    fn shl(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for counter {
    type Output = counter;
    fn shl(self, other: i32) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for counter {
    type Output = counter;
    fn shl(self, other: i8) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for counter {
    type Output = counter;
    fn shl(self, other: i16) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for counter {
    type Output = counter;
    fn shl(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for counter {
    type Output = counter;
    fn shl(self, other: u32) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for counter {
    type Output = counter;
    fn shl(self, other: u8) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for counter {
    type Output = counter;
    fn shl(self, other: u16) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for counter {
    type Output = counter;
    fn shl(self, other: u64) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for counter {
    type Output = counter;
    fn shl(self, other: usize) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for counter {
    type Output = counter;
    fn shr(self, other: counter) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for counter {
    type Output = counter;
    fn shr(self, other: i32) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for counter {
    type Output = counter;
    fn shr(self, other: i8) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for counter {
    type Output = counter;
    fn shr(self, other: i16) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for counter {
    type Output = counter;
    fn shr(self, other: i64) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for counter {
    type Output = counter;
    fn shr(self, other: u32) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for counter {
    type Output = counter;
    fn shr(self, other: u8) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for counter {
    type Output = counter;
    fn shr(self, other: u16) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for counter {
    type Output = counter;
    fn shr(self, other: u64) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for counter {
    type Output = counter;
    fn shr(self, other: usize) -> counter {
        counter(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for counter {}

impl Ord for counter {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct label_(pub Arc<GoCell<Option<i64>>>);

impl Clone for label_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        label_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for label_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl label_ {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}


impl Display for label_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for label_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for label_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for label_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for label_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<label_> for i64 {
    fn eq(&self, other: &label_) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<label_> for i64 {
    fn partial_cmp(&self, other: &label_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for label_ {
    type Output = label_;
    fn add(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for label_ {
    type Output = label_;
    fn add(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<label_> for i64 {
    type Output = label_;
    fn add(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for label_ {
    type Output = label_;
    fn sub(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for label_ {
    type Output = label_;
    fn sub(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<label_> for i64 {
    type Output = label_;
    fn sub(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for label_ {
    type Output = label_;
    fn mul(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for label_ {
    type Output = label_;
    fn mul(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<label_> for i64 {
    type Output = label_;
    fn mul(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for label_ {
    type Output = label_;
    fn div(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for label_ {
    type Output = label_;
    fn div(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<label_> for i64 {
    type Output = label_;
    fn div(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for label_ {
    type Output = label_;
    fn neg(self) -> label_ {
        label_(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for label_ {
    type Output = label_;
    fn rem(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for label_ {
    type Output = label_;
    fn rem(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<label_> for i64 {
    type Output = label_;
    fn rem(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for label_ {
    type Output = label_;
    fn bitand(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for label_ {
    type Output = label_;
    fn bitand(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<label_> for i64 {
    type Output = label_;
    fn bitand(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for label_ {
    type Output = label_;
    fn bitor(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for label_ {
    type Output = label_;
    fn bitor(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<label_> for i64 {
    type Output = label_;
    fn bitor(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for label_ {
    type Output = label_;
    fn bitxor(self, other: Self) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for label_ {
    type Output = label_;
    fn bitxor(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<label_> for i64 {
    type Output = label_;
    fn bitxor(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for label_ {
    type Output = label_;
    fn not(self) -> label_ {
        label_(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for label_ {
    type Output = label_;
    fn shl(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for label_ {
    type Output = label_;
    fn shl(self, other: i32) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for label_ {
    type Output = label_;
    fn shl(self, other: i8) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for label_ {
    type Output = label_;
    fn shl(self, other: i16) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for label_ {
    type Output = label_;
    fn shl(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for label_ {
    type Output = label_;
    fn shl(self, other: u32) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for label_ {
    type Output = label_;
    fn shl(self, other: u8) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for label_ {
    type Output = label_;
    fn shl(self, other: u16) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for label_ {
    type Output = label_;
    fn shl(self, other: u64) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for label_ {
    type Output = label_;
    fn shl(self, other: usize) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for label_ {
    type Output = label_;
    fn shr(self, other: label_) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for label_ {
    type Output = label_;
    fn shr(self, other: i32) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for label_ {
    type Output = label_;
    fn shr(self, other: i8) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for label_ {
    type Output = label_;
    fn shr(self, other: i16) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for label_ {
    type Output = label_;
    fn shr(self, other: i64) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for label_ {
    type Output = label_;
    fn shr(self, other: u32) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for label_ {
    type Output = label_;
    fn shr(self, other: u8) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for label_ {
    type Output = label_;
    fn shr(self, other: u16) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for label_ {
    type Output = label_;
    fn shr(self, other: u64) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for label_ {
    type Output = label_;
    fn shr(self, other: usize) -> label_ {
        label_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for label_ {}

impl Ord for label_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct mark(pub Arc<GoCell<Option<i64>>>);

impl Clone for mark {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        mark(Arc::new(GoCell::new(__value)))
    }
}

impl Default for mark {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl mark {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}


impl Display for mark {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for mark {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for mark {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for mark {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for mark {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<mark> for i64 {
    fn eq(&self, other: &mark) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<mark> for i64 {
    fn partial_cmp(&self, other: &mark) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for mark {
    type Output = mark;
    fn add(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for mark {
    type Output = mark;
    fn add(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<mark> for i64 {
    type Output = mark;
    fn add(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for mark {
    type Output = mark;
    fn sub(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for mark {
    type Output = mark;
    fn sub(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<mark> for i64 {
    type Output = mark;
    fn sub(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for mark {
    type Output = mark;
    fn mul(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for mark {
    type Output = mark;
    fn mul(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<mark> for i64 {
    type Output = mark;
    fn mul(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for mark {
    type Output = mark;
    fn div(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for mark {
    type Output = mark;
    fn div(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<mark> for i64 {
    type Output = mark;
    fn div(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for mark {
    type Output = mark;
    fn neg(self) -> mark {
        mark(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for mark {
    type Output = mark;
    fn rem(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for mark {
    type Output = mark;
    fn rem(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<mark> for i64 {
    type Output = mark;
    fn rem(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for mark {
    type Output = mark;
    fn bitand(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for mark {
    type Output = mark;
    fn bitand(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<mark> for i64 {
    type Output = mark;
    fn bitand(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for mark {
    type Output = mark;
    fn bitor(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for mark {
    type Output = mark;
    fn bitor(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<mark> for i64 {
    type Output = mark;
    fn bitor(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for mark {
    type Output = mark;
    fn bitxor(self, other: Self) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for mark {
    type Output = mark;
    fn bitxor(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<mark> for i64 {
    type Output = mark;
    fn bitxor(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for mark {
    type Output = mark;
    fn not(self) -> mark {
        mark(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for mark {
    type Output = mark;
    fn shl(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for mark {
    type Output = mark;
    fn shl(self, other: i32) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for mark {
    type Output = mark;
    fn shl(self, other: i8) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for mark {
    type Output = mark;
    fn shl(self, other: i16) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for mark {
    type Output = mark;
    fn shl(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for mark {
    type Output = mark;
    fn shl(self, other: u32) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for mark {
    type Output = mark;
    fn shl(self, other: u8) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for mark {
    type Output = mark;
    fn shl(self, other: u16) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for mark {
    type Output = mark;
    fn shl(self, other: u64) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for mark {
    type Output = mark;
    fn shl(self, other: usize) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for mark {
    type Output = mark;
    fn shr(self, other: mark) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for mark {
    type Output = mark;
    fn shr(self, other: i32) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for mark {
    type Output = mark;
    fn shr(self, other: i8) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for mark {
    type Output = mark;
    fn shr(self, other: i16) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for mark {
    type Output = mark;
    fn shr(self, other: i64) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for mark {
    type Output = mark;
    fn shr(self, other: u32) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for mark {
    type Output = mark;
    fn shr(self, other: u8) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for mark {
    type Output = mark;
    fn shr(self, other: u16) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for mark {
    type Output = mark;
    fn shr(self, other: u64) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for mark {
    type Output = mark;
    fn shr(self, other: usize) -> mark {
        mark(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for mark {}

impl Ord for mark {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct item_(pub Arc<GoCell<Option<i64>>>);

impl Clone for item_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        item_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for item_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for item_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for item_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for item_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for item_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for item_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<item_> for i64 {
    fn eq(&self, other: &item_) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<item_> for i64 {
    fn partial_cmp(&self, other: &item_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for item_ {
    type Output = item_;
    fn add(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for item_ {
    type Output = item_;
    fn add(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<item_> for i64 {
    type Output = item_;
    fn add(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for item_ {
    type Output = item_;
    fn sub(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for item_ {
    type Output = item_;
    fn sub(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<item_> for i64 {
    type Output = item_;
    fn sub(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for item_ {
    type Output = item_;
    fn mul(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for item_ {
    type Output = item_;
    fn mul(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<item_> for i64 {
    type Output = item_;
    fn mul(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for item_ {
    type Output = item_;
    fn div(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for item_ {
    type Output = item_;
    fn div(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<item_> for i64 {
    type Output = item_;
    fn div(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for item_ {
    type Output = item_;
    fn neg(self) -> item_ {
        item_(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for item_ {
    type Output = item_;
    fn rem(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for item_ {
    type Output = item_;
    fn rem(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<item_> for i64 {
    type Output = item_;
    fn rem(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for item_ {
    type Output = item_;
    fn bitand(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for item_ {
    type Output = item_;
    fn bitand(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<item_> for i64 {
    type Output = item_;
    fn bitand(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for item_ {
    type Output = item_;
    fn bitor(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for item_ {
    type Output = item_;
    fn bitor(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<item_> for i64 {
    type Output = item_;
    fn bitor(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for item_ {
    type Output = item_;
    fn bitxor(self, other: Self) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for item_ {
    type Output = item_;
    fn bitxor(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<item_> for i64 {
    type Output = item_;
    fn bitxor(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for item_ {
    type Output = item_;
    fn not(self) -> item_ {
        item_(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for item_ {
    type Output = item_;
    fn shl(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for item_ {
    type Output = item_;
    fn shl(self, other: i32) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for item_ {
    type Output = item_;
    fn shl(self, other: i8) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for item_ {
    type Output = item_;
    fn shl(self, other: i16) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for item_ {
    type Output = item_;
    fn shl(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for item_ {
    type Output = item_;
    fn shl(self, other: u32) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for item_ {
    type Output = item_;
    fn shl(self, other: u8) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for item_ {
    type Output = item_;
    fn shl(self, other: u16) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for item_ {
    type Output = item_;
    fn shl(self, other: u64) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for item_ {
    type Output = item_;
    fn shl(self, other: usize) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for item_ {
    type Output = item_;
    fn shr(self, other: item_) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for item_ {
    type Output = item_;
    fn shr(self, other: i32) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for item_ {
    type Output = item_;
    fn shr(self, other: i8) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for item_ {
    type Output = item_;
    fn shr(self, other: i16) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for item_ {
    type Output = item_;
    fn shr(self, other: i64) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for item_ {
    type Output = item_;
    fn shr(self, other: u32) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for item_ {
    type Output = item_;
    fn shr(self, other: u8) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for item_ {
    type Output = item_;
    fn shr(self, other: u16) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for item_ {
    type Output = item_;
    fn shr(self, other: u64) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for item_ {
    type Output = item_;
    fn shr(self, other: usize) -> item_ {
        item_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for item_ {}

impl Ord for item_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, Default)]
pub struct items_(pub Arc<GoCell<Option<Vec<item_>>>>);

impl Display for items_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


/// both prints through Error, which fmt prefers to String.
#[derive(Debug)]
pub struct both(pub Arc<GoCell<Option<i64>>>);

impl Clone for both {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        both(Arc::new(GoCell::new(__value)))
    }
}

impl Default for both {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for both {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for both {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for both {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for both {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for both {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<both> for i64 {
    fn eq(&self, other: &both) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<both> for i64 {
    fn partial_cmp(&self, other: &both) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for both {
    type Output = both;
    fn add(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for both {
    type Output = both;
    fn add(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<both> for i64 {
    type Output = both;
    fn add(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for both {
    type Output = both;
    fn sub(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for both {
    type Output = both;
    fn sub(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<both> for i64 {
    type Output = both;
    fn sub(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for both {
    type Output = both;
    fn mul(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for both {
    type Output = both;
    fn mul(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<both> for i64 {
    type Output = both;
    fn mul(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for both {
    type Output = both;
    fn div(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for both {
    type Output = both;
    fn div(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<both> for i64 {
    type Output = both;
    fn div(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for both {
    type Output = both;
    fn neg(self) -> both {
        both(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for both {
    type Output = both;
    fn rem(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for both {
    type Output = both;
    fn rem(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<both> for i64 {
    type Output = both;
    fn rem(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for both {
    type Output = both;
    fn bitand(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for both {
    type Output = both;
    fn bitand(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<both> for i64 {
    type Output = both;
    fn bitand(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for both {
    type Output = both;
    fn bitor(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for both {
    type Output = both;
    fn bitor(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<both> for i64 {
    type Output = both;
    fn bitor(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for both {
    type Output = both;
    fn bitxor(self, other: Self) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for both {
    type Output = both;
    fn bitxor(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<both> for i64 {
    type Output = both;
    fn bitxor(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for both {
    type Output = both;
    fn not(self) -> both {
        both(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for both {
    type Output = both;
    fn shl(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for both {
    type Output = both;
    fn shl(self, other: i32) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for both {
    type Output = both;
    fn shl(self, other: i8) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for both {
    type Output = both;
    fn shl(self, other: i16) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for both {
    type Output = both;
    fn shl(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for both {
    type Output = both;
    fn shl(self, other: u32) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for both {
    type Output = both;
    fn shl(self, other: u8) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for both {
    type Output = both;
    fn shl(self, other: u16) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for both {
    type Output = both;
    fn shl(self, other: u64) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for both {
    type Output = both;
    fn shl(self, other: usize) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for both {
    type Output = both;
    fn shr(self, other: both) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for both {
    type Output = both;
    fn shr(self, other: i32) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for both {
    type Output = both;
    fn shr(self, other: i8) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for both {
    type Output = both;
    fn shr(self, other: i16) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for both {
    type Output = both;
    fn shr(self, other: i64) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for both {
    type Output = both;
    fn shr(self, other: u32) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for both {
    type Output = both;
    fn shr(self, other: u8) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for both {
    type Output = both;
    fn shr(self, other: u16) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for both {
    type Output = both;
    fn shr(self, other: u64) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for both {
    type Output = both;
    fn shr(self, other: usize) -> both {
        both(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for both {}

impl Ord for both {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


/// rank's Error returns an int, so fmt prints it through String; tagged's
/// String returns a Label, not a string, so fmt prints its address.
#[derive(Debug)]
pub struct rank(pub Arc<GoCell<Option<i64>>>);

impl Clone for rank {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        rank(Arc::new(GoCell::new(__value)))
    }
}

impl Default for rank {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl rank {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}


impl Display for rank {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for rank {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for rank {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for rank {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for rank {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<rank> for i64 {
    fn eq(&self, other: &rank) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<rank> for i64 {
    fn partial_cmp(&self, other: &rank) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for rank {
    type Output = rank;
    fn add(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for rank {
    type Output = rank;
    fn add(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<rank> for i64 {
    type Output = rank;
    fn add(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for rank {
    type Output = rank;
    fn sub(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for rank {
    type Output = rank;
    fn sub(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<rank> for i64 {
    type Output = rank;
    fn sub(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for rank {
    type Output = rank;
    fn mul(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for rank {
    type Output = rank;
    fn mul(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<rank> for i64 {
    type Output = rank;
    fn mul(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for rank {
    type Output = rank;
    fn div(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for rank {
    type Output = rank;
    fn div(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<rank> for i64 {
    type Output = rank;
    fn div(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for rank {
    type Output = rank;
    fn neg(self) -> rank {
        rank(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for rank {
    type Output = rank;
    fn rem(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for rank {
    type Output = rank;
    fn rem(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<rank> for i64 {
    type Output = rank;
    fn rem(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for rank {
    type Output = rank;
    fn bitand(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for rank {
    type Output = rank;
    fn bitand(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<rank> for i64 {
    type Output = rank;
    fn bitand(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for rank {
    type Output = rank;
    fn bitor(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for rank {
    type Output = rank;
    fn bitor(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<rank> for i64 {
    type Output = rank;
    fn bitor(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for rank {
    type Output = rank;
    fn bitxor(self, other: Self) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for rank {
    type Output = rank;
    fn bitxor(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<rank> for i64 {
    type Output = rank;
    fn bitxor(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for rank {
    type Output = rank;
    fn not(self) -> rank {
        rank(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for rank {
    type Output = rank;
    fn shl(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for rank {
    type Output = rank;
    fn shl(self, other: i32) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for rank {
    type Output = rank;
    fn shl(self, other: i8) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for rank {
    type Output = rank;
    fn shl(self, other: i16) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for rank {
    type Output = rank;
    fn shl(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for rank {
    type Output = rank;
    fn shl(self, other: u32) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for rank {
    type Output = rank;
    fn shl(self, other: u8) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for rank {
    type Output = rank;
    fn shl(self, other: u16) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for rank {
    type Output = rank;
    fn shl(self, other: u64) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for rank {
    type Output = rank;
    fn shl(self, other: usize) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for rank {
    type Output = rank;
    fn shr(self, other: rank) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for rank {
    type Output = rank;
    fn shr(self, other: i32) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for rank {
    type Output = rank;
    fn shr(self, other: i8) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for rank {
    type Output = rank;
    fn shr(self, other: i16) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for rank {
    type Output = rank;
    fn shr(self, other: i64) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for rank {
    type Output = rank;
    fn shr(self, other: u32) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for rank {
    type Output = rank;
    fn shr(self, other: u8) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for rank {
    type Output = rank;
    fn shr(self, other: u16) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for rank {
    type Output = rank;
    fn shr(self, other: u64) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for rank {
    type Output = rank;
    fn shr(self, other: usize) -> rank {
        rank(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for rank {}

impl Ord for rank {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Label(pub Arc<GoCell<Option<String>>>);

impl Clone for Label {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Label(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Label {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Label {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Label {}

impl Ord for Label {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Label {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Label {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Label {
    type Output = Label;
    fn add(self, other: Self) -> Label {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        Label(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Label {
    type Output = Label;
    fn add(self, other: String) -> Label {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Label(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Label {
    type Output = Label;
    fn add(self, other: &str) -> Label {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        Label(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug)]
pub struct tagged(pub Arc<GoCell<Option<i64>>>);

impl Clone for tagged {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        tagged(Arc::new(GoCell::new(__value)))
    }
}

impl Default for tagged {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for tagged {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for tagged {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for tagged {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for tagged {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for tagged {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<tagged> for i64 {
    fn eq(&self, other: &tagged) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<tagged> for i64 {
    fn partial_cmp(&self, other: &tagged) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for tagged {
    type Output = tagged;
    fn add(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for tagged {
    type Output = tagged;
    fn add(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<tagged> for i64 {
    type Output = tagged;
    fn add(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for tagged {
    type Output = tagged;
    fn sub(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for tagged {
    type Output = tagged;
    fn sub(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<tagged> for i64 {
    type Output = tagged;
    fn sub(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for tagged {
    type Output = tagged;
    fn mul(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for tagged {
    type Output = tagged;
    fn mul(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<tagged> for i64 {
    type Output = tagged;
    fn mul(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for tagged {
    type Output = tagged;
    fn div(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for tagged {
    type Output = tagged;
    fn div(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<tagged> for i64 {
    type Output = tagged;
    fn div(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for tagged {
    type Output = tagged;
    fn neg(self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for tagged {
    type Output = tagged;
    fn rem(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for tagged {
    type Output = tagged;
    fn rem(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<tagged> for i64 {
    type Output = tagged;
    fn rem(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for tagged {
    type Output = tagged;
    fn bitand(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for tagged {
    type Output = tagged;
    fn bitand(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<tagged> for i64 {
    type Output = tagged;
    fn bitand(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for tagged {
    type Output = tagged;
    fn bitor(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for tagged {
    type Output = tagged;
    fn bitor(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<tagged> for i64 {
    type Output = tagged;
    fn bitor(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for tagged {
    type Output = tagged;
    fn bitxor(self, other: Self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for tagged {
    type Output = tagged;
    fn bitxor(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<tagged> for i64 {
    type Output = tagged;
    fn bitxor(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for tagged {
    type Output = tagged;
    fn not(self) -> tagged {
        tagged(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for tagged {
    type Output = tagged;
    fn shl(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for tagged {
    type Output = tagged;
    fn shl(self, other: i32) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for tagged {
    type Output = tagged;
    fn shl(self, other: i8) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for tagged {
    type Output = tagged;
    fn shl(self, other: i16) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for tagged {
    type Output = tagged;
    fn shl(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for tagged {
    type Output = tagged;
    fn shl(self, other: u32) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for tagged {
    type Output = tagged;
    fn shl(self, other: u8) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for tagged {
    type Output = tagged;
    fn shl(self, other: u16) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for tagged {
    type Output = tagged;
    fn shl(self, other: u64) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for tagged {
    type Output = tagged;
    fn shl(self, other: usize) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for tagged {
    type Output = tagged;
    fn shr(self, other: tagged) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for tagged {
    type Output = tagged;
    fn shr(self, other: i32) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for tagged {
    type Output = tagged;
    fn shr(self, other: i8) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for tagged {
    type Output = tagged;
    fn shr(self, other: i16) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for tagged {
    type Output = tagged;
    fn shr(self, other: i64) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for tagged {
    type Output = tagged;
    fn shr(self, other: u32) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for tagged {
    type Output = tagged;
    fn shr(self, other: u8) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for tagged {
    type Output = tagged;
    fn shr(self, other: u16) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for tagged {
    type Output = tagged;
    fn shr(self, other: u64) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for tagged {
    type Output = tagged;
    fn shr(self, other: usize) -> tagged {
        tagged(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for tagged {}

impl Ord for tagged {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct gauge(pub Arc<GoCell<Option<i64>>>);

impl Clone for gauge {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        gauge(Arc::new(GoCell::new(__value)))
    }
}

impl Default for gauge {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for gauge {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for gauge {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for gauge {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for gauge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for gauge {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<gauge> for i64 {
    fn eq(&self, other: &gauge) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<gauge> for i64 {
    fn partial_cmp(&self, other: &gauge) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for gauge {
    type Output = gauge;
    fn add(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for gauge {
    type Output = gauge;
    fn add(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<gauge> for i64 {
    type Output = gauge;
    fn add(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for gauge {
    type Output = gauge;
    fn sub(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for gauge {
    type Output = gauge;
    fn sub(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<gauge> for i64 {
    type Output = gauge;
    fn sub(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for gauge {
    type Output = gauge;
    fn mul(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for gauge {
    type Output = gauge;
    fn mul(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<gauge> for i64 {
    type Output = gauge;
    fn mul(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for gauge {
    type Output = gauge;
    fn div(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for gauge {
    type Output = gauge;
    fn div(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<gauge> for i64 {
    type Output = gauge;
    fn div(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for gauge {
    type Output = gauge;
    fn neg(self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for gauge {
    type Output = gauge;
    fn rem(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for gauge {
    type Output = gauge;
    fn rem(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<gauge> for i64 {
    type Output = gauge;
    fn rem(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for gauge {
    type Output = gauge;
    fn bitand(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for gauge {
    type Output = gauge;
    fn bitand(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<gauge> for i64 {
    type Output = gauge;
    fn bitand(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for gauge {
    type Output = gauge;
    fn bitor(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for gauge {
    type Output = gauge;
    fn bitor(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<gauge> for i64 {
    type Output = gauge;
    fn bitor(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for gauge {
    type Output = gauge;
    fn bitxor(self, other: Self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for gauge {
    type Output = gauge;
    fn bitxor(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<gauge> for i64 {
    type Output = gauge;
    fn bitxor(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for gauge {
    type Output = gauge;
    fn not(self) -> gauge {
        gauge(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for gauge {
    type Output = gauge;
    fn shl(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for gauge {
    type Output = gauge;
    fn shl(self, other: i32) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for gauge {
    type Output = gauge;
    fn shl(self, other: i8) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for gauge {
    type Output = gauge;
    fn shl(self, other: i16) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for gauge {
    type Output = gauge;
    fn shl(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for gauge {
    type Output = gauge;
    fn shl(self, other: u32) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for gauge {
    type Output = gauge;
    fn shl(self, other: u8) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for gauge {
    type Output = gauge;
    fn shl(self, other: u16) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for gauge {
    type Output = gauge;
    fn shl(self, other: u64) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for gauge {
    type Output = gauge;
    fn shl(self, other: usize) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for gauge {
    type Output = gauge;
    fn shr(self, other: gauge) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for gauge {
    type Output = gauge;
    fn shr(self, other: i32) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for gauge {
    type Output = gauge;
    fn shr(self, other: i8) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for gauge {
    type Output = gauge;
    fn shr(self, other: i16) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for gauge {
    type Output = gauge;
    fn shr(self, other: i64) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for gauge {
    type Output = gauge;
    fn shr(self, other: u32) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for gauge {
    type Output = gauge;
    fn shr(self, other: u8) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for gauge {
    type Output = gauge;
    fn shr(self, other: u16) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for gauge {
    type Output = gauge;
    fn shr(self, other: u64) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for gauge {
    type Output = gauge;
    fn shr(self, other: usize) -> gauge {
        gauge(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for gauge {}

impl Ord for gauge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub(crate) static shownItems: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<items_>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static current_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<gauge>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *shownItems.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *current_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
}


impl celsius {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{:.1}C", (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as f64))).lock().unwrap().as_ref().unwrap())))))
    }
}

impl code_ {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("code {}", (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as i64))).lock().unwrap().as_ref().unwrap())))))
    }
}

impl counter {
    /// String counts its calls, through its pointer receiver.
    pub fn string(&mut self) -> Arc<GoCell<Option<String>>> {
        { let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + 1 as i64); }
        Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "seen ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as i64))).lock().unwrap().as_ref().unwrap()))))))
    }
}

impl label_ {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        if false {
        return Arc::new(GoCell::new(Some("missing".to_string())));
    }
        Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "label ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as i64))).lock().unwrap().as_ref().unwrap()))))))
    }
}

impl mark {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("mark".to_string())))
    }
}

impl item_ {
    /// String reads the items holding it again, through shownItems.
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let mut all = Arc::new(GoCell::new(Some((*(*shownItems.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).clone())));
        return Arc::new(GoCell::new(Some(format!("{}{}{}{}", format!("{}", "item ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", " of ".to_string()), format!("{}", { let __slice_holder = { let __named_slice = all.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })))));
    }
}

impl both {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("error".to_string())))
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("string".to_string())))
    }
}

impl StdError for both {}


impl rank {
    pub fn error(&self) -> i64 {
        7
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("rank".to_string())))
    }
}

impl tagged {
    pub fn string(&self) -> Arc<GoCell<Option<Label>>> {
        Arc::new(GoCell::new(Some(Label(Arc::new(GoCell::new(Some("label".to_string())))))))
    }
}

impl gauge {
    /// String reads the gauge again through current, which can be the pointer
    /// being printed.
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("gauge {} of {}", format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*(*(*current_1.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).clone().0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()))))))
    }
}

/// shape says how fmt printed a pointer: as an address, or as & and the
/// value it points to; the address itself differs from run to run. Only a
/// whole 0x token is an address, so any other text still shows.
pub fn shape(text: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    if is_address(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) {
            return Arc::new(GoCell::new(Some("address".to_string())));
        } else if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("[".to_string())))) && strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("]".to_string())))) {
            return Arc::new(GoCell::new(Some({
                let mut __s = String::new();
                __s.push_str(&format!("{}", "[".to_string()));
                __s.push_str(&format!("{}", (*shape(Arc::new(GoCell::new(Some({ let __s = &((*text.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; let __high = ({ let __tmp_x = (({ let __len = (*text.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; __s[__low..__high].to_string() })))).lock().unwrap().as_ref().unwrap())));
                __s.push_str(&format!("{}", "]".to_string()));
                __s
            })));
        } else if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("{".to_string())))) && strings::has_suffix(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("}".to_string())))) {
            return Arc::new(GoCell::new(Some({
                let mut __s = String::new();
                __s.push_str(&format!("{}", "{".to_string()));
                __s.push_str(&format!("{}", (*shape(Arc::new(GoCell::new(Some({ let __s = &((*text.lock().unwrap().as_ref().unwrap()).clone()); let __low = (1) as usize; let __high = ({ let __tmp_x = (({ let __len = (*text.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; __s[__low..__high].to_string() })))).lock().unwrap().as_ref().unwrap())));
                __s.push_str(&format!("{}", "}".to_string()));
                __s
            })));
        }
    return { let __owned = text.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn is_address(text: Arc<GoCell<Option<String>>>) -> bool {
    if !strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("0x".to_string())))) || {
        let __tmp_x =
            (*strings::trim(Arc::new(GoCell::new(Some({ let __s = &((*text.lock().unwrap().as_ref().unwrap()).clone()); let __low = (2) as usize; __s[__low..].to_string() }))), Arc::new(GoCell::new(Some("0".to_string())))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = "".to_string();
        __tmp_x == __tmp_y
    } {
        return false;
    }
    for (_, __range_r) in { let __range_string = (*Arc::new(GoCell::new(Some({ let __s = &((*text.lock().unwrap().as_ref().unwrap()).clone()); let __low = (2) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap()).clone(); __range_string }.char_indices() {
        let r = __range_r as i32;
        if !strings::contains_rune(Arc::new(GoCell::new(Some("0123456789abcdef".to_string()))), Arc::new(GoCell::new(Some(r)))) {
        return false;
    }
    }
    true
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

    __go_init_all();
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    let (mut x, mut s, mut b, mut f) = (Arc::new(GoCell::new(Some(3i64))), Arc::new(GoCell::new(Some("s".to_string()))), Arc::new(GoCell::new(Some(true))), Arc::new(GoCell::new(Some(2.5))));
    let mut n = Arc::new(GoCell::new(Some(level(Arc::new(GoCell::new(Some(2 as i64)))))));
    let mut ns = Arc::new(GoCell::new(Some(names(Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()])))))));
    let mut r = Arc::new(GoCell::new(Some(ratio(Arc::new(GoCell::new(Some(1.5 as f64)))))));
    let mut temp = Arc::new(GoCell::new(Some(celsius(Arc::new(GoCell::new(Some(21.5 as f64)))))));
    let mut c = Arc::new(GoCell::new(Some(code_(Arc::new(GoCell::new(Some(7 as i64)))))));
    let mut nilInt: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let mut values = Arc::new(GoCell::new(Some(vec![Box::new(x.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(s.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(b.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(f.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(ns.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(r.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(temp.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(c.clone().clone()) as Box<dyn Any + Send + Sync>, Box::new(nilInt.clone()) as Box<dyn Any + Send + Sync>])));
    { let __range_holder = values.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for v in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{} {}\n", format!("{}", (*shape(Arc::new(GoCell::new(Some(format!("{}", format!("{}", format_any(v.as_ref()))))))).lock().unwrap().as_ref().unwrap())), format!("{}", __go_type_name(v.as_ref())));
    } }
    println!("{} {}", format!("{}", (*shape(Arc::new(GoCell::new(Some(format!("{}", format!("{}", format_any_slice(&Arc::new(GoCell::new(Some(vec![Box::new(x.clone().clone()) as Box<dyn Any + Send + Sync>])))))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*shape(Arc::new(GoCell::new(Some(format!("{}", format!("{}", format_any_slice(&Arc::new(GoCell::new(Some(vec![Box::new(ns.clone().clone()) as Box<dyn Any + Send + Sync>])))))))))).lock().unwrap().as_ref().unwrap())));
    type holder = AnonymousStruct1;
    println!("{}", format!("{}", (*shape(Arc::new(GoCell::new(Some(format!("{}", format!("{}", holder { v: Arc::new(GoCell::new(Some(Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>))), ..Default::default() })))))).lock().unwrap().as_ref().unwrap())));
    let mut p: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>)));let mut q: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(n.clone().clone()) as Box<dyn Any + Send + Sync>)));
    println!("{} {} {} {}", format!("{}", { let __tmp_x = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match p.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __text = match q.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }))))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", go_any_eq(&p, &q)), format!("{}", go_any_eq(&p, &Arc::new(GoCell::new(Some(Box::new(r.clone().clone()) as Box<dyn Any + Send + Sync>))))), format!("{}", { let __v = (*(({
        let val = p.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<level>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.level")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.level")
        }
    })).lock().unwrap().as_ref().unwrap()).clone(); __v }));
    { let new_val = level(Arc::new(GoCell::new(Some(9 as i64)))); let __deref_target = ({
        let val = p.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<level>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.level")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.level")
        }
    }).clone(); *__deref_target.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut g = Arc::new(GoCell::new(Some(gauge(Arc::new(GoCell::new(Some(4 as i64)))))));
    { let new_val = g.clone().clone(); *current_1.lock().unwrap() = Some(new_val); };
    let mut shown = { let __global_ptr = (*current_1.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
    println!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(shown.clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut k = Arc::new(GoCell::new(Some(counter(Arc::new(GoCell::new(Some(4 as i64)))))));
    println!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(k.clone().clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())));
    let mut nl: Arc<GoCell<Option<label_>>> = Arc::new(GoCell::new(None));
    let mut nm: Arc<GoCell<Option<mark>>> = Arc::new(GoCell::new(None));
    let mut lb = Arc::new(GoCell::new(Some(label_(Arc::new(GoCell::new(Some(3 as i64)))))));
    println!("{} {} {}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(nl.clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(nm.clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(lb.clone().clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut its = Arc::new(GoCell::new(Some(items_(Arc::new(GoCell::new(Some(vec![item_(Arc::new(GoCell::new(Some(1 as i64)))), item_(Arc::new(GoCell::new(Some(2 as i64))))])))))));
    { let new_val = its.clone().clone(); *shownItems.lock().unwrap() = Some(new_val); };
    let mut ip = { let __global_ptr = (*shownItems.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr };
    println!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(ip.clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut bo = Arc::new(GoCell::new(Some(both(Arc::new(GoCell::new(Some(1 as i64)))))));
    println!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(bo.clone().clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let (mut rk, mut tg) = (Arc::new(GoCell::new(Some(rank(Arc::new(GoCell::new(Some(1 as i64))))))), Arc::new(GoCell::new(Some(tagged(Arc::new(GoCell::new(Some(2 as i64))))))));
    { let __go_print_arg_1 = shape(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(tg.clone().clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); __arg_value })))); let __go_print_value = println!("{} {}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some(Box::new(rk.clone().clone()) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
}

pub fn __go_nil_recv_both_string(b: Arc<GoCell<Option<both>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("string".to_string())))
}

pub fn __go_nil_recv_label___lower_string(l: Arc<GoCell<Option<label_>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*l.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("missing".to_string())));
    }
    Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "label ".to_string()), format!("{}", (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn __go_nil_recv_mark_string(__recv: Arc<GoCell<Option<mark>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("mark".to_string())))
}

pub fn __go_nil_recv_rank_error(r: Arc<GoCell<Option<rank>>>) -> i64 {
    7
}

pub fn __go_nil_recv_rank_string(r: Arc<GoCell<Option<rank>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("rank".to_string())))
}

pub fn __go_nil_recv_tagged_string(t: Arc<GoCell<Option<tagged>>>) -> Arc<GoCell<Option<Label>>> {
    Arc::new(GoCell::new(Some(Label(Arc::new(GoCell::new(Some("label".to_string())))))))
}

#[derive(Clone, Default)]
pub struct AnonymousStruct1 {
    pub v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            go_any_eq(&self.v, &other.v)
        )
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.v.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
