#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::ByName>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Grid>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Items>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Names>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Ptrs>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Scores>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Tagged>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<mine>() {
        format!("{}", v)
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

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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

#[derive(Clone, Default)]
pub struct mine(pub Arc<GoCell<Option<Vec<example_com_depnamedprintg_dep::r#mod::Item>>>>);

impl Display for mine {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


fn main() {
    go_install_panic_exit();
    ::example_com_depnamedprintg_dep::__go_init_all();

    let mut done = GoChannel::<String>::new_buffered(1 as usize);
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = "started".to_string(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", done.recv().unwrap_or_default()));
    let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Names>("dep.Names", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Names>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Names>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Names(Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()]))))) as Box<dyn Any + Send + Sync> })));
    println!("{}", format!("{}", { let __text = match a.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    println!("{}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Scores>("dep.Scores", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Scores>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Scores>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Scores(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("x".to_string(), Arc::new(GoCell::new(Some(1i64)))), ("w".to_string(), Arc::new(GoCell::new(Some(2i64))))])))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    println!("{} {} {}", format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Items>("dep.Items", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Items>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Items>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Items(Arc::new(GoCell::new(Some(vec![example_com_depnamedprintg_dep::r#mod::Item { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }, example_com_depnamedprintg_dep::r#mod::Item { n: Arc::new(GoCell::new(Some(2))), ..Default::default() }]))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Tagged>("dep.Tagged", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Tagged>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Tagged>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Tagged(Arc::new(GoCell::new(Some(vec![1i64, 2i64]))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>("*dep.Names", |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Arc::as_ptr(__typed) as *const (), || __typed.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Names>>>>().map_or(false, |__r| Arc::ptr_eq(__l, __r) || (__l.try_lock().map_or(false, |__guard| __guard.is_none()) && __r.try_lock().map_or(false, |__guard| __guard.is_none()))) })); Box::new(Arc::new(GoCell::new(Some(example_com_depnamedprintg_dep::r#mod::Names(Arc::new(GoCell::new(Some(vec!["p".to_string()]))))))).clone()) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut it = example_com_depnamedprintg_dep::r#mod::Item { n: Arc::new(GoCell::new(Some(3))), ..Default::default() };
    println!("{}", format!("{}", !{ let __nil_result = (*Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Ptrs>("dep.Ptrs", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Ptrs>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Ptrs>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Ptrs(Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(it.clone())))]))))) as Box<dyn Any + Send + Sync> }))).lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }));
    println!("{} {} {}", format!("{}", { let __text = match (example_com_depnamedprintg_dep::hidden()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<mine>("main.mine", |__value| { let __typed = __value.downcast_ref::<mine>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<mine>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(mine(Arc::new(GoCell::new(Some(vec![example_com_depnamedprintg_dep::r#mod::Item { n: Arc::new(GoCell::new(Some(7))), ..Default::default() }]))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::ByName>("dep.ByName", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::ByName>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::ByName>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::ByName(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Item>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(example_com_depnamedprintg_dep::r#mod::Item { n: Arc::new(GoCell::new(Some(8))), ..Default::default() }))))])))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut none: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Names>("dep.Names", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Names>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Names>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, None); Box::new(example_com_depnamedprintg_dep::r#mod::Names(Arc::new(GoCell::new(None::<Vec<String>>)))) as Box<dyn Any + Send + Sync> })));
    println!("{}", format!("{}", { let __text = match none.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut g: Arc<GoCell<Option<example_com_depnamedprintg_dep::r#mod::Grid>>> = Arc::new(GoCell::new(Some(example_com_depnamedprintg_dep::r#mod::Grid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 2, _>(|_| 0)))))))));
    { let __seq = { let __named_array = (*g.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __outer_idx = (0) as usize; let __idx = (1) as usize; let __rhs = 5; (*__seq.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    print!("{} {} {}\n", format!("{}", { let __text = match a.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match a.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match (Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_depnamedprintg_dep::r#mod::Grid>("dep.Grid", |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Grid>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Grid>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Grid>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_com_depnamedprintg_dep::r#mod::Grid>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new((*g.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
}