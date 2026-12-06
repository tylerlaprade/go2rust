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

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}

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

struct GoPointerError<T> {
    handle: Arc<GoCell<Option<T>>>,
}

impl<T> GoPointerError<T> {
    fn new(handle: Arc<GoCell<Option<T>>>) -> Self { Self { handle } }
}

impl<T: std::fmt::Display> std::fmt::Display for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.handle.lock().unwrap();
        match guard.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => Ok(()),
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Debug for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl<T: std::fmt::Display + Send + Sync + 'static> std::error::Error for GoPointerError<T> {}

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    std::any::type_name_of_val(val)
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
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<codeError>(), target.downcast_ref::<codeError>()) { return Arc::ptr_eq(&__a.code, &__b.code); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<codeError>>(), target.downcast_ref::<GoPointerError<codeError>>()) { return Arc::ptr_eq(&__a.handle, &__b.handle); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<GoPointerError<codeError>>(), target.downcast_ref::<codeError>()) { return __a.handle.lock().unwrap().as_ref().map_or(false, |__a| Arc::ptr_eq(&__a.code, &__b.code)); }
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<codeError>(), target.downcast_ref::<GoPointerError<codeError>>()) { return __b.handle.lock().unwrap().as_ref().map_or(false, |__b| Arc::ptr_eq(&__a.code, &__b.code)); }
    false
}

#[derive(Debug, Clone)]
pub struct codeError {
    pub code: Arc<GoCell<Option<i64>>>,
}

impl codeError {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.code.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            code: __go_clone_0_0,
        }
    }
}


impl Default for codeError {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            code: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for codeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}


impl codeError {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("code {}", (*self.code.lock().unwrap().as_ref().unwrap())))))
    }
}

impl StdError for codeError {}


fn main() {
    go_install_panic_exit();
    ::io::__go_init_all();

    let mut errs = GoChannel::<Option<Arc<dyn StdError + Send + Sync>>>::new_buffered(4 as usize);
    { let __send_chan = &errs; let __send_value = { let __err_handle = io::EOF.clone(); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; __send_chan.send(__send_value); }
    { let __send_chan = &errs; let __send_value = { let __err_handle = Arc::new(GoCell::new(Some(go_error_wrap(format!("reading header: {}", match { let __err_handle = { let __err_source = { let __field = io::ErrUnexpectedEOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() }), vec![{ let __err_handle = { let __err_source = { let __field = io::ErrUnexpectedEOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }])))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; __send_chan.send(__send_value); }
    { let __send_chan = &errs; let __send_value = { let __err_handle = Arc::new(GoCell::new(Some(Arc::new(codeError { code: Arc::new(GoCell::new(Some(404))), ..Default::default() }) as Arc<dyn StdError + Send + Sync>))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; __send_chan.send(__send_value); }
    { let __send_chan = &errs; let __send_value = None; __send_chan.send(__send_value); }
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = Arc::new(GoCell::new(errs.recv().unwrap_or_default())); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = { let __field = io::EOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", { let __left = Arc::new(GoCell::new(go_errors_unwrap({ let __err_handle = Arc::new(GoCell::new(errs.recv().unwrap_or_default())); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }))).clone(); let __right = io::ErrUnexpectedEOF.clone(); let __same_handle = Arc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.lock().unwrap(); let __right_guard = __right.lock().unwrap(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r) || go_error_value_eq(__l, __r), (None, None) => true, _ => false } }; __eq }));
    let mut ce: Arc<GoCell<Option<codeError>>> = Arc::new(GoCell::new(None));
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = Arc::new(GoCell::new(errs.recv().unwrap_or_default())); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(__as_pointer) = __as_err.downcast_ref::<GoPointerError<codeError>>() { __as_found = Some(__as_pointer.handle.clone()); break; } if let Some(__as_value) = __as_err.downcast_ref::<codeError>() { __as_found = Some(Arc::new(GoCell::new(Some(__as_value.clone())))); break; } } match __as_found { Some(new_val) => { ce = new_val; true } None => false } }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*ce.lock().unwrap().as_ref().unwrap()).code.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    print!("{} {}\n", format!("{}", { let __err = { let __err_handle = Arc::new(GoCell::new(errs.recv().unwrap_or_default())); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; let __type_name: &'static str = match __err.as_ref() { None => "<nil>", Some(__e) => if __e.downcast_ref::<codeError>().is_some() { "*main.codeError" } else if let Some(__wrap) = __e.downcast_ref::<GoWrapError>() { if __wrap.many { "*errors.joinError" } else { "*fmt.wrapError" } } else { "*errors.errorString" } }; __type_name }), format!("{}", "<nil>".to_string()));
    { let __send_chan = &errs; let __send_value = { let __err_handle = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("last".to_string()))))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; __send_chan.send(__send_value); }
    print!("{}\n", { let __err = { let __err_handle = Arc::new(GoCell::new(errs.recv().unwrap_or_default())); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }; let __type_name: &'static str = match __err.as_ref() { None => "<nil>", Some(__e) => if __e.downcast_ref::<codeError>().is_some() { "*main.codeError" } else if let Some(__wrap) = __e.downcast_ref::<GoWrapError>() { if __wrap.many { "*errors.joinError" } else { "*fmt.wrapError" } } else { "*errors.errorString" } }; __type_name });
}

impl GoValueClone for codeError {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
