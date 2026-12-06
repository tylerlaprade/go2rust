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

fn main() {
    go_install_panic_exit();
    ::example_com_embedtwoasserted_inv::__go_init_all();
    ::example_com_embedtwoasserted_shapes::__go_init_all();

    let mut items = Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(Box::new(example_com_embedtwoasserted_shapes::r#mod::Box_ { label: Rc::new(RefCell::new(Some("small".to_string()))), width: Rc::new(RefCell::new(Some(2))), cost: Rc::new(RefCell::new(Some(5))), ..Default::default() }) as Box<dyn example_com_embedtwoasserted_shapes::r#mod::Item>))), Rc::new(RefCell::new(Some(Box::new(example_com_embedtwoasserted_shapes::r#mod::Bag { label: Rc::new(RefCell::new(Some("tote".to_string()))), ..Default::default() }) as Box<dyn example_com_embedtwoasserted_shapes::r#mod::Item>))), Rc::new(RefCell::new(Some(Box::new(example_com_embedtwoasserted_shapes::r#mod::Box_ { label: Rc::new(RefCell::new(Some("large".to_string()))), width: Rc::new(RefCell::new(Some(4))), cost: Rc::new(RefCell::new(Some(12))), ..Default::default() }) as Box<dyn example_com_embedtwoasserted_shapes::r#mod::Item>)))])));
    println!("{} {}", format!("{}", "total:".to_string()), format!("{}", example_com_embedtwoasserted_inv::total(items.clone())));
    { let __range_holder = items.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for it in __range_values.iter() {
        println!("{}", format!("{}", (*example_com_embedtwoasserted_inv::kind(it.clone()).borrow().as_ref().unwrap())));
    } }
}