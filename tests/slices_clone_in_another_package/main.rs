#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::fmt::{Display};
use std::rc::{Rc};

fn format_slice<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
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

fn format_slice_wrapped<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.borrow();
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

fn main() {
    go_install_panic_exit();
    ::slices_clone_in_another_package_lib::__go_init_all();

    let mut dict = Rc::new(RefCell::new(Some(vec![1 as u8, 2 as u8, 3 as u8])));
    let mut names = Rc::new(RefCell::new(Some(vec!["a".to_string(), "b".to_string()])));
    let mut w = slices_clone_in_another_package_lib::new(dict.clone(), names.clone());
    { let __idx = (0) as usize; let __rhs = 9 as u8; (*dict.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (1) as usize; let __rhs = "z".to_string(); (*names.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    let mut copied = { let __recv = w.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.names(); __result };
    let mut copied = { let __slice_header = GoSliceHeader::go_slice_header(&copied); Rc::new(RefCell::new(__slice_header)) };
    { let __idx = (0) as usize; let __rhs = "changed".to_string(); (*copied.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {} {}", format!("{}", format_slice(&{ let __recv = w.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.dict(); __result })), format!("{}", format_slice(&{ let __recv = w.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.names(); __result })), format!("{}", format_slice(&copied)));
    let mut empty = slices_clone_in_another_package_lib::new(Rc::new(RefCell::new(None)), Rc::new(RefCell::new(None)));
    println!("{} {}", format!("{}", { let __nil_result = (*{ let __recv = empty.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.dict(); __result }.borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", ({ let __len = (*{ let __recv = empty.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.names(); __result }.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut window = Rc::new(RefCell::new(Some({ let __seq_holder = dict.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (1) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
    let mut shared = slices_clone_in_another_package_lib::new(window.clone(), Rc::new(RefCell::new(None)));
    { let __idx = (0) as usize; let __rhs = 7 as u8; (*window.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {}", format!("{}", format_slice(&{ let __recv = shared.clone(); let __recv_ptr: *const slices_clone_in_another_package_lib::r#mod::Writer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const slices_clone_in_another_package_lib::r#mod::Writer }; let __result = unsafe { &*__recv_ptr }.dict(); __result })), format!("{}", format_slice(&dict)));
}