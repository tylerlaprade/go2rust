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

pub fn new_service(s: Rc<RefCell<Option<Box<dyn example_com_unrelated_api::r#mod::Storer>>>>) -> Rc<RefCell<Option<example_com_unrelated_api::r#mod::Service>>> {
    Rc::new(RefCell::new(Some(example_com_unrelated_api::r#mod::Service { s: { let __iface_value = s.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }, ..Default::default() })))
}

fn main() {
    go_install_panic_exit();
    ::example_com_unrelated_api::__go_init_all();
    ::example_com_unrelated_store::__go_init_all();

    let mut db = example_com_unrelated_store::new();
    let mut svc = Rc::new(RefCell::new(Some(example_com_unrelated_api::r#mod::Service { s: Rc::new(RefCell::new(Some(Box::new(example_com_unrelated_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_unrelated_api::r#mod::Storer>))), ..Default::default() })));
    { let __recv = svc.clone(); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("a".to_string())))); __result };
    { let __recv = svc.clone(); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("a".to_string())))); __result };
    println!("{} {}", format!("{}", { let __recv = svc.clone(); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("a".to_string())))); __result }), format!("{}", { let __recv = svc.clone(); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("b".to_string())))); __result }));
    let (mut v, mut ok) = { let __recv = db.clone(); let __recv_ptr: *const example_com_unrelated_store::r#mod::DB = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_store::r#mod::DB }; let __result = unsafe { &*__recv_ptr }.get(Rc::new(RefCell::new(Some("a".to_string())))); __result };
    println!("{} {} {}", format!("{}", v), format!("{}", ok), format!("{}", { let __recv = db.clone(); let __recv_ptr: *const example_com_unrelated_store::r#mod::DB = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_store::r#mod::DB }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut s: Rc<RefCell<Option<Box<dyn example_com_unrelated_api::r#mod::Storer>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_unrelated_store::r#mod::Fixed { ..Default::default() }) as Box<dyn example_com_unrelated_api::r#mod::Storer>)));
    println!("{}", format!("{}", { let __recv = new_service(s.clone()); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("hello".to_string())))); __result }));
    { let __iface_handle = Rc::new(RefCell::new(Some(Box::new(example_com_unrelated_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_unrelated_api::r#mod::Storer>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *s.borrow_mut() = __iface_value; };
    println!("{} {}", format!("{}", { let __recv = new_service(s.clone()); let __recv_ptr: *const example_com_unrelated_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.incr(Rc::new(RefCell::new(Some("b".to_string())))); __result }), format!("{}", { let __recv = db.clone(); let __recv_ptr: *const example_com_unrelated_store::r#mod::DB = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_unrelated_store::r#mod::DB }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut stores = Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(Box::new(example_com_unrelated_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_unrelated_api::r#mod::Storer>))), Rc::new(RefCell::new(Some(Box::new(example_com_unrelated_store::r#mod::Fixed { ..Default::default() }) as Box<dyn example_com_unrelated_api::r#mod::Storer>))), { let __iface_value = s.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }])));
    println!("{}", format!("{}", example_com_unrelated_api::total(stores.clone(), Rc::new(RefCell::new(Some("a".to_string()))))));
    {
        let (mut d, mut ok) = ({
        let val = (*svc.borrow().as_ref().unwrap()).s.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn example_com_unrelated_api::r#mod::Storer>::__go_as_any(any_val.as_ref()).downcast_ref::<example_com_unrelated_store::r#mod::DBPtr>() {
                (typed_val.0.clone(), true)
            } else {
                (Rc::new(RefCell::new(None::<example_com_unrelated_store::r#mod::DB>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<example_com_unrelated_store::r#mod::DB>)), false)
        }
    });;
        if ok {
            println!("{} {}", format!("{}", "same DB:".to_string()), format!("{}", { let __left = d.clone(); let __right = db.clone(); let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right) || { let __left_id = __left.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.rows) as *const () as usize); let __right_id = __right.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.rows) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }));;
        }
    }
    {
        let (_, mut ok) = ({
        let val = (*stores.borrow().as_ref().unwrap())[(1) as usize].clone().clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn example_com_unrelated_api::r#mod::Storer>::__go_as_any(any_val.as_ref()).downcast_ref::<example_com_unrelated_store::r#mod::Fixed>() {
            (Rc::new(RefCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Rc::new(RefCell::new(Some(Default::default()))), false)
            }
        } else {
            (Rc::new(RefCell::new(Some(Default::default()))), false)
        }
    });;
        if ok {
            println!("{}", format!("{}", "fixed".to_string()));;
        }
    }
}