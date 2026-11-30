#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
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

// An error that wraps others: fmt.Errorf with %w, or errors.Join. many is
// true when it wraps more than one, and then errors.Unwrap does not see it.
#[derive(Debug)]
struct GoWrapError {
    msg: String,
    wrapped: Vec<Rc<dyn StdError>>,
    many: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}

fn go_error_wrap(msg: String, wrapped: Vec<Option<Rc<dyn StdError>>>) -> Rc<dyn StdError> {
    let many = wrapped.len() > 1;
    Rc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Rc<dyn StdError>
}

fn go_errors_join(errs: Vec<Option<Rc<dyn StdError>>>) -> Option<Rc<dyn StdError>> {
    let errs: Vec<Rc<dyn StdError>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Rc::new(GoWrapError { msg, wrapped: errs, many: true }) as Rc<dyn StdError>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Rc<dyn StdError>>) -> Vec<Rc<dyn StdError>> {
    let mut out = Vec::new();
    let mut stack: Vec<Rc<dyn StdError>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Rc<dyn StdError>>) -> Option<Rc<dyn StdError>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Rc<dyn StdError>> = Vec::new();
    stack.pop()
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Rc<dyn StdError>, target: &Rc<dyn StdError>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<local>(), target.downcast_ref::<local>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<example_com_errvalues_dep::r#mod::Code>(), target.downcast_ref::<example_com_errvalues_dep::r#mod::Code>()) { return __a == __b; }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<example_com_errvalues_dep::r#mod::Pair>(), target.downcast_ref::<example_com_errvalues_dep::r#mod::Pair>()) { return __a == __b; }
    false
}

// Two errors are the same error when they point to the same value, or hold
// equal values of a comparable error type, as == compares two errors.
fn go_errors_is(err: Option<Rc<dyn StdError>>, target: Option<Rc<dyn StdError>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct local {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl local {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for local {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for local {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


impl local {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", format!("{}", "local ".to_string()), format!("{}", (*self.n.borrow().as_ref().unwrap()))))))
    }
}

impl StdError for local {}


pub fn classify(err: Rc<RefCell<Option<Rc<dyn StdError>>>>) -> Rc<RefCell<Option<String>>> {
    { let _switch_val = { let __err_source = err.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) };
    if (*_switch_val.borrow()).is_none() {
            return Rc::new(RefCell::new(Some("nil".to_string())));
        } else if { let __left_holder = _switch_val.clone(); let __left_guard = __left_holder.borrow(); let __right_holder = Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Pair { a: Rc::new(RefCell::new(Some(1))), b: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Rc<dyn StdError>))); let __right_guard = __right_holder.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__left), Some(__right)) => std::ptr::addr_eq(&**__left, &**__right) || go_error_value_eq(__left, __right), (None, None) => true, _ => false } } {
            return Rc::new(RefCell::new(Some("pair".to_string())));
        } else if { let __left_holder = _switch_val.clone(); let __left_guard = __left_holder.borrow(); let __right_holder = Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>))); let __right_guard = __right_holder.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__left), Some(__right)) => std::ptr::addr_eq(&**__left, &**__right) || go_error_value_eq(__left, __right), (None, None) => true, _ => false } } {
            return Rc::new(RefCell::new(Some("local".to_string())));
        }
    }
    Rc::new(RefCell::new(Some("other".to_string())))
}

fn main() {
    go_install_panic_exit();
    ::example_com_errvalues_dep::__go_init_all();

    let mut err = Rc::new(RefCell::new(Some(go_error_wrap(format!("main: {}", match { let __err_handle = Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Code(Rc::new(RefCell::new(Some(4 as i64 as i64))))) as Rc<dyn StdError>))); let __err_value = (*__err_handle.borrow()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() }), vec![{ let __err_handle = Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Code(Rc::new(RefCell::new(Some(4 as i64 as i64))))) as Rc<dyn StdError>))); let __err_value = (*__err_handle.borrow()).clone(); __err_value }]))));
    println!("{} {} {}", format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Code(Rc::new(RefCell::new(Some(4 as i64 as i64))))) as Rc<dyn StdError>))); let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Code(Rc::new(RefCell::new(Some(5 as i64 as i64))))) as Rc<dyn StdError>))); let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = example_com_errvalues_dep::fail(Rc::new(RefCell::new(Some(0)))); let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = Rc::new(RefCell::new(None::<Rc<dyn StdError>>)); let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", { let __left = example_com_errvalues_dep::both().clone(); let __right = (Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Pair { a: Rc::new(RefCell::new(Some(1))), b: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Rc<dyn StdError>)))).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = example_com_errvalues_dep::both().clone(); let __right = (Rc::new(RefCell::new(Some(Rc::new(example_com_errvalues_dep::r#mod::Pair { a: Rc::new(RefCell::new(Some(2))), b: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Rc<dyn StdError>)))).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    println!("{} {} {} {}", format!("{}", (*classify(Rc::new(RefCell::new(None))).borrow().as_ref().unwrap())), format!("{}", (*classify(example_com_errvalues_dep::both()).borrow().as_ref().unwrap())), format!("{}", (*classify(Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>)))).borrow().as_ref().unwrap())), format!("{}", (*classify(Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(4))), ..Default::default() }) as Rc<dyn StdError>)))).borrow().as_ref().unwrap())));
    let mut e: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>)));
    println!("{} {}", format!("{}", { let __left = e.clone(); let __right = (Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>)))).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = Rc::new(RefCell::new(Some(go_error_wrap(format!("w: {}", match { let __err_handle = { let __err_source = e.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() }), vec![{ let __err_handle = { let __err_source = e.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }])))); let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = Rc::new(RefCell::new(Some(Rc::new(local { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>))); let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())));
}

impl GoValueClone for local {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
