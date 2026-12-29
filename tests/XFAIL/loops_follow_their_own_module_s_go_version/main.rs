#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::rc::{Rc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

pub fn show(what: Rc<RefCell<Option<String>>>, read: Rc<RefCell<Option<Vec<Rc<RefCell<Option<Rc<dyn Fn() -> i64>>>>>>>>) {
    let mut read = Rc::new(RefCell::new((*read.borrow()).clone()));
    print!("{}{}", format!("{}", { let __v = (*what.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ":".to_string()));
    { let __range_holder = read.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for f in __range_values.iter().cloned() {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __f: Rc<dyn Fn() -> i64> = f.borrow().as_ref().unwrap().clone(); (__f)() }));
    } }
    println!();
}

pub fn clauses() -> Rc<RefCell<Option<Vec<Rc<RefCell<Option<Rc<dyn Fn() -> i64>>>>>>>> {
    let mut read: Rc<RefCell<Option<Vec<Rc<RefCell<Option<Rc<dyn Fn() -> i64>>>>>>>> = Rc::new(RefCell::new(None));

    let mut i = Rc::new(RefCell::new(Some(0i64)));
    while (*i.borrow().as_ref().unwrap()) < 3 {
        let i_closure_clone = Rc::new(RefCell::new((*i.borrow()).clone())); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = read.clone(); let __append_value = Rc::new(RefCell::new(Some(Rc::new(move || -> i64 {
        return (*i_closure_clone.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn() -> i64>))); let mut __appended: Vec<Rc<RefCell<Option<Rc<dyn Fn() -> i64>>>>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *read.borrow_mut() = __slice_header; };
        { let mut guard = i.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return read.clone();
}

fn main() {
    go_install_panic_exit();
    ::example_com_older::__go_init_all();
    ::example_com_unversioned::__go_init_all();

    show(Rc::new(RefCell::new(Some("this module".to_string()))), clauses());
    show(Rc::new(RefCell::new(Some("go 1.21".to_string()))), example_com_older::clauses());
    show(Rc::new(RefCell::new(Some("go 1.21, range".to_string()))), example_com_older::range());
    show(Rc::new(RefCell::new(Some("go 1.21, a file for 1.22".to_string()))), example_com_older::newer());
    show(Rc::new(RefCell::new(Some("no go line".to_string()))), example_com_unversioned::clauses());
    show(Rc::new(RefCell::new(Some("no go line, range".to_string()))), example_com_unversioned::range());
}