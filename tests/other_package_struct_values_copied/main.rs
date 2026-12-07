#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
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

#[derive(Debug, Clone)]
pub struct Sq {
    pub s: Rc<RefCell<Option<f64>>>,
}

impl Sq {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}


impl Default for Sq {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0.0)));
        Self {
            s: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Sq {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.s.borrow().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Sq {
    pub fn area(&self) -> f64 {
        return (*self.s.borrow().as_ref().unwrap()) * (*self.s.borrow().as_ref().unwrap());
    }
}

impl example_com_otherpkgstructs_geo::Shape for Sq {
    fn area(&self) -> f64 {
        return (*self.s.borrow().as_ref().unwrap()) * (*self.s.borrow().as_ref().unwrap());
    }
    fn __go_clone_box_shape(&self) -> Box<dyn example_com_otherpkgstructs_geo::Shape> {
        Box::new(self.clone()) as Box<dyn example_com_otherpkgstructs_geo::Shape>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &dyn example_com_otherpkgstructs_geo::Shape) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Sq>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct SqPtr(pub Rc<RefCell<Option<Sq>>>);

impl std::fmt::Display for SqPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl example_com_otherpkgstructs_geo::Shape for SqPtr {
    fn area(&self) -> f64 {
        let __recv_ptr: *const Sq = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const Sq };
        let __recv = unsafe { &*__recv_ptr };
        Sq::area(__recv)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn example_com_otherpkgstructs_geo::Shape> {
        Box::new(self.clone()) as Box<dyn example_com_otherpkgstructs_geo::Shape>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_shape(&self, other: &dyn example_com_otherpkgstructs_geo::Shape) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<SqPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_otherpkgstructs_geo::__go_init_all();

    let mut r = Rc::new(RefCell::new(Some(example_com_otherpkgstructs_geo::r#mod::Rect { w: Rc::new(RefCell::new(Some(3.0))), h: Rc::new(RefCell::new(Some(5.0))), tags: Rc::new(RefCell::new(Some(vec!["a".to_string()]))), ..Default::default() })));
    let mut r2 = { let __owned = r.borrow().as_ref().unwrap().__go_value_clone(); Rc::new(RefCell::new(Some(__owned))) };
    { let new_val = 9.0; *(*r2.borrow().as_ref().unwrap()).w.borrow_mut() = Some(new_val); };
    { let __idx = (0) as usize; let __rhs = "shared".to_string(); (*(*r2.borrow().as_ref().unwrap()).tags.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __recv = r.clone(); let __recv_ptr: *mut example_com_otherpkgstructs_geo::r#mod::Rect = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_otherpkgstructs_geo::r#mod::Rect }; let __result = unsafe { &mut *__recv_ptr }.scale(Rc::new(RefCell::new(Some(2.0)))); __result };
    example_com_otherpkgstructs_geo::grow(r.clone());
    let mut p = r.clone();
    { let new_val = 1.0; *(*p.borrow().as_ref().unwrap()).h.borrow_mut() = Some(new_val); };
    let r_closure_clone = r.clone(); let mut f = Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __target = (*r_closure_clone.borrow().as_ref().unwrap()).w.clone(); let __rhs = 100.0; let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Rc<dyn Fn() -> ()>)));
    { let __f: Rc<dyn Fn() -> ()> = f.borrow().as_ref().unwrap().clone(); (__f)() };
    let mut s: Rc<RefCell<Option<Box<dyn example_com_otherpkgstructs_geo::r#mod::Shape>>>> = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_com_otherpkgstructs_geo::r#mod::Shape>)));
    let mut shapes = Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_com_otherpkgstructs_geo::r#mod::Shape>))), Rc::new(RefCell::new(Some(Box::new(Sq { s: Rc::new(RefCell::new(Some(2.0))), ..Default::default() }) as Box<dyn example_com_otherpkgstructs_geo::r#mod::Shape>))), Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = r2.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_com_otherpkgstructs_geo::r#mod::Shape>)))])));
    { let new_val = 0.0; *(*r.borrow().as_ref().unwrap()).w.borrow_mut() = Some(new_val); };
    let mut arr = Rc::new(RefCell::new(Some([(*r.borrow().as_ref().unwrap()).__go_value_clone(), (*r2.borrow().as_ref().unwrap()).__go_value_clone()])));
    { let new_val = 42.0; *(*arr.borrow().as_ref().unwrap())[(0) as usize].clone().w.borrow_mut() = Some(new_val); };
    { let __go_print_arg_1 = { let __recv = (*s.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let __go_print_arg_2 = { let __recv = (*shapes.borrow().as_ref().unwrap())[(0) as usize].clone(); let mut __recv = (*__recv.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let __go_print_arg_3 = { let __recv = (*shapes.borrow().as_ref().unwrap())[(2) as usize].clone(); let mut __recv = (*__recv.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let __go_print_arg_4 = { let __recv = r.clone(); let __recv_ptr: *const example_com_otherpkgstructs_geo::r#mod::Rect = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_otherpkgstructs_geo::r#mod::Rect }; let __result = unsafe { &*__recv_ptr }.area(); __result }; let __go_print_value = println!("{} {} {} {} {} {} {} {} {}", { let __text = go_float_string(((*(*r.borrow().as_ref().unwrap()).w.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*(*r.borrow().as_ref().unwrap()).h.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*(*r2.borrow().as_ref().unwrap()).w.borrow().as_ref().unwrap())) as f64, false); __text }, format!("{}", { let __slice_field = (*r.borrow().as_ref().unwrap()).tags.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*r.borrow().as_ref().unwrap()).tags.borrow().as_ref().unwrap()).clone())) } }), { let __text = go_float_string((__go_print_arg_1) as f64, false); __text }, { let __text = go_float_string((__go_print_arg_2) as f64, false); __text }, { let __text = go_float_string((__go_print_arg_3) as f64, false); __text }, { let __text = go_float_string(((*(*arr.borrow().as_ref().unwrap())[(0) as usize].clone().w.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string((__go_print_arg_4) as f64, false); __text }); __go_print_value };
    let mut rs = Rc::new(RefCell::new(Some(vec![(*r.borrow().as_ref().unwrap()).__go_value_clone()])));
    { let __elem_slice = rs.clone(); let __elem_index = (0) as usize; let mut __elem_view = (*__elem_slice.borrow()).clone().unwrap_or_default(); let __result = __elem_view[__elem_index].scale(Rc::new(RefCell::new(Some(3.0)))); __result };
    let mut m = Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<example_com_otherpkgstructs_geo::r#mod::Rect>>>>::from([("k".to_string(), Rc::new(RefCell::new(Some((*r2.borrow().as_ref().unwrap()).__go_value_clone()))))]))));
    { let __go_print_arg_5 = { let __map_holder = m.clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&"k".to_string())).map(|__v| __v.borrow().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) }.area(); let __go_print_arg_6 = Rc::new(RefCell::new(Some(({ let __len = (*shapes.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); let __go_print_value = println!("{} {} {} {}", { let __text = go_float_string(((*(*rs.borrow().as_ref().unwrap())[(0) as usize].clone().w.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*(*r.borrow().as_ref().unwrap()).w.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string((__go_print_arg_5) as f64, false); __text }, format!("{}", { let __v = (*__go_print_arg_6.borrow().as_ref().unwrap()).clone(); __v })); __go_print_value };
}

impl GoValueClone for Sq {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
