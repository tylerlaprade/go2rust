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
    ::cmp::__go_init_all();

    type local = AnonymousStruct1;
    let mut f = Rc::new(RefCell::new(Some(Rc::new(move |a: local, b: local| -> i64 {
        return (*a.x.borrow().as_ref().unwrap()) - (*b.x.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn(local, local) -> i64>)));
    println!("{}", format!("{}", { let __f: Rc<dyn Fn(local, local) -> i64> = f.borrow().as_ref().unwrap().clone(); (__f)(local { x: Rc::new(RefCell::new(Some(3))), ..Default::default() }, local { x: Rc::new(RefCell::new(Some(1))), ..Default::default() }) }));
    let mut g = Rc::new(RefCell::new(Some(Rc::new(move |l: local| -> local {
        { let __target = l.x.clone(); let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
        l
    }) as Rc<dyn Fn(local) -> local>)));
    let mut v = Rc::new(RefCell::new(Some(local { x: Rc::new(RefCell::new(Some(5))), ..Default::default() })));
    println!("{} {} {}", format!("{}", { let __f: Rc<dyn Fn(local) -> local> = g.borrow().as_ref().unwrap().clone(); (__f)((*v.borrow().as_ref().unwrap()).__go_value_clone()) }), format!("{}", (*v.borrow().as_ref().unwrap())), format!("{}", (*{ let __f: Rc<dyn Fn(local) -> local> = g.borrow().as_ref().unwrap().clone(); (__f)({ let __f: Rc<dyn Fn(local) -> local> = g.borrow().as_ref().unwrap().clone(); (__f)((*v.borrow().as_ref().unwrap()).__go_value_clone()) }) }.x.borrow().as_ref().unwrap())));
    let mut w = Rc::new(RefCell::new(Some({ let __f: Rc<dyn Fn(local) -> local> = g.borrow().as_ref().unwrap().clone(); (__f)((*v.borrow().as_ref().unwrap()).__go_value_clone()) })));
    { let __target = (*w.borrow().as_ref().unwrap()).x.clone(); let __rhs = 10; let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() * __rhs); };
    println!("{} {}", format!("{}", (*w.borrow().as_ref().unwrap())), format!("{}", (*v.borrow().as_ref().unwrap())));
    let mut ls = Rc::new(RefCell::new(Some(vec![local { x: Rc::new(RefCell::new(Some(2))), ..Default::default() }, local { x: Rc::new(RefCell::new(Some(3))), ..Default::default() }, local { x: Rc::new(RefCell::new(Some(1))), ..Default::default() }])));
    { let __cmp_holder = Rc::new(RefCell::new(Some(Rc::new(move |a: local, b: local| -> i64 {
        cmp::compare::<i64>({ let __selector_holder = a.x.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __selector_holder = b.x.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })
    }) as Rc<dyn Fn(local, local) -> i64>))); let mut __sort_guard = ls.borrow_mut(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = { let mut __cmp_guard = __cmp_holder.borrow_mut(); let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone()) }; let __ord = __cmp.cmp(&0); __ord }); } };
    println!("{}", format!("{}", format_slice(&ls)));
    { let __cmp_holder = Rc::new(RefCell::new(Some(Rc::new(move |a: local, b: local| -> i64 {
        return (*b.x.borrow().as_ref().unwrap()) - (*a.x.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn(local, local) -> i64>))); let mut __sort_guard = ls.borrow_mut(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = { let mut __cmp_guard = __cmp_holder.borrow_mut(); let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone()) }; let __ord = __cmp.cmp(&0); __ord }); } };
    println!("{}", format!("{}", format_slice(&ls)));
    { let __cmp_holder = Rc::new(RefCell::new(Some(Rc::new(move |a: local, b: local| -> i64 {
        { let __target = a.x.clone(); let __rhs = 100; let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() * __rhs); };
        return (*a.x.borrow().as_ref().unwrap()) - (*b.x.borrow().as_ref().unwrap()) * 100 as i64;
    }) as Rc<dyn Fn(local, local) -> i64>))); let mut __sort_guard = ls.borrow_mut(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = { let mut __cmp_guard = __cmp_holder.borrow_mut(); let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone()) }; let __ord = __cmp.cmp(&0); __ord }); } };
    println!("{}", format!("{}", format_slice(&ls)));
    type pair = AnonymousStruct2;
    let mut ps = Rc::new(RefCell::new(Some(vec![pair { name: Rc::new(RefCell::new(Some("b".to_string()))), n: Rc::new(RefCell::new(Some(2))), ..Default::default() }, pair { name: Rc::new(RefCell::new(Some("a".to_string()))), n: Rc::new(RefCell::new(Some(1))), ..Default::default() }])));
    { let __cmp_holder = Rc::new(RefCell::new(Some(Rc::new(move |a: pair, b: pair| -> i64 {
        return (*a.n.borrow().as_ref().unwrap()) - (*b.n.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn(pair, pair) -> i64>))); let mut __sort_guard = ps.borrow_mut(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.sort_by(|__a, __b| { let __cmp = { let mut __cmp_guard = __cmp_holder.borrow_mut(); let __cmp_fn = __cmp_guard.as_mut().unwrap(); (*__cmp_fn)(__a.__go_value_clone(), __b.__go_value_clone()) }; let __ord = __cmp.cmp(&0); __ord }); } };
    let ps_closure_clone = ps.clone(); let mut first: Rc<RefCell<Option<pair>>> = Rc::new(RefCell::new(Some({ let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || -> pair {
        return (*ps_closure_clone.borrow().as_ref().unwrap())[(0) as usize].clone();
    }) as Rc<dyn Fn() -> pair>))); let __f: Rc<dyn Fn() -> pair> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() })));
    let mut zero: Rc<RefCell<Option<pair>>> = Rc::new(RefCell::new(Some(Default::default())));
    { let new_val = 9; *(*zero.borrow().as_ref().unwrap()).n.borrow_mut() = Some(new_val); };
    println!("{} {} {}", format!("{}", format_slice(&ps)), format!("{}", (*first.borrow().as_ref().unwrap())), format!("{}", (*zero.borrow().as_ref().unwrap())));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub x: Rc<RefCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub name: Rc<RefCell<Option<String>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            name: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
