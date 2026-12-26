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

pub trait named: std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn named>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_named(&self, other: &dyn named) -> bool;
    fn name(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn named> {
    fn clone(&self) -> Self {
        named::__go_clone_box_named(self.as_ref())
    }
}

fn main() {
    go_install_panic_exit();
    ::example_aliases::__go_init_all();
    ::example_files::__go_init_all();
    ::example_hidden::__go_init_all();
    ::example_pointers::__go_init_all();
    ::example_receivers::__go_init_all();

    let mut f = Rc::new(RefCell::new(Some(AnonymousStruct1 { ..AnonymousStruct1::default() })));
    let mut n: Rc<RefCell<Option<Box<dyn named>>>> = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = f.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn named>)));
    println!("{} {} {}", format!("{}", "a method one system adds:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*f.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*f.borrow().as_ref().unwrap()).outer.clone(); let __recv_ptr: *const example_files::r#mod::Outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_files::r#mod::Outer }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new((*f.clone().borrow().as_ref().unwrap()).clone()) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "through a pointer:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*f.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*f.borrow().as_ref().unwrap()).outer.clone(); let __recv_ptr: *const example_files::r#mod::Outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_files::r#mod::Outer }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
    let mut r = Rc::new(RefCell::new(Some(AnonymousStruct2 { account: Rc::new(RefCell::new(Some(example_receivers::r#mod::Account { owner: Rc::new(RefCell::new(Some("Alice".to_string()))), ..Default::default() }))).clone() })));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "a receiver that differs:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*r.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new((*r.clone().borrow().as_ref().unwrap()).clone()) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "through a pointer:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*r.borrow().as_ref().unwrap()).account.clone(); let __recv_ptr: *const example_receivers::r#mod::Account = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_receivers::r#mod::Account }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
    let mut h = Rc::new(RefCell::new(Some(AnonymousStruct3 { outer: example_hidden::new(Rc::new(RefCell::new(Some("Bob".to_string())))) })));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = h.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "a method one system promotes:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*h.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new((*h.clone().borrow().as_ref().unwrap()).clone()) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "through a pointer:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*h.borrow().as_ref().unwrap()).outer.clone(); let __recv_ptr: *const example_hidden::r#mod::Outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_hidden::r#mod::Outer }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
    let mut p = Rc::new(RefCell::new(Some(AnonymousStruct4 { outer: example_pointers::new(Rc::new(RefCell::new(Some("Carol".to_string())))) })));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "a field that is a pointer on one system:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*p.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new((*p.clone().borrow().as_ref().unwrap()).clone()) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "through a pointer:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*p.borrow().as_ref().unwrap()).outer.clone(); let __recv_ptr: *const example_pointers::pointers_linux::Outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_pointers::pointers_linux::Outer }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
    let mut a = Rc::new(RefCell::new(Some(AnonymousStruct5 { outer: example_aliases::new(Rc::new(RefCell::new(Some("Dave".to_string())))) })));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "a field with another name on one system:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*(*a.borrow().as_ref().unwrap()).name().borrow().as_ref().unwrap()).clone()));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new((*a.clone().borrow().as_ref().unwrap()).clone()) as Box<dyn named>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *n.borrow_mut() = __iface_value; };
    println!("{} {} {}", format!("{}", "through a pointer:".to_string()), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*n.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap()).clone() == (*{ let __recv = (*a.borrow().as_ref().unwrap()).outer.clone(); let __recv_ptr: *const example_aliases::aliases_linux::Outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_aliases::aliases_linux::Outer }; let __result = unsafe { &*__recv_ptr }.name(); __result }.borrow().as_ref().unwrap()).clone()));
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub outer: Rc<RefCell<Option<example_files::r#mod::Outer>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.outer.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            outer: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn name(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.outer.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.name()
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        Self {
            outer: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.outer.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct2 {
    pub account: Rc<RefCell<Option<example_receivers::r#mod::Account>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.account.clone();
        Self {
            account: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct2 {
    pub fn name(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.account.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.name()
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.account.borrow(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct3 {
    pub outer: Rc<RefCell<Option<example_hidden::r#mod::Outer>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.outer.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            outer: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct3 {
    pub fn name(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.outer.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.name()
    }
}


impl Default for AnonymousStruct3 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        Self {
            outer: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.outer.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct4 {
    pub outer: Rc<RefCell<Option<example_pointers::pointers_linux::Outer>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.outer.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            outer: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct4 {
    pub fn name(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.outer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.name()
    }
}


impl Default for AnonymousStruct4 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        Self {
            outer: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.outer.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct5 {
    pub outer: Rc<RefCell<Option<example_aliases::aliases_linux::Outer>>>,
}
impl AnonymousStruct5 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.outer.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            outer: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct5 {
    pub fn name(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.outer.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.name()
    }
}


impl Default for AnonymousStruct5 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        Self {
            outer: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.outer.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
