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
    ::example_com_importerifaces_api::__go_init_all();
    ::example_com_importerifaces_store::__go_init_all();

    let mut db = example_com_importerifaces_store::open(Rc::new(RefCell::new(Some("main".to_string()))));
    { let __recv = db.clone(); let __recv_ptr: *mut example_com_importerifaces_store::r#mod::DB = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_importerifaces_store::r#mod::DB }; let __result = unsafe { &mut *__recv_ptr }.put(Rc::new(RefCell::new(Some("greeting".to_string()))), Rc::new(RefCell::new(Some("hi there".to_string())))); __result };
    { let __recv = db.clone(); let __recv_ptr: *mut example_com_importerifaces_store::r#mod::DB = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_importerifaces_store::r#mod::DB }; let __result = unsafe { &mut *__recv_ptr }.put(Rc::new(RefCell::new(Some("color".to_string()))), Rc::new(RefCell::new(Some("blue".to_string())))); __result };
    let mut svc = example_com_importerifaces_api::new_service(Rc::new(RefCell::new(Some(Box::new(example_com_importerifaces_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_importerifaces_api::r#mod::Getter>))));
    println!("{} {} {}", format!("{}", (*{ let __recv = svc.clone(); let __recv_ptr: *const example_com_importerifaces_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_importerifaces_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.lookup(Rc::new(RefCell::new(Some("greeting".to_string())))); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = svc.clone(); let __recv_ptr: *const example_com_importerifaces_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_importerifaces_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.lookup(Rc::new(RefCell::new(Some("color".to_string())))); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = svc.clone(); let __recv_ptr: *const example_com_importerifaces_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_importerifaces_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.lookup(Rc::new(RefCell::new(Some("size".to_string())))); __result }.borrow().as_ref().unwrap())));
    println!("{}", format!("{}", (*example_com_importerifaces_api::describe(Rc::new(RefCell::new(Some(Box::new(example_com_importerifaces_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_importerifaces_api::r#mod::Source>)))).borrow().as_ref().unwrap())));
    println!("{}", format!("{}", (*{ let __recv = example_com_importerifaces_api::default(); let __recv_ptr: *const example_com_importerifaces_api::r#mod::Service = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_importerifaces_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.lookup(Rc::new(RefCell::new(Some("greeting".to_string())))); __result }.borrow().as_ref().unwrap())));
    let mut g: Rc<RefCell<Option<Box<dyn example_com_importerifaces_api::r#mod::Getter>>>> = Rc::new(RefCell::new(Some(Box::new(example_com_importerifaces_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_importerifaces_api::r#mod::Getter>)));
    let (mut v, mut ok) = { let __recv = g.clone(); let __recv_ptr: *mut Box<dyn example_com_importerifaces_api::r#mod::Getter> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn example_com_importerifaces_api::r#mod::Getter> }; let __result = unsafe { &mut *__recv_ptr }.get(Rc::new(RefCell::new(Some("color".to_string())))); __result };
    println!("{} {} {}", format!("{}", { let __v = (*v.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ok), format!("{}", { let __recv = db.clone(); let __recv_ptr: *const example_com_importerifaces_store::r#mod::DB = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const example_com_importerifaces_store::r#mod::DB }; let __result = unsafe { &*__recv_ptr }.hits(); __result }));
    {
        let (mut same, mut ok) = ({
        let val = g.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn example_com_importerifaces_api::r#mod::Getter>::__go_as_any(any_val.as_ref()).downcast_ref::<example_com_importerifaces_store::r#mod::DBPtr>() {
                (typed_val.0.clone(), true)
            } else {
                (Rc::new(RefCell::new(None::<example_com_importerifaces_store::r#mod::DB>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<example_com_importerifaces_store::r#mod::DB>)), false)
        }
    });;
        if ok {
            println!("{} {}", format!("{}", "same pointer:".to_string()), format!("{}", { let __left = same.clone(); let __right = db.clone(); let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right) || { let __left_id = __left.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }));;
        }
    }
}