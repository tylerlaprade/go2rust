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

fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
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

fn go_float_string(__value: f64, __single: bool) -> String {
    // The names are prefixed: this helper is at the crate root, where a Go
    // package variable of the same name would be a static it cannot shadow.
    if __value.is_nan() {
        return "NaN".to_string();
    }
    if __value.is_infinite() {
        return if __value < 0.0 { "-Inf".to_string() } else { "+Inf".to_string() };
    }
    let __sign = if __value.is_sign_negative() { "-" } else { "" };
    let __shortest = if __single { format!("{:e}", __value.abs() as f32) } else { format!("{:e}", __value.abs()) };
    let (__mantissa, __exponent_text) = __shortest.split_once('e').unwrap();
    let __digits: String = __mantissa.chars().filter(|__c| __c.is_ascii_digit()).collect();
    let __exponent: i32 = __exponent_text.parse().unwrap();
    if __exponent < -4 || __exponent >= 6 {
        let mut __text = String::from(__sign);
        __text.push_str(&__digits[..1]);
        if __digits.len() > 1 {
            __text.push('.');
            __text.push_str(&__digits[1..]);
        }
        __text.push('e');
        __text.push(if __exponent < 0 { '-' } else { '+' });
        __text.push_str(&format!("{:02}", __exponent.abs()));
        return __text;
    }
    if __exponent < 0 {
        return format!("{}0.{}{}", __sign, "0".repeat((-__exponent - 1) as usize), __digits);
    }
    let __whole = (__exponent + 1) as usize;
    if __digits.len() <= __whole {
        return format!("{}{}{}", __sign, __digits, "0".repeat(__whole - __digits.len()));
    }
    format!("{}{}.{}", __sign, &__digits[..__whole], &__digits[__whole..])
}

// A value inside a slice or a map prints as fmt prints it: a float through
// go_float_string, anything else through its Display. The element type may
// borrow, so it is recognized by name rather than by TypeId.
fn go_display_value<T: Display>(__value: &T) -> String {
    let __name = std::any::type_name::<T>();
    if __name == "f64" {
        // T is f64.
        return go_float_string(unsafe { *(__value as *const T as *const f64) }, false);
    }
    if __name == "f32" {
        // T is f32.
        return go_float_string(unsafe { *(__value as *const T as *const f32) } as f64, true);
    }
    __value.to_string()
}

/// Interface methods may name a parameter _ or leave the names out; the
/// types implementing them, and structs embedding the interface, forward
/// every argument.
pub trait Handler: std::fmt::Display + Any {
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool;
    fn handle(&mut self, _: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
    fn close(&mut self, _: Arc<GoCell<Option<bool>>>);
}

impl Clone for Box<dyn Handler + Send + Sync> {
    fn clone(&self) -> Self {
        Handler::__go_clone_box_handler(self.as_ref())
    }
}

pub trait Notifier: std::fmt::Display + Any {
    fn __go_clone_box_notifier(&self) -> Box<dyn Notifier + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_notifier(&self, other: &(dyn Notifier + Send + Sync)) -> bool;
    fn notify(&mut self, __arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>;
}

impl Clone for Box<dyn Notifier + Send + Sync> {
    fn clone(&self) -> Self {
        Notifier::__go_clone_box_notifier(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct upper {
    pub closed: Arc<GoCell<Option<i64>>>,
}

impl upper {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.closed.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            closed: __go_clone_0_0,
        }
    }
}


impl Default for upper {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            closed: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for upper {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.closed.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for upper {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.closed.lock().unwrap().as_ref().cloned() }; let __right = { other.closed.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct logged {
    pub handler: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>,
    pub log: Arc<GoCell<Option<Vec<String>>>>,
}

impl logged {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.handler.clone();
        let __go_clone_1_0 = { let __guard = self.log.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            handler: __go_clone_0_0,
            log: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for logged {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.handler.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.log));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct email {
    pub sent: Arc<GoCell<Option<Vec<String>>>>,
}

impl email {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.sent.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            sent: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for email {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.sent));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl upper {
    pub fn handle(&self, s: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        strings::repeat(strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))), Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
    }

    pub fn close(&mut self, __arg0: Arc<GoCell<Option<bool>>>) {
        { let __target = self.closed.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

impl Handler for upper {
    fn close(&mut self, __arg0: Arc<GoCell<Option<bool>>>) {
        upper::close(self, __arg0)
    }
    fn handle(&mut self, __arg0: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        upper::handle(self, __arg0, n)
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Handler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<upper>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct upperPtr(pub Arc<GoCell<Option<upper>>>);

impl std::fmt::Display for upperPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Handler for upperPtr {
    fn close(&mut self, __arg0: Arc<GoCell<Option<bool>>>) {
        let __recv_ptr: *mut upper = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut upper };
        let __recv = unsafe { &mut *__recv_ptr };
        upper::close(__recv, __arg0)
    }
    fn handle(&mut self, __arg0: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_upper_handle(self.0.clone(), __arg0, n)
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Handler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<upperPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl logged {
    pub fn handle(&mut self, s: Arc<GoCell<Option<String>>>, _: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.log.clone(); let __append_value = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.log.lock().unwrap() = __slice_header; };
        { let mut __recv = (*self.handler.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.handle(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(2)))); __result }
    }

    pub fn close(&self, _arg0: Arc<GoCell<Option<bool>>>) {
        let embedded = self.handler.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.close(_arg0)
    }
}

impl Handler for logged {
    fn close(&mut self, __arg0: Arc<GoCell<Option<bool>>>) {
        logged::close(self, __arg0)
    }
    fn handle(&mut self, __arg0: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        logged::handle(self, __arg0, n)
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Handler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<logged>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct loggedPtr(pub Arc<GoCell<Option<logged>>>);

impl std::fmt::Display for loggedPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Handler for loggedPtr {
    fn close(&mut self, __arg0: Arc<GoCell<Option<bool>>>) {
        let __recv_ptr: *mut logged = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut logged };
        let __recv = unsafe { &mut *__recv_ptr };
        logged::close(__recv, __arg0)
    }
    fn handle(&mut self, __arg0: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *mut logged = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut logged };
        let __recv = unsafe { &mut *__recv_ptr };
        logged::handle(__recv, __arg0, n)
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Handler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<loggedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl email {
    pub fn notify(&mut self, to: Arc<GoCell<Option<String>>>, _: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.sent.clone(); let __append_value = ({ let __v = (*to.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.sent.lock().unwrap() = __slice_header; };
        return Arc::new(GoCell::new(None));
    }
}

impl Notifier for email {
    fn notify(&mut self, __arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        email::notify(self, __arg0, __arg1)
    }
    fn __go_clone_box_notifier(&self) -> Box<dyn Notifier + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Notifier + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_notifier(&self, other: &(dyn Notifier + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<email>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct emailPtr(pub Arc<GoCell<Option<email>>>);

impl std::fmt::Display for emailPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Notifier for emailPtr {
    fn notify(&mut self, __arg0: Arc<GoCell<Option<String>>>, __arg1: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let __recv_ptr: *mut email = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut email };
        let __recv = unsafe { &mut *__recv_ptr };
        email::notify(__recv, __arg0, __arg1)
    }
    fn __go_clone_box_notifier(&self) -> Box<dyn Notifier + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Notifier + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_notifier(&self, other: &(dyn Notifier + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<emailPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut u = Arc::new(GoCell::new(Some(upper { closed: Arc::new(GoCell::new(Some(0))) })));
    let mut h: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(upperPtr(u.clone())) as Box<dyn Handler + Send + Sync>)));
    println!("{}", format!("{}", (*{ let __recv = h.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.handle(Arc::new(GoCell::new(Some("ab".to_string()))), Arc::new(GoCell::new(Some(3)))); __result }.lock().unwrap().as_ref().unwrap())));
    { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.close(Arc::new(GoCell::new(Some(true)))); __result };
    let mut l = {
        let __owner = Arc::new(GoCell::new(Some(logged { handler: Arc::new(GoCell::new(Some(Box::new(upperPtr(u.clone())) as Box<dyn Handler + Send + Sync>))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().handler.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(loggedPtr(l.clone())) as Box<dyn Handler + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *h.lock().unwrap() = __iface_value; };
    println!("{} {}", format!("{}", (*{ let __recv = h.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.handle(Arc::new(GoCell::new(Some("x".to_string()))), Arc::new(GoCell::new(Some(9)))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __slice_field = (*l.lock().unwrap().as_ref().unwrap()).log.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).log.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }));
    { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.close(Arc::new(GoCell::new(Some(false)))); __result };
    println!("{}", format!("{}", (*{ let __field = (*u.lock().unwrap().as_ref().unwrap()).closed.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut n: Arc<GoCell<Option<Box<dyn Notifier + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(emailPtr(Arc::new(GoCell::new(Some(email { sent: Default::default() }))).clone())) as Box<dyn Notifier + Send + Sync>)));
    println!("{} {}", format!("{}", { let __text = match { let __recv = n.clone(); let __recv_ptr: *mut Box<dyn Notifier + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Notifier + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.notify(Arc::new(GoCell::new(Some("a@b".to_string()))), Arc::new(GoCell::new(Some(1)))); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", format_slice_values(&(*(*({
        let val = n.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn Notifier + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<emailPtr>() {
                typed_val.0.clone()
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).lock().unwrap().as_ref().unwrap()).sent.lock().unwrap().as_ref().unwrap()).clone())));
}

pub fn __go_nil_recv_upper_handle(u: Arc<GoCell<Option<upper>>>, s: Arc<GoCell<Option<String>>>, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    strings::repeat(strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))), Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

impl GoValueClone for upper {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for logged {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for email {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
