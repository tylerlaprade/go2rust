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


/// The Go func value a func-typed expression holds, or None for a nil func.
/// A copy of a func value is a clone of the same closure.
trait GoFuncValue {
    type Func: ?Sized;
    fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>>;
}

macro_rules! impl_go_func_value {
    ($(($($arg:ident),*)),* $(,)?) => { $(
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::rc::Rc<dyn Fn($($arg),*) -> R> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { Some(self.clone()) }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for Option<std::rc::Rc<dyn Fn($($arg),*) -> R>> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { self.clone() }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn($($arg),*) -> R>>>> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { self.borrow().clone() }
        }
    )* };
}
impl_go_func_value!((), (A0), (A0, A1), (A0, A1, A2), (A0, A1, A2, A3), (A0, A1, A2, A3, A4), (A0, A1, A2, A3, A4, A5), (A0, A1, A2, A3, A4, A5, A6), (A0, A1, A2, A3, A4, A5, A6, A7), (A0, A1, A2, A3, A4, A5, A6, A7, A8), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11));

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
    ::example_com_funcops_lib::__go_init_all();
    ::example_com_funcops_ops::__go_init_all();

    let mut double = Rc::new(RefCell::new(Some(Rc::new(move |n: Rc<RefCell<Option<i64>>>| -> i64 {
        (*n.borrow().as_ref().unwrap()) * 2
    }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64>)));
    let mut double = Rc::new(RefCell::new(GoFuncValue::go_func_value(&double)));
    let mut inc = Rc::new(RefCell::new(Some(Rc::new(move |n: Rc<RefCell<Option<i64>>>| -> i64 {
        (*n.borrow().as_ref().unwrap()) + 1
    }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64>)));
    let mut inc = Rc::new(RefCell::new(GoFuncValue::go_func_value(&inc)));
    println!("{}", format!("{}", example_com_funcops_ops::run(Rc::new(RefCell::new(Some(3))), Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some({ let __arg_value = Box::new(example_com_funcops_lib::r#mod::FuncAsexample_com_funcops_ops_mod_Op(Rc::new(RefCell::new({ let __func_value = (*double.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_ops::r#mod::Op>; __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_value = Box::new(example_com_funcops_lib::r#mod::FuncAsexample_com_funcops_ops_mod_Op(Rc::new(RefCell::new({ let __func_value = (*inc.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_ops::r#mod::Op>; __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_value = Box::new(example_com_funcops_lib::r#mod::FuncAsexample_com_funcops_ops_mod_Op(Rc::new(RefCell::new({ let __func_value = (*double.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_ops::r#mod::Op>; __arg_value })))]))))));
    let mut op: Rc<RefCell<Option<Box<dyn example_com_funcops_ops::r#mod::Op>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_funcops_lib::r#mod::FuncAsexample_com_funcops_ops_mod_Op(Rc::new(RefCell::new({ let __func_value = (*inc.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_ops::r#mod::Op>)));
    println!("{} {}", format!("{}", (*{ let __recv = (*op.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.borrow().as_ref().unwrap())), format!("{}", { let __recv = (*op.borrow().as_ref().unwrap()).clone(); let __result = __recv.apply(Rc::new(RefCell::new(Some(41)))); __result }));
    let mut s: Rc<RefCell<Option<Box<dyn example_com_funcops_lib::r#mod::Stepper>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_funcops_lib::r#mod::FuncAsStepper(Rc::new(RefCell::new({ let __func_value = (*double.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_lib::r#mod::Stepper>)));
    println!("{} {}", format!("{}", example_com_funcops_lib::twice(s.clone(), Rc::new(RefCell::new(Some(5))))), format!("{}", example_com_funcops_lib::twice(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(example_com_funcops_lib::r#mod::FuncAsStepper(Rc::new(RefCell::new({ let __func_value = (*inc.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_lib::r#mod::Stepper>; __arg_value }))), Rc::new(RefCell::new(Some(0))))));
    let mut list = Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(Box::new(example_com_funcops_lib::r#mod::FuncAsexample_com_funcops_ops_mod_Op(Rc::new(RefCell::new({ let __func_value = (*double.borrow()).clone(); __func_value })))) as Box<dyn example_com_funcops_ops::r#mod::Op>))), { let __iface_value = op.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }])));
    println!("{}", format!("{}", example_com_funcops_ops::run(Rc::new(RefCell::new(Some(1))), list.clone())));
}