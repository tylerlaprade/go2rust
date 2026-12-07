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

pub fn matches_current(value: Rc<RefCell<Option<Box<dyn example_com_importedpointer_dep::r#mod::Reader>>>>) -> bool {
    { let __left_value = { let __holder = value.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn example_com_importedpointer_dep::r#mod::Reader> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_wrapper = example_com_importedpointer_dep::r#mod::NodePtr({ let __arg_holder = example_com_importedpointer_dep::Current.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }); let __right_opt: Option<&dyn example_com_importedpointer_dep::r#mod::Reader> = Some(&__right_wrapper as &dyn example_com_importedpointer_dep::r#mod::Reader); let __eq = match (__left_opt, __right_opt) { (Some(__left), Some(__right)) => __left.__go_eq_reader(__right), _ => false }; __eq }
}

fn main() {
    go_install_panic_exit();
    ::example_com_importedpointer_dep::__go_init_all();

    let mut original = { let __global_ptr = (*example_com_importedpointer_dep::Current.borrow().as_ref().unwrap()).clone(); __global_ptr };
    let mut view = example_com_importedpointer_dep::view();
    { let __go_print_arg_1 = matches_current(view.clone()); let __go_print_value = println!("{} {}", format!("{}", { let __left = original.clone(); let __right = { let __global_ptr = (*example_com_importedpointer_dep::Current.borrow().as_ref().unwrap()).clone(); __global_ptr }; let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right) || { let __left_id = __left.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.value) as *const () as usize); let __right_id = __right.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.value) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }), format!("{}", __go_print_arg_1)); __go_print_value };
    *example_com_importedpointer_dep::Current.borrow_mut() = Some(Rc::new(RefCell::new(None)));
    let mut cleared = example_com_importedpointer_dep::get();
    println!("{} {} {}", format!("{}", { let __slot_guard = example_com_importedpointer_dep::Current.borrow(); let __not_nil = __slot_guard.as_ref().map(|__ptr| (*__ptr.borrow()).is_some()).unwrap_or(false); !__not_nil }), format!("{}", { let __nil_result = (*cleared.borrow()).is_none(); __nil_result }), format!("{}", (*(*original.borrow().as_ref().unwrap()).value.borrow().as_ref().unwrap())));
    let mut other = { let __global_ptr = (*example_com_importedpointer_dep::Other.borrow().as_ref().unwrap()).clone(); __global_ptr };
    let mut count = Rc::new(RefCell::new(Some(0i64)));
    {
        let __tmp_0 = (None);
        let __tmp_1 = 1;
        *example_com_importedpointer_dep::Other.borrow_mut() = __tmp_0;
        *count.borrow_mut() = Some(__tmp_1);
    };
    println!("{} {} {}", format!("{}", { let __slot_guard = example_com_importedpointer_dep::Other.borrow(); let __not_nil = __slot_guard.as_ref().map(|__ptr| (*__ptr.borrow()).is_some()).unwrap_or(false); !__not_nil }), format!("{}", (*(*other.borrow().as_ref().unwrap()).value.borrow().as_ref().unwrap())), format!("{}", { let __v = (*count.borrow().as_ref().unwrap()).clone(); __v }));
}