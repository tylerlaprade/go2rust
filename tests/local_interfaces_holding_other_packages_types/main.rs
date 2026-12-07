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

fn go_any_try_clone(value: &dyn Any) -> Option<Box<dyn Any>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<example_com_localifaces_shapes::r#mod::Square>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    go_clone_registered_any(value)
}

fn go_any_clone(value: &dyn Any) -> Box<dyn Any> {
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

pub trait shape: std::fmt::Display + Any {
    fn __go_clone_box_shape(&self) -> Box<dyn shape>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shape(&self, other: &dyn shape) -> bool;
    fn area(&self) -> f64;
    fn label(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn shape> {
    fn clone(&self) -> Self {
        shape::__go_clone_box_shape(self.as_ref())
    }
}

pub trait grower: std::fmt::Display + Any {
    fn __go_clone_box_grower(&self) -> Box<dyn grower>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_grower(&self, other: &dyn grower) -> bool;
    fn grow(&mut self);
}

impl Clone for Box<dyn grower> {
    fn clone(&self) -> Self {
        grower::__go_clone_box_grower(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct holder {
    pub main: Rc<RefCell<Option<Box<dyn shape>>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.main.clone();
        Self {
            main: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.main.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl grower for example_com_localifaces_shapes::r#mod::CirclePtr {
    fn grow(&mut self) {
        {
            let __recv_ptr: *mut example_com_localifaces_shapes::r#mod::Circle = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_localifaces_shapes::r#mod::Circle };
            let __recv = unsafe { &mut *__recv_ptr };
            example_com_localifaces_shapes::r#mod::Circle::grow(__recv)
        }
    }
    fn __go_clone_box_grower(&self) -> Box<dyn grower> {
        Box::new(self.clone()) as Box<dyn grower>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_grower(&self, other: &dyn grower) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifaces_shapes::r#mod::CirclePtr>() {
            false
        } else {
            false
        }
    }
}

impl shape for example_com_localifaces_shapes::r#mod::CirclePtr {
    fn area(&self) -> f64 {
        {
            let __recv_ptr: *const example_com_localifaces_shapes::r#mod::Circle = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_localifaces_shapes::r#mod::Circle };
            let __recv = unsafe { &*__recv_ptr };
            example_com_localifaces_shapes::r#mod::Circle::area(__recv)
        }
    }
    fn label(&self) -> Rc<RefCell<Option<String>>> {
        {
            let __recv_ptr: *const example_com_localifaces_shapes::r#mod::Circle = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_localifaces_shapes::r#mod::Circle };
            let __recv = unsafe { &*__recv_ptr };
            example_com_localifaces_shapes::r#mod::Circle::label(__recv)
        }
    }
    fn __go_clone_box_shape(&self) -> Box<dyn shape> {
        Box::new(self.clone()) as Box<dyn shape>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &dyn shape) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifaces_shapes::r#mod::CirclePtr>() {
            false
        } else {
            false
        }
    }
}

impl shape for example_com_localifaces_shapes::r#mod::Square {
    fn area(&self) -> f64 {
        <example_com_localifaces_shapes::r#mod::Square>::area(self)
    }
    fn label(&self) -> Rc<RefCell<Option<String>>> {
        <example_com_localifaces_shapes::r#mod::Square>::label(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn shape> {
        Box::new(self.clone()) as Box<dyn shape>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &dyn shape) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifaces_shapes::r#mod::Square>() {
            false
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_localifaces_shapes::__go_init_all();

    let mut s: Rc<RefCell<Option<Box<dyn shape>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::Square { side: Rc::new(RefCell::new(Some(2.0))), ..Default::default() }) as Box<dyn shape>)));
    println!("{} {}", format!("{}", (*{ let __recv = (*s.borrow().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.borrow().as_ref().unwrap())), { let __text = go_float_string(({ let __recv = (*s.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }) as f64, false); __text });
    let mut c = Rc::new(RefCell::new(Some(example_com_localifaces_shapes::r#mod::Circle { r: Rc::new(RefCell::new(Some(1.0))), ..Default::default() })));
    let mut g: Rc<RefCell<Option<Box<dyn grower>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::CirclePtr(c.clone())) as Box<dyn grower>)));
    { let __recv = g.clone(); let __recv_ptr: *mut Box<dyn grower> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn grower> }; let __result = unsafe { &mut *__recv_ptr }.grow(); __result };
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::CirclePtr(c.clone())) as Box<dyn shape>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *s.borrow_mut() = __iface_value; };
    println!("{} {}", format!("{}", (*{ let __recv = (*s.borrow().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.borrow().as_ref().unwrap())), { let __text = go_float_string(({ let __recv = (*s.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }) as f64, false); __text });
    let mut h: Rc<RefCell<Option<holder>>> = Rc::new(RefCell::new(Some(Default::default())));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::Square { side: Rc::new(RefCell::new(Some(3.0))), ..Default::default() }) as Box<dyn shape>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *(*h.borrow_mut().as_mut().unwrap()).main.borrow_mut() = __iface_value; };
    let mut all: Rc<RefCell<Option<Vec<Rc<RefCell<Option<Box<dyn shape>>>>>>>> = Rc::new(RefCell::new(Some(vec![Default::default(); (2) as usize])));
    { let __idx = (0) as usize; let __rhs = { let __iface_value = (*h.borrow().as_ref().unwrap()).main.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }; (*all.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (1) as usize; let __rhs = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::CirclePtr(Rc::new(RefCell::new(Some(example_com_localifaces_shapes::r#mod::Circle { r: Rc::new(RefCell::new(Some(2.0))), ..Default::default() }))).clone())) as Box<dyn shape>))); (*all.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    let mut byName = Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<Box<dyn shape>>>>>::from([]))));
    { let __map_key = "sq".to_string(); let __map_value = Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::Square { side: Rc::new(RefCell::new(Some(1.0))), ..Default::default() }) as Box<dyn shape>))); (*byName.borrow_mut().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    let mut total = Rc::new(RefCell::new(Some(0.0)));
    { let __range_holder = all.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        { let __rhs = { let __recv = (*x.borrow().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; let mut guard = total.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    println!("{} {} {}", { let __text = go_float_string(({ let __v = (*total.borrow().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", (*{ let __recv = { let __map_holder = byName.clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&"sq".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }; let mut __recv = (*__recv.borrow().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.borrow().as_ref().unwrap())), format!("{}", ({ let __len = (*byName.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    {
        let (_, mut ok) = ({
        let val = Rc::new(RefCell::new(Some({ go_register_any_runtime_type::<example_com_localifaces_shapes::r#mod::Square>("shapes.Square", |__value| { let __typed = __value.downcast_ref::<example_com_localifaces_shapes::r#mod::Square>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_localifaces_shapes::r#mod::Square>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_com_localifaces_shapes::r#mod::Square>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_com_localifaces_shapes::r#mod::Square>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(example_com_localifaces_shapes::r#mod::Square { ..Default::default() }) as Box<dyn Any> }))).clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<example_com_localifaces_shapes::r#mod::CirclePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn grower>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<example_com_localifaces_shapes::r#mod::Circle>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(example_com_localifaces_shapes::r#mod::CirclePtr(typed_val.clone())) as Box<dyn grower>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn grower>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn grower>>)), false)
        }
    });;
        if !ok {
            println!("{}", format!("{}", "square cannot grow".to_string()));;
        }
    }
}

impl GoValueClone for holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
