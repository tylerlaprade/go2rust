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

pub fn local__string(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    { let __owned = v.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

pub fn local__int(v: Rc<RefCell<Option<i64>>>) -> i64 {
    (*v.borrow().as_ref().unwrap())
}

fn main() {
    go_install_panic_exit();
    ::example_com_genericcallresultsprint_dep::__go_init_all();

    println!("{} {}", format!("{}", (*__dep__pick__string(Rc::new(RefCell::new(Some("qualified".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*__dep__pick__string(Rc::new(RefCell::new(Some("inferred".to_string())))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*local__string(Rc::new(RefCell::new(Some("local".to_string())))).borrow().as_ref().unwrap())), format!("{}", local__int(Rc::new(RefCell::new(Some(3))))));
    println!("{} {}", format!("{}", (*__dep__join__string__int(Rc::new(RefCell::new(Some("a".to_string()))), Rc::new(RefCell::new(Some(12))), Rc::new(RefCell::new(Some("-".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*__dep__join__string__string(Rc::new(RefCell::new(Some("b".to_string()))), Rc::new(RefCell::new(Some("c".to_string()))), Rc::new(RefCell::new(Some("+".to_string())))).borrow().as_ref().unwrap())));
    print!("{}|{}\n", (*__dep__pick__string(Rc::new(RefCell::new(Some("formatted".to_string())))).borrow().as_ref().unwrap()), (*__dep__join__int__int(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(2))), Rc::new(RefCell::new(Some(":".to_string())))).borrow().as_ref().unwrap()));
}

pub fn __dep__pick__string(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    { let __owned = v.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

pub fn __dep__join__string__int(a: Rc<RefCell<Option<String>>>, b: Rc<RefCell<Option<i64>>>, sep: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*sep.borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s
    })))
}

pub fn __dep__join__string__string(a: Rc<RefCell<Option<String>>>, b: Rc<RefCell<Option<String>>>, sep: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*sep.borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s
    })))
}

pub fn __dep__join__int__int(a: Rc<RefCell<Option<i64>>>, b: Rc<RefCell<Option<i64>>>, sep: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*sep.borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", (*__dep_to_string(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any>; __arg_value })))).borrow().as_ref().unwrap())));
        __s
    })))
}

pub fn __dep_to_string(v: Rc<RefCell<Option<Box<dyn Any>>>>) -> Rc<RefCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.borrow();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Rc::new(RefCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return { let __owned = x.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let mut x = Rc::new(RefCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        if (*x.borrow().as_ref().unwrap()) == 0 {
        return Rc::new(RefCell::new(Some("0".to_string())));
    };
        let mut digits = Rc::new(RefCell::new(Some("".to_string())));;
        while (*x.borrow().as_ref().unwrap()) > 0 {
        { let new_val = format!("{}{}", (*Rc::new(RefCell::new(Some({ let __code = (((48i64 + (*x.borrow().as_ref().unwrap()) % 10)) as i32) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).borrow().as_ref().unwrap()), (*digits.borrow().as_ref().unwrap())); *digits.borrow_mut() = Some(new_val); };
        { let __rhs = 10; let mut guard = x.borrow_mut(); *guard = Some(guard.as_ref().unwrap() / __rhs); };
    };
        return { let __owned = digits.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };;
    }
    }
    Rc::new(RefCell::new(Some("?".to_string())))
}