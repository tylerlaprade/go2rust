#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::fmt::{Display, Formatter};
use std::rc::{Rc};


fn format_any(value: &dyn Any) -> String {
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
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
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

#[derive(Debug)]
pub struct label_(pub Rc<RefCell<Option<String>>>);

impl Clone for label_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        label_(Rc::new(RefCell::new(__value)))
    }
}

impl Default for label_ {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for label_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for label_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for label_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for label_ {}

impl Ord for label_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for label_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for label_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.borrow().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for label_ {
    type Output = label_;
    fn add(self, other: Self) -> label_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other.0.borrow().as_ref().unwrap());
        label_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for label_ {
    type Output = label_;
    fn add(self, other: String) -> label_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        label_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for label_ {
    type Output = label_;
    fn add(self, other: &str) -> label_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        label_(Rc::new(RefCell::new(Some(__joined))))
    }
}


impl label_ {
    pub fn show(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some((*self.0.borrow().as_ref().unwrap()).clone())))
    }
}

impl example_com_ifacenames_dep::Display_ for label_ {
    fn show(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some((*self.0.borrow().as_ref().unwrap()).clone())))
    }
    fn __go_clone_box_display(&self) -> Box<dyn example_com_ifacenames_dep::Display_> {
        Box::new(self.clone()) as Box<dyn example_com_ifacenames_dep::Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_display(&self, other: &dyn example_com_ifacenames_dep::Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<label_>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct label_Ptr(pub Rc<RefCell<Option<label_>>>);

impl std::fmt::Display for label_Ptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl example_com_ifacenames_dep::Display_ for label_Ptr {
    fn show(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const label_ = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const label_ };
        let __recv = unsafe { &*__recv_ptr };
        label_::show(__recv)
    }
    fn __go_clone_box_display(&self) -> Box<dyn example_com_ifacenames_dep::Display_> {
        Box::new(self.clone()) as Box<dyn example_com_ifacenames_dep::Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_display(&self, other: &dyn example_com_ifacenames_dep::Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<label_Ptr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_ifacenames_dep::__go_init_all();

    let mut d: Rc<RefCell<Option<Box<dyn example_com_ifacenames_dep::r#mod::Display_>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_ifacenames_dep::r#mod::Box_ { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn example_com_ifacenames_dep::r#mod::Display_>)));
    println!("{} {}", format!("{}", (*example_com_ifacenames_dep::render(d.clone()).borrow().as_ref().unwrap())), format!("{}", (*example_com_ifacenames_dep::render(Rc::new(RefCell::new(Some(Box::new(label_(Rc::new(RefCell::new(Some("hi".to_string()))))) as Box<dyn example_com_ifacenames_dep::r#mod::Display_>)))).borrow().as_ref().unwrap())));
    let mut a: Rc<RefCell<Option<Box<dyn Any>>>> = example_com_ifacenames_dep::wrap(Rc::new(RefCell::new(Some(Box::new(5i64) as Box<dyn Any>)))).clone();
    println!("{}", format!("{}", match a.borrow().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }));
}