#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};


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
    go_panic_value_text(__payload)
}

fn go_panic_value_text(__payload: &dyn Any) -> String {
    // A boxed payload holds the Go value itself, so its string is printed
    // as it is.
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return __text.clone();
    }
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return __text.to_string();
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send + Sync>>() {
        let __text = go_panic_value_text(&**__inner);
        return __text;
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<GoCell<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
        return __err.lock().unwrap().as_ref().map(|__err| __err.to_string()).unwrap_or_else(|| String::from("nil"));
    }
    macro_rules! go_panic_display_text {
        ($($t:ty),*) => {
            $(if let Some(__value) = __payload.downcast_ref::<$t>() {
                return __value.to_string();
            })*
        };
    }
    go_panic_display_text!(i64, i32, i16, i8, u64, u32, u16, u8, usize, isize, bool, char);
    // Go prints a float in a panic as +1.500000e+000; a float32 is widened
    // to float64 first, as Go's print does.
    let __float = __payload
        .downcast_ref::<f64>()
        .copied()
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| *__value as f64));
    if let Some(__value) = __float {
        if __value.is_nan() {
            return String::from("NaN");
        }
        if __value.is_infinite() {
            return String::from(if __value > 0.0 { "+Inf" } else { "-Inf" });
        }
        let __text = format!("{:+.6e}", __value);
        if let Some((__mantissa, __exponent)) = __text.split_once('e') {
            let __exponent: i32 = __exponent.parse().unwrap_or(0);
            return format!("{}e{}{:03}", __mantissa, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
        }
        return __text;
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
    wrapped: Vec<Arc<dyn StdError + Send + Sync>>,
    many: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}

fn go_error_wrap(msg: String, wrapped: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Arc<dyn StdError + Send + Sync> {
    let many = wrapped.len() > 1;
    Arc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Arc<dyn StdError + Send + Sync>
}

fn go_errors_join(errs: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let errs: Vec<Arc<dyn StdError + Send + Sync>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Arc::new(GoWrapError { msg, wrapped: errs, many: true }) as Arc<dyn StdError + Send + Sync>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Arc<dyn StdError + Send + Sync>>) -> Vec<Arc<dyn StdError + Send + Sync>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        if let Some(__v) = e.downcast_ref::<strconv::atoi::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Arc<dyn StdError + Send + Sync>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = Vec::new();
        if let Some(__v) = e.downcast_ref::<strconv::atoi::NumError>() { if let Some(__c) = (*__v.unwrap().lock().unwrap()).clone() { stack.push(__c); } }
        if let Some(__v) = e.downcast_ref::<fs_PathError>() { if let Some(__c) = (*__v.err.lock().unwrap()).clone() { stack.push(__c); } }
    stack.pop()
}

// A filesystem sentinel of the stub crate (fs.ErrNotExist, ErrExist,
// ErrPermission, and os's names for them): an I/O error of its kind with no
// OS code and Go's text, or none.
fn go_native_error_is_sentinel(e: &std::io::Error) -> bool {
    if e.raw_os_error().is_some() {
        return false;
    }
    let text = match e.kind() {
        std::io::ErrorKind::NotFound => "file does not exist",
        std::io::ErrorKind::AlreadyExists => "file already exists",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        _ => return false,
    };
    e.get_ref().map_or(true, |inner| inner.to_string() == text)
}

// Go compares syscall.Errno values by their numeric code. Its Is method
// additionally recognizes the filesystem sentinel of its kind when it is
// the target.
fn go_native_error_is(err: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    let (Some(err), Some(target)) = (
        err.downcast_ref::<std::io::Error>(),
        target.downcast_ref::<std::io::Error>(),
    ) else { return false; };
    if let Some(target_code) = target.raw_os_error() {
        return err.raw_os_error() == Some(target_code);
    }
    go_native_error_is_sentinel(target) && err.kind() == target.kind()
        && (err.raw_os_error().is_some() || go_native_error_is_sentinel(err))
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target) || go_native_error_is(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<netErr>(), target.downcast_ref::<netErr>()) { return Arc::ptr_eq(&__a.temp, &__b.temp); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<strconv::atoi::NumError>(), target.downcast_ref::<strconv::atoi::NumError>()) { return Arc::ptr_eq(&__a.func, &__b.func); }
    false
}

pub trait TempError: std::fmt::Display + Any {
    fn __go_clone_box_temp_error(&self) -> Box<dyn TempError + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_temp_error(&self, other: &(dyn TempError + Send + Sync)) -> bool;
    fn temporary(&self) -> bool;
}

impl Clone for Box<dyn TempError + Send + Sync> {
    fn clone(&self) -> Self {
        TempError::__go_clone_box_temp_error(self.as_ref())
    }
}

pub trait Wrapper: std::fmt::Display + Any {
    fn __go_clone_box_wrapper(&self) -> Box<dyn Wrapper + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_wrapper(&self, other: &(dyn Wrapper + Send + Sync)) -> bool;
    fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>;
}

impl Clone for Box<dyn Wrapper + Send + Sync> {
    fn clone(&self) -> Self {
        Wrapper::__go_clone_box_wrapper(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct netErr {
    pub temp: Arc<GoCell<Option<bool>>>,
}

impl netErr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.temp.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            temp: __go_clone_0_0,
        }
    }
}


impl Default for netErr {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(false)));
        Self {
            temp: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for netErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for netErr {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.temp.lock().unwrap().as_ref().cloned() }; let __right = { other.temp.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


impl netErr {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("net error (temp={})", (*self.temp.lock().unwrap().as_ref().unwrap())))))
    }

    pub fn temporary(&self) -> bool {
        return (*self.temp.lock().unwrap().as_ref().unwrap());
    }
}

impl StdError for netErr {}


impl TempError for netErr {
    fn temporary(&self) -> bool {
        netErr::temporary(self)
    }
    fn __go_clone_box_temp_error(&self) -> Box<dyn TempError + Send + Sync> {
        Box::new(self.clone()) as Box<dyn TempError + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_temp_error(&self, other: &(dyn TempError + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<netErr>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct netErrPtr(pub Arc<GoCell<Option<netErr>>>);

impl std::fmt::Display for netErrPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl TempError for netErrPtr {
    fn temporary(&self) -> bool {
        let __recv_ptr: *const netErr = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const netErr };
        let __recv = unsafe { &*__recv_ptr };
        netErr::temporary(__recv)
    }
    fn __go_clone_box_temp_error(&self) -> Box<dyn TempError + Send + Sync> {
        Box::new(self.clone()) as Box<dyn TempError + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_temp_error(&self, other: &(dyn TempError + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<netErrPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl TempError for syscall_Errno {
    fn temporary(&self) -> bool {
        <syscall_Errno>::temporary(self)
    }
    fn __go_clone_box_temp_error(&self) -> Box<dyn TempError + Send + Sync> {
        Box::new(self.clone()) as Box<dyn TempError + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_temp_error(&self, other: &(dyn TempError + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<syscall_Errno>() {
            false
        } else {
            false
        }
    }
}

impl Wrapper for fs_PathError {
    fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        <fs_PathError>::unwrap(self)
    }
    fn __go_clone_box_wrapper(&self) -> Box<dyn Wrapper + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wrapper + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wrapper(&self, other: &(dyn Wrapper + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<fs_PathError>() {
            false
        } else {
            false
        }
    }
}

impl Wrapper for os_LinkError {
    fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        <os_LinkError>::unwrap(self)
    }
    fn __go_clone_box_wrapper(&self) -> Box<dyn Wrapper + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wrapper + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wrapper(&self, other: &(dyn Wrapper + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<os_LinkError>() {
            false
        } else {
            false
        }
    }
}

impl Wrapper for os_SyscallError {
    fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        <os_SyscallError>::unwrap(self)
    }
    fn __go_clone_box_wrapper(&self) -> Box<dyn Wrapper + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wrapper + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wrapper(&self, other: &(dyn Wrapper + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<os_SyscallError>() {
            false
        } else {
            false
        }
    }
}

impl Wrapper for strconv::atoi::NumError {
    fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        <strconv::atoi::NumError>::unwrap(self)
    }
    fn __go_clone_box_wrapper(&self) -> Box<dyn Wrapper + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wrapper + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wrapper(&self, other: &(dyn Wrapper + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<strconv::atoi::NumError>() {
            false
        } else {
            false
        }
    }
}

pub fn fetch(i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    { let _switch_val = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == (0) {
            return Arc::new(GoCell::new(None));
        } else if _switch_val == (1) {
            return Arc::new(GoCell::new(Some(Arc::new(netErr { temp: Arc::new(GoCell::new(Some(true))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>)));
        } else if _switch_val == (2) {
            return Arc::new(GoCell::new(Some(go_error_wrap(format!("wrapped: {}", match { let __err_handle = Arc::new(GoCell::new(Some(Arc::new(netErr { temp: Arc::new(GoCell::new(Some(false))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() }), vec![{ let __err_handle = Arc::new(GoCell::new(Some(Arc::new(netErr { temp: Arc::new(GoCell::new(Some(false))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }]))));
        } else if _switch_val == (3) {
            let (_, mut err) = strconv::atoi(Arc::new(GoCell::new(Some("x1".to_string()))));
            return { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
        }
    }
    { let __err_source = { let __field = io::ErrUnexpectedEOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x < __tmp_y } {
        let mut err = fetch(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        let mut te: Arc<GoCell<Option<Box<dyn TempError + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let mut w: Arc<GoCell<Option<Box<dyn Wrapper + Send + Sync>>>> = Arc::new(GoCell::new(None));
        if (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(typed_val) = __as_err.downcast_ref::<netErr>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn TempError + Send + Sync>)))); } else if let Some(typed_val) = __as_err.downcast_ref::<syscall_Errno>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn TempError + Send + Sync>)))); } if __as_found.is_some() { break; } } match __as_found { Some(__as_value) => { let __as_inner = __as_value.lock().unwrap().take(); *te.lock().unwrap() = __as_inner; true } None => false } }))).lock().unwrap().as_ref().unwrap()) {
        println!("{} {} {}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "temporary:".to_string()), format!("{}", { let __recv = (*te.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.temporary(); __result }));
    } else if (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(typed_val) = __as_err.downcast_ref::<fs_PathError>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Wrapper + Send + Sync>)))); } else if let Some(typed_val) = __as_err.downcast_ref::<os_LinkError>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Wrapper + Send + Sync>)))); } else if let Some(typed_val) = __as_err.downcast_ref::<os_SyscallError>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Wrapper + Send + Sync>)))); } else if let Some(typed_val) = __as_err.downcast_ref::<strconv::atoi::NumError>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Wrapper + Send + Sync>)))); } if __as_found.is_some() { break; } } match __as_found { Some(__as_value) => { let __as_inner = __as_value.lock().unwrap().take(); *w.lock().unwrap() = __as_inner; true } None => false } }))).lock().unwrap().as_ref().unwrap()) {
        println!("{} {} {}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "wraps:".to_string()), format!("{}", { let __text = match { let __recv = (*w.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.unwrap(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    } else {
        println!("{} {} {}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = io::ErrUnexpectedEOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let (_, mut err) = os::open("/nonexistent/go2rust/file".to_string());
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = os::ErrNotExist().clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for netErr {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
