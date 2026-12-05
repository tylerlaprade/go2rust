#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod detail;
use detail::*;

use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq)]
pub struct valueError {
    pub code: Rc<RefCell<Option<String>>>,
}

impl valueError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.code.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            code: __go_clone_0_0,
        }
    }
}


impl Default for valueError {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            code: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for valueError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone)]
pub struct pointerError {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl pointerError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for pointerError {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for pointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


/// This used to collide with the generated pointerErrorPtr support type.
#[derive(Debug, Clone)]
pub struct pointerErrorPtr {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl pointerErrorPtr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for pointerErrorPtr {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for pointerErrorPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


/// A reserved-looking Go identifier is still a source name and must also not
/// collide with the generated pointer-error support type.
#[derive(Debug, Clone, Default)]
pub struct __go_error_ptr_pointerError {
}

impl __go_error_ptr_pointerError {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for __go_error_ptr_pointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct nestedError {
    pub key: Rc<RefCell<Option<nestedCode>>>,
}

impl nestedError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.key.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            key: __go_clone_0_0,
        }
    }
}


impl Default for nestedError {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(nestedCode::default())));
        Self {
            key: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for nestedError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct nanError {
    pub value: Rc<RefCell<Option<f64>>>,
}

impl nanError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
        }
    }
}


impl Default for nanError {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0.0)));
        Self {
            value: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for nanError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


#[derive(Clone, Default)]
pub struct wrapError {
    pub cause: Rc<RefCell<Option<Rc<dyn StdError>>>>,
}

impl wrapError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.cause.clone();
        Self {
            cause: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for wrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}
impl std::fmt::Debug for wrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}


#[derive(Debug, Clone, Default)]
pub struct pointerFieldError {
    pub p: Rc<RefCell<Option<i64>>>,
}

impl pointerFieldError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.p.clone();
        Self {
            p: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for pointerFieldError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}
impl PartialEq for pointerFieldError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.p.borrow().is_some(); let __right_some = other.p.borrow().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Rc::ptr_eq(&self.p, &other.p)) }
        )
    }
}


#[derive(Debug, Clone, Default)]
pub struct nilSafeError {
}

impl nilSafeError {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for nilSafeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


#[derive(Clone, Default)]
pub struct cycleError {
    pub next: Rc<RefCell<Option<Rc<dyn StdError>>>>,
}

impl cycleError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.next.clone();
        Self {
            next: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for cycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}
impl std::fmt::Debug for cycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}


pub(crate) struct GoGlobal<T> {
    value: std::cell::UnsafeCell<Option<std::rc::Rc<std::cell::RefCell<Option<T>>>>>,
}
unsafe impl<T> Sync for GoGlobal<T> {}
impl<T> GoGlobal<T> {
    pub(crate) const fn new() -> Self {
        Self { value: std::cell::UnsafeCell::new(None) }
    }
    fn handle(&'static self) -> &'static std::rc::Rc<std::cell::RefCell<Option<T>>> {
        unsafe { (*self.value.get()).get_or_insert_with(|| std::rc::Rc::new(std::cell::RefCell::new(None))) }
    }
    pub(crate) fn borrow(&'static self) -> &'static Option<T> {
        unsafe { &*self.handle().as_ptr() }
    }
    pub(crate) fn borrow_mut(&'static self) -> &'static mut Option<T> {
        unsafe { &mut *self.handle().as_ptr() }
    }
    pub(crate) fn clone(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> where T: Clone {
        std::rc::Rc::new(std::cell::RefCell::new(self.borrow().clone()))
    }
    pub(crate) fn address(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {
        self.handle().clone()
    }
}

pub(crate) static evaluationOrder: GoGlobal<String> = GoGlobal::new();

pub static ErrBusy: GoGlobal<Rc<RefCell<Option<pointerError>>>> = GoGlobal::new();


fn __go_init_globals() {
    self::__go_zero_globals();
    self::__go_init_order_0();
}


pub(crate) fn __go_zero_globals() {
    *evaluationOrder.borrow_mut() = Some(String::new());
    *ErrBusy.borrow_mut() = Some(Rc::new(RefCell::new(None)));
}


pub(crate) fn __go_init_order_0() {
    *ErrBusy.borrow_mut() = Some(Rc::new(RefCell::new(Some(pointerError { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }))));
}


impl valueError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        return Rc::new(RefCell::new(Some({ let __selector_holder = self.code.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl StdError for valueError {}


impl pointerError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("pointer:{}", (*self.n.borrow().as_ref().unwrap())))))
    }
}

impl StdError for pointerError {}


impl nestedError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        return Rc::new(RefCell::new(Some({ let __selector_holder = (*self.key.borrow().as_ref().unwrap()).code.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl StdError for nestedError {}


impl nanError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("nan".to_string())))
    }
}

impl StdError for nanError {}


impl pointerFieldError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("pointer field".to_string())))
    }
}

impl StdError for pointerFieldError {}


impl nilSafeError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("custom".to_string())))
    }

    pub fn unwrap(&self) -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
        Rc::new(RefCell::new(Some(Rc::<dyn StdError>::from(Box::<dyn StdError>::from("inner".to_string())))))
    }
}

impl StdError for nilSafeError {}


impl cycleError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("cycle".to_string())))
    }

    pub fn unwrap(&self) -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
        { let __err_source = { let __field = self.next.clone(); __field }; let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }
    }
}

impl StdError for cycleError {}


impl wrapError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", "wrapped: ".to_string(), (*Rc::new(RefCell::new(Some(format!("{}", self.cause.borrow().as_ref().unwrap())))).borrow().as_ref().unwrap())))))
    }

    pub fn unwrap(&self) -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
        { let __err_source = { let __field = self.cause.clone(); __field }; let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }
    }
}

impl StdError for wrapError {}


pub fn pointer_operand(err: Rc<RefCell<Option<pointerError>>>) -> Rc<RefCell<Option<pointerError>>> {
    { let __rhs = ("P".to_string()); (*evaluationOrder.borrow_mut().as_mut().unwrap()).push_str(&__rhs); };
    err.clone()
}

pub fn error_operand(err: Rc<RefCell<Option<Rc<dyn StdError>>>>) -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
    { let __rhs = ("E".to_string()); (*evaluationOrder.borrow_mut().as_mut().unwrap()).push_str(&__rhs); };
    { let __err_source = err.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }
}

pub fn return_busy() -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
    Rc::new(RefCell::new(Some(Rc::new((*{ let __global_ptr = (*ErrBusy.borrow().as_ref().unwrap()).clone(); __global_ptr }.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)))
}

pub fn same_by_switch(err: Rc<RefCell<Option<Rc<dyn StdError>>>>, target: Rc<RefCell<Option<Rc<dyn StdError>>>>) -> bool {
    { let _switch_val = { let __err_source = err.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) };
    if { let __left_holder = _switch_val.clone(); let __left_guard = __left_holder.borrow(); let __right_holder = { let __err_source = target.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __right_guard = __right_holder.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__left), Some(__right)) => std::ptr::addr_eq(&**__left, &**__right) || go_error_value_eq(__left, __right), (None, None) => true, _ => false } } {
            return true;
        }
    }
    false
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    let mut left: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(valueError { code: Rc::new(RefCell::new(Some("same".to_string()))), ..Default::default() }) as Rc<dyn StdError>)));
    let mut equal: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(valueError { code: Rc::new(RefCell::new(Some("same".to_string()))), ..Default::default() }) as Rc<dyn StdError>)));
    let mut different: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(valueError { code: Rc::new(RefCell::new(Some("different".to_string()))), ..Default::default() }) as Rc<dyn StdError>)));
    println!("{} {}", format!("{}", { let __left = left.clone(); let __right = equal.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = left.clone(); let __right = different.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut pointer = Rc::new(RefCell::new(Some(pointerError { n: Rc::new(RefCell::new(Some(1))), ..Default::default() })));
    let mut first: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*pointer.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    let mut second: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*pointer.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    println!("{}", format!("{}", { let __left = first.clone(); let __right = second.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    { let new_val = 2; *(*pointer.borrow().as_ref().unwrap()).n.borrow_mut() = Some(new_val); };
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some(format!("{}", first.borrow().as_ref().unwrap())))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(format!("{}", second.borrow().as_ref().unwrap())))).borrow().as_ref().unwrap())));

    println!("{}", format!("{}", { let __left = return_busy().clone(); let __right = (Rc::new(RefCell::new(Some(Rc::new((*{ let __global_ptr = (*ErrBusy.borrow().as_ref().unwrap()).clone(); __global_ptr }.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)))).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    println!("{} {}", format!("{}", same_by_switch({ let __err_source = left.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }, { let __err_source = equal.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) })), format!("{}", same_by_switch({ let __err_source = first.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }, { let __err_source = second.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) })));

    let mut literal: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(pointerError { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Rc<dyn StdError>)));
    let (mut literalPointer, mut literalOK) = ({
        let val = literal.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<pointerError>() {
                (Rc::new(RefCell::new(Some(typed_val.clone()))), true)
            } else {
                (Rc::new(RefCell::new(None::<pointerError>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<pointerError>)), false)
        }
    });
    println!("{} {}", format!("{}", literalOK), format!("{}", (*(*literalPointer.borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())));
    let mut asserted = ({
        let val = first.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<pointerError>() {
                Rc::new(RefCell::new(Some(typed_val.clone())))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone();
    println!("{}", format!("{}", { let __left = asserted.clone(); let __right = pointer.clone(); let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right) || { let __left_id = __left.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.n) as *const () as usize); let __right_id = __right.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.n) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }));

    let mut nilPointer1: Rc<RefCell<Option<pointerError>>> = Rc::new(RefCell::new(None));
    let mut nilPointer2: Rc<RefCell<Option<pointerError>>> = Rc::new(RefCell::new(None));
    let mut nilError1: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*nilPointer1.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    let mut nilError2: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*nilPointer2.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    println!("{} {}", format!("{}", { let __left = nilError1.clone(); let __right = nilError2.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __nil_result = (*nilError1.borrow()).is_none(); __nil_result }));

    let mut nestedLeft: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(nestedError { key: Rc::new(RefCell::new(Some(nestedCode { code: Rc::new(RefCell::new(Some("nested".to_string()))), ..Default::default() }))), ..Default::default() }) as Rc<dyn StdError>)));
    let mut nestedRight: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(nestedError { key: Rc::new(RefCell::new(Some(nestedCode { code: Rc::new(RefCell::new(Some("nested".to_string()))), ..Default::default() }))), ..Default::default() }) as Rc<dyn StdError>)));
    println!("{}", format!("{}", { let __left = nestedLeft.clone(); let __right = nestedRight.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut zero = Rc::new(RefCell::new(Some(0.0)));
    let mut nan: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(nanError { value: Rc::new(RefCell::new(Some({ let __bin_zero = (*zero.borrow().as_ref().unwrap()).clone(); __bin_zero / __bin_zero }))), ..Default::default() }) as Rc<dyn StdError>)));
    let mut nanCopy = { let __err_source = nan.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) };
    println!("{} {}", format!("{}", { let __left = nan.clone(); let __right = nan.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = nan.clone(); let __right = nanCopy.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let (mut firstNumber, mut secondNumber) = (Rc::new(RefCell::new(Some(1i64))), Rc::new(RefCell::new(Some(1i64))));
    let mut pointerFieldLeft: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(pointerFieldError { p: firstNumber.clone().clone(), ..Default::default() }) as Rc<dyn StdError>)));
    let mut pointerFieldRight: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(pointerFieldError { p: secondNumber.clone().clone(), ..Default::default() }) as Rc<dyn StdError>)));
    let mut pointerFieldCopy = { let __err_source = pointerFieldLeft.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) };
    println!("{} {}", format!("{}", { let __left = pointerFieldLeft.clone(); let __right = pointerFieldRight.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = pointerFieldLeft.clone(); let __right = pointerFieldCopy.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut nilSafe: Rc<RefCell<Option<nilSafeError>>> = Rc::new(RefCell::new(None));
    let mut nilSafeAsError: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*nilSafe.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    println!("{} {}", format!("{}", { let __text = match nilSafeAsError.borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match Rc::new(RefCell::new(go_errors_unwrap({ let __err_handle = { let __err_source = nilSafeAsError.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }))).borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));

    let mut cycle = Rc::new(RefCell::new(Some(cycleError { next: Default::default() })));
    let mut cycleAsError: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*cycle.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    { let __rhs_holder = cycleAsError.clone(); let new_val = (*__rhs_holder.borrow()).clone(); *(*cycle.borrow().as_ref().unwrap()).next.borrow_mut() = new_val; };
    println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())));
    let mut cycleTarget: Rc<RefCell<Option<cycleError>>> = Rc::new(RefCell::new(None));
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }) { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<cycleError>>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<cycleError>() { __as_found = Some(Rc::new(RefCell::new(Some(__as_value.clone())))); break; } } match __as_found { Some(new_val) => { cycleTarget = new_val; true } None => false } }))).borrow().as_ref().unwrap())), format!("{}", { let __left = cycleTarget.clone(); let __right = cycle.clone(); let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right); __eq }));

    let mut leaf = Rc::new(RefCell::new(Some(Rc::<dyn StdError>::from(Box::<dyn StdError>::from("leaf".to_string())))));
    let mut wrapped: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new(wrapError { cause: { let __err_source = leaf.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }, ..Default::default() }) as Rc<dyn StdError>)));
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = wrapped.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }, { let __err_handle = { let __err_source = leaf.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value })))).borrow().as_ref().unwrap())), format!("{}", { let __left = Rc::new(RefCell::new(go_errors_unwrap({ let __err_handle = { let __err_source = wrapped.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }; let __err_value = (*__err_handle.borrow()).clone(); __err_value }))).clone(); let __right = leaf.clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    { let new_val = "".to_string(); *evaluationOrder.borrow_mut() = Some(new_val); };
    println!("{} {}", format!("{}", { let __left = (Rc::new(RefCell::new(Some(Rc::new((*pointer_operand(pointer.clone()).borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)))).clone(); let __right = error_operand({ let __err_source = first.clone(); let __err_copy = (*__err_source.borrow()).clone(); Rc::new(RefCell::new(__err_copy)) }).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __v = (*evaluationOrder.borrow().as_ref().unwrap()).clone(); __v }));
}

pub fn __go_nil_recv_cycle_error_error(__recv: Rc<RefCell<Option<cycleError>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some("cycle".to_string())))
}

pub fn __go_nil_recv_nil_safe_error_error(__recv: Rc<RefCell<Option<nilSafeError>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some("custom".to_string())))
}

pub fn __go_nil_recv_nil_safe_error_unwrap(__recv: Rc<RefCell<Option<nilSafeError>>>) -> Rc<RefCell<Option<Rc<dyn StdError>>>> {
    Rc::new(RefCell::new(Some(Rc::<dyn StdError>::from(Box::<dyn StdError>::from("inner".to_string())))))
}

pub(crate) fn __go_init_functions() {
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_zero_globals();
        self::__go_init_order_0();
    });
}
