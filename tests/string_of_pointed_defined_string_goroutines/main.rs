#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;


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

#[derive(Debug)]
pub struct code_(pub Arc<GoCell<Option<String>>>);

impl Clone for code_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        code_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for code_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for code_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for code_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for code_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for code_ {}

impl Ord for code_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for code_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for code_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for code_ {
    type Output = code_;
    fn add(self, other: Self) -> code_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        code_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for code_ {
    type Output = code_;
    fn add(self, other: String) -> code_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        code_(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for code_ {
    type Output = code_;
    fn add(self, other: &str) -> code_ {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        code_(Arc::new(GoCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone)]
pub struct item {
    pub name: Arc<GoCell<Option<code_>>>,
}

impl item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for item {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(code_(Arc::new(GoCell::new(Some(String::new())))))));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) static current_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<code_>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *current_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
}


impl code_ {
    /// Text is written for a nil receiver too.
    pub fn text(&self) -> Arc<GoCell<Option<String>>> {
        if false {
        return Arc::new(GoCell::new(Some("none".to_string())));
    }
        Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()).clone())))
    }
}

pub fn upper(p: Arc<GoCell<Option<code_>>>) -> Arc<GoCell<Option<String>>> {
    strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_value = (*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone(); __arg_value }))))
}

/// string(*p) of a pointer to a defined string type reads the string the
/// pointer's variable holds (#552).
fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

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
    let mut c = Arc::new(GoCell::new(Some(code_(Arc::new(GoCell::new(Some("x".to_string())))))));
    let mut p = c.clone();
    println!("{} {} {} {}", format!("{}", (*Arc::new(GoCell::new(Some((*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())), format!("{}", format!("{}{}", (*Arc::new(GoCell::new(Some((*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap()), "!".to_string())), format!("{}", { let __tmp_x = (*Arc::new(GoCell::new(Some((*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "x".to_string(); __tmp_x == __tmp_y }), format!("{}", ({ let __len = (*Arc::new(GoCell::new(Some((*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap()).len(); __len })));
    println!("{} {} {}", format!("{}", (*{ let __recv = c.clone(); let __recv_ptr: *const code_ = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const code_ }; let __result = unsafe { &*__recv_ptr }.text(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_code__text(p.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*upper(p.clone()).lock().unwrap().as_ref().unwrap())));
    let mut none: Arc<GoCell<Option<code_>>> = Arc::new(GoCell::new(None));
    println!("{}", format!("{}", (*__go_nil_recv_code__text(none.clone()).lock().unwrap().as_ref().unwrap())));
    let mut it = Arc::new(GoCell::new(Some(item { name: Arc::new(GoCell::new(Some(code_(Arc::new(GoCell::new(Some("field".to_string()))))))), ..Default::default() })));
    let mut q = { let __field_address = (*it.lock().unwrap().as_ref().unwrap()).name.clone(); __field_address };
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some((*(*q.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some((*(*q.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap()).as_bytes().to_go_slice()))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    let mut g = Arc::new(GoCell::new(Some(code_(Arc::new(GoCell::new(Some("global".to_string())))))));
    { let new_val = g.clone().clone(); *current_1.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", (*Arc::new(GoCell::new(Some((*(*{ let __global_ptr = (*current_1.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())));
    { let new_val = code_(Arc::new(GoCell::new(Some("y".to_string())))); *p.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some((*(*p.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn __go_nil_recv_code__text(c: Arc<GoCell<Option<code_>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*c.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("none".to_string())));
    }
    Arc::new(GoCell::new(Some((*(*c.clone().lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone())))
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
