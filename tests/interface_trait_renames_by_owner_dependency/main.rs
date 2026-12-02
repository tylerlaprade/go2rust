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

pub trait Display_: std::fmt::Display + Any {
    fn __go_clone_box_display(&self) -> Box<dyn Display_>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_display(&self, other: &dyn Display_) -> bool;
    fn paint(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn Display_> {
    fn clone(&self) -> Self {
        Display_::__go_clone_box_display(self.as_ref())
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct item {
}

impl item {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


impl item {
    pub fn show(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("show".to_string())))
    }

    pub fn render(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("render".to_string())))
    }

    pub fn paint(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("paint".to_string())))
    }
}

impl Display_ for item {
    fn paint(&self) -> Rc<RefCell<Option<String>>> {
        item::paint(self)
    }
    fn __go_clone_box_display(&self) -> Box<dyn Display_> {
        Box::new(self.clone()) as Box<dyn Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_display(&self, other: &dyn Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<item>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct itemPtr(pub Rc<RefCell<Option<item>>>);

impl std::fmt::Display for itemPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Display_ for itemPtr {
    fn paint(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const item = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const item };
        let __recv = unsafe { &*__recv_ptr };
        item::paint(__recv)
    }
    fn __go_clone_box_display(&self) -> Box<dyn Display_> {
        Box::new(self.clone()) as Box<dyn Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_display(&self, other: &dyn Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<itemPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_com_traitowner_dep::Display_ for item {
    fn show(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("show".to_string())))
    }
    fn __go_clone_box_display_(&self) -> Box<dyn example_com_traitowner_dep::Display_> {
        Box::new(self.clone()) as Box<dyn example_com_traitowner_dep::Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_display_(&self, other: &dyn example_com_traitowner_dep::Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<item>() {
            self == __other
        } else {
            false
        }
    }
}

impl example_com_traitowner_dep::Display__ for item {
    fn render(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("render".to_string())))
    }
    fn __go_clone_box_display(&self) -> Box<dyn example_com_traitowner_dep::Display__> {
        Box::new(self.clone()) as Box<dyn example_com_traitowner_dep::Display__>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_display(&self, other: &dyn example_com_traitowner_dep::Display__) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<item>() {
            self == __other
        } else {
            false
        }
    }
}

impl example_com_traitowner_dep::Display_ for itemPtr {
    fn show(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const item = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const item };
        let __recv = unsafe { &*__recv_ptr };
        item::show(__recv)
    }
    fn __go_clone_box_display_(&self) -> Box<dyn example_com_traitowner_dep::Display_> {
        Box::new(self.clone()) as Box<dyn example_com_traitowner_dep::Display_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_display_(&self, other: &dyn example_com_traitowner_dep::Display_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<itemPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_com_traitowner_dep::Display__ for itemPtr {
    fn render(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const item = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const item };
        let __recv = unsafe { &*__recv_ptr };
        item::render(__recv)
    }
    fn __go_clone_box_display(&self) -> Box<dyn example_com_traitowner_dep::Display__> {
        Box::new(self.clone()) as Box<dyn example_com_traitowner_dep::Display__>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_display(&self, other: &dyn example_com_traitowner_dep::Display__) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<itemPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_traitowner_dep::__go_init_all();

    let mut d: Rc<RefCell<Option<Box<dyn example_com_traitowner_dep::r#mod::Display_>>>> = Rc::new(RefCell::new(Some(Box::new(item {  }) as Box<dyn example_com_traitowner_dep::r#mod::Display_>)));
    let mut o: Rc<RefCell<Option<Box<dyn example_com_traitowner_dep::r#mod::Display__>>>> = Rc::new(RefCell::new(Some(Box::new(item {  }) as Box<dyn example_com_traitowner_dep::r#mod::Display__>)));
    let mut mine: Rc<RefCell<Option<Box<dyn Display_>>>> = Rc::new(RefCell::new(Some(Box::new(item {  }) as Box<dyn Display_>)));
    println!("{} {} {}", format!("{}", (*example_com_traitowner_dep::r#use(d.clone()).borrow().as_ref().unwrap())), format!("{}", (*example_com_traitowner_dep::use_other(o.clone()).borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*mine.borrow().as_ref().unwrap()).__go_clone_box_display(); let __result = __recv.paint(); __result }.borrow().as_ref().unwrap())));
}

impl GoValueClone for item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
