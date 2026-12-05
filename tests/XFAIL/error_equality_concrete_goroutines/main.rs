#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod detail;
use detail::*;

use std::fmt::{Formatter};
use std::thread;

#[derive(Debug, Clone)]
pub struct valueError {
    pub code: Arc<GoCell<Option<String>>>,
}

impl valueError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.code.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            code: __go_clone_0_0,
        }
    }
}


impl Default for valueError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            code: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for valueError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for valueError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.code.lock().unwrap().as_ref().cloned() }; let __right = { other.code.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct pointerError {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl pointerError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for pointerError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for pointerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}


#[derive(Debug, Clone)]
pub struct pairError {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}

impl pairError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pairError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pairError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for pairError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct nestedError {
    pub key: Arc<GoCell<Option<nestedCode>>>,
}

impl nestedError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.key.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            key: __go_clone_0_0,
        }
    }
}


impl Default for nestedError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(nestedCode::default())));
        Self {
            key: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for nestedError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for nestedError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.key.lock().unwrap().as_ref().cloned() }; let __right = { other.key.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct nanError {
    pub value: Arc<GoCell<Option<f64>>>,
}

impl nanError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
        }
    }
}


impl Default for nanError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            value: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for nanError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for nanError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.value.lock().unwrap().as_ref().cloned() }; let __right = { other.value.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait namedValue: std::fmt::Display + Any {
    fn __go_clone_box_named_value(&self) -> Box<dyn namedValue + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_named_value(&self, other: &(dyn namedValue + Send + Sync)) -> bool;
    fn value(&self) -> f64;
}

impl Clone for Box<dyn namedValue + Send + Sync> {
    fn clone(&self) -> Self {
        namedValue::__go_clone_box_named_value(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct namedNaN {
    pub value: Arc<GoCell<Option<f64>>>,
}

impl namedNaN {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            value: __go_clone_0_0,
        }
    }
}


impl Default for namedNaN {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0.0)));
        Self {
            value: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for namedNaN {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = go_float_string(((*self.value.lock().unwrap().as_ref().unwrap())) as f64, false);
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for namedNaN {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.value.lock().unwrap().as_ref().cloned() }; let __right = { other.value.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct namedHolder {
    pub value: Arc<GoCell<Option<Box<dyn namedValue + Send + Sync>>>>,
}

impl namedHolder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.value.clone();
        Self {
            value: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for namedHolder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for namedHolder {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.value.lock().unwrap().clone() }; let __right = { other.value.lock().unwrap().clone() }; match (__left.as_ref(), __right.as_ref()) { (Some(__left), Some(__right)) => __left.as_ref().__go_eq_named_value(__right.as_ref()), (None, None) => true, _ => false } }
        )
    }
}


#[derive(Debug, Clone, Default)]
pub struct pointerFieldError {
    pub p: Arc<GoCell<Option<i64>>>,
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
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for pointerFieldError {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.p.lock().unwrap().is_some(); let __right_some = other.p.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.p, &other.p)) }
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
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}


#[derive(Clone, Default)]
pub struct cycleError {
    pub next: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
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
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl std::fmt::Debug for cycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}


pub static ErrBusy: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<pointerError>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    self::__go_zero_globals();
    self::__go_init_order_0();
}


pub(crate) fn __go_zero_globals() {
    *ErrBusy.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
}


pub(crate) fn __go_init_order_0() {
    *ErrBusy.lock().unwrap() = Some(Arc::new(GoCell::new(Some(pointerError { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))));
}


impl valueError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.code.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl StdError for valueError {}


impl pointerFieldError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("pointer field".to_string())))
    }
}

impl StdError for pointerFieldError {}


impl nilSafeError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("custom".to_string())))
    }

    pub fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("inner".to_string())))))
    }
}

impl StdError for nilSafeError {}


impl cycleError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("cycle".to_string())))
    }

    pub fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __err_source = { let __field = self.next.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
    }
}

impl StdError for cycleError {}


impl pairError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}:{}", format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())), format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()))))))
    }
}

impl StdError for pairError {}


impl nestedError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = (*self.key.lock().unwrap().as_ref().unwrap()).code.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl StdError for nestedError {}


impl nanError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("nan".to_string())))
    }
}

impl StdError for nanError {}


impl namedNaN {
    pub fn value(&self) -> f64 {
        return (*self.value.lock().unwrap().as_ref().unwrap());
    }
}

impl namedValue for namedNaN {
    fn value(&self) -> f64 {
        namedNaN::value(self)
    }
    fn __go_clone_box_named_value(&self) -> Box<dyn namedValue + Send + Sync> {
        Box::new(self.clone()) as Box<dyn namedValue + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named_value(&self, other: &(dyn namedValue + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<namedNaN>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct namedNaNPtr(pub Arc<GoCell<Option<namedNaN>>>);

impl std::fmt::Display for namedNaNPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl namedValue for namedNaNPtr {
    fn value(&self) -> f64 {
        let __recv_ptr: *const namedNaN = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const namedNaN };
        let __recv = unsafe { &*__recv_ptr };
        namedNaN::value(__recv)
    }
    fn __go_clone_box_named_value(&self) -> Box<dyn namedValue + Send + Sync> {
        Box::new(self.clone()) as Box<dyn namedValue + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_named_value(&self, other: &(dyn namedValue + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<namedNaNPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl pointerError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("pointer:{}", (*self.n.lock().unwrap().as_ref().unwrap())))))
    }
}

impl StdError for pointerError {}


pub fn return_busy() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Arc::new((*{ let __global_ptr = (*ErrBusy.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)))
}

pub fn same_by_switch(err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, target: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool {
    { let _switch_val = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
    if { let __left_holder = _switch_val.clone(); let __left_guard = __left_holder.lock().unwrap(); let __right_holder = { let __err_source = target.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __right_guard = __right_holder.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__left), Some(__right)) => std::ptr::addr_eq(&**__left, &**__right) || go_error_value_eq(__left, __right), (None, None) => true, _ => false } } {
            return true;
        }
    }
    false
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();

    let mut left: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(valueError { code: Arc::new(GoCell::new(Some("same".to_string()))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut equal: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(valueError { code: Arc::new(GoCell::new(Some("same".to_string()))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut different: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(valueError { code: Arc::new(GoCell::new(Some("different".to_string()))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    println!("{} {}", format!("{}", { let __left = left.clone(); let __right = equal.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = left.clone(); let __right = different.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut pointer = Arc::new(GoCell::new(Some(pointerError { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    let mut first: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new((*pointer.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)));
    let mut second: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new((*pointer.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)));
    println!("{}", format!("{}", { let __left = first.clone(); let __right = second.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    { let new_val = 2; *(*pointer.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", first.lock().unwrap().as_ref().unwrap())))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(format!("{}", second.lock().unwrap().as_ref().unwrap())))).lock().unwrap().as_ref().unwrap())));

    println!("{}", format!("{}", { let __left = return_busy().clone(); let __right = (Arc::new(GoCell::new(Some(Arc::new((*{ let __global_ptr = (*ErrBusy.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)))).clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    println!("{} {}", format!("{}", same_by_switch({ let __err_source = left.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, { let __err_source = equal.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) })), format!("{}", same_by_switch({ let __err_source = first.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }, { let __err_source = second.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) })));

    let mut pairLeft: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(pairError { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut pairRight: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(pairError { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut compared = GoChannel::<bool>::new();
    let compared_thread = compared.clone(); let pairLeft_thread = pairLeft.clone(); let pairRight_thread = pairRight.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1000; __tmp_x < __tmp_y } {
        let _ = { let __left = pairLeft_thread.clone(); let __right = pairRight_thread.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    };
        { let __send_chan = &compared_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let compared_thread = compared.clone(); let pairLeft_thread = pairLeft.clone(); let pairRight_thread = pairRight.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1000; __tmp_x < __tmp_y } {
        let _ = { let __left = pairRight_thread.clone(); let __right = pairLeft_thread.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    };
        { let __send_chan = &compared_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", compared.recv().unwrap_or_default() && compared.recv().unwrap_or_default()));

    let mut nestedLeft: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(nestedError { key: Arc::new(GoCell::new(Some(nestedCode { code: Arc::new(GoCell::new(Some("nested".to_string()))), ..Default::default() }))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut nestedRight: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(nestedError { key: Arc::new(GoCell::new(Some(nestedCode { code: Arc::new(GoCell::new(Some("nested".to_string()))), ..Default::default() }))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    println!("{}", format!("{}", { let __left = nestedLeft.clone(); let __right = nestedRight.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut zero = Arc::new(GoCell::new(Some(0.0)));
    let mut nan: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(nanError { value: Arc::new(GoCell::new(Some({ let __bin_zero = ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_zero / __bin_zero }))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut nanCopy = { let __err_source = nan.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
    println!("{} {}", format!("{}", { let __left = nan.clone(); let __right = nan.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = nan.clone(); let __right = nanCopy.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut holder = Arc::new(GoCell::new(Some(namedHolder { value: Arc::new(GoCell::new(Some(Box::new(namedNaN { value: Arc::new(GoCell::new(Some({ let __bin_zero = ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }); __bin_zero / __bin_zero }))), ..Default::default() }) as Box<dyn namedValue + Send + Sync>))), ..Default::default() })));
    let mut holderCopy = { let __owned = holder.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    println!("{} {}", format!("{}", { let __bin_holder = ({ let __v = (*holder.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __bin_holder.clone() == __bin_holder }), format!("{}", { let __tmp_x = ({ let __v = (*holder.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = ({ let __v = (*holderCopy.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __tmp_x == __tmp_y }));

    let mut nilNamedLeft: Arc<GoCell<Option<namedNaN>>> = Arc::new(GoCell::new(None));
    let mut nilNamedRight: Arc<GoCell<Option<namedNaN>>> = Arc::new(GoCell::new(None));
    println!("{}", format!("{}", { let __tmp_x = namedHolder { value: Arc::new(GoCell::new(Some(Box::new(namedNaNPtr(nilNamedLeft.clone())) as Box<dyn namedValue + Send + Sync>))), ..Default::default() }; let __tmp_y = namedHolder { value: Arc::new(GoCell::new(Some(Box::new(namedNaNPtr(nilNamedRight.clone())) as Box<dyn namedValue + Send + Sync>))), ..Default::default() }; __tmp_x == __tmp_y }));

    let (mut firstNumber, mut secondNumber) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(1i64))));
    let mut pointerFieldLeft: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(pointerFieldError { p: firstNumber.clone().clone(), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut pointerFieldRight: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(pointerFieldError { p: secondNumber.clone().clone(), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
    let mut pointerFieldCopy = { let __err_source = pointerFieldLeft.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
    println!("{} {}", format!("{}", { let __left = pointerFieldLeft.clone(); let __right = pointerFieldRight.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }), format!("{}", { let __left = pointerFieldLeft.clone(); let __right = pointerFieldCopy.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));

    let mut nilSafe: Arc<GoCell<Option<nilSafeError>>> = Arc::new(GoCell::new(None));
    let mut nilSafeAsError: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new((*nilSafe.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)));
    println!("{} {}", format!("{}", { let __text = match nilSafeAsError.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match Arc::new(GoCell::new(go_errors_unwrap({ let __err_handle = { let __err_source = nilSafeAsError.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }))).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));

    let mut cycle = Arc::new(GoCell::new(Some(cycleError { next: Default::default() })));
    let mut cycleAsError: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new((*cycle.lock().unwrap().as_ref().unwrap()).clone()) as Arc<dyn StdError + Send + Sync>)));
    { let __rhs_holder = cycleAsError.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *(*cycle.lock().unwrap().as_ref().unwrap()).next.lock().unwrap() = new_val; };
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
    let mut cycleTarget: Arc<GoCell<Option<cycleError>>> = Arc::new(GoCell::new(None));
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = cycleAsError.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<cycleError>>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<cycleError>() { __as_found = Some(Arc::new(GoCell::new(Some(__as_value.clone())))); break; } } match __as_found { Some(new_val) => { cycleTarget = new_val; true } None => false } }))).lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __left = cycleTarget.clone();
        let __right = cycle.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right);
        __eq
    }));
}

pub fn __go_nil_recv_cycle_error_error(__recv: Arc<GoCell<Option<cycleError>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("cycle".to_string())))
}

pub fn __go_nil_recv_nil_safe_error_error(__recv: Arc<GoCell<Option<nilSafeError>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("custom".to_string())))
}

pub fn __go_nil_recv_nil_safe_error_unwrap(__recv: Arc<GoCell<Option<nilSafeError>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("inner".to_string())))))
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
