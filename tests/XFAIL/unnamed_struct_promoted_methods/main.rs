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


fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct2>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct4>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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
    if val.is::<AnonymousStruct2>() { return "struct { *main.Counter }" }
    if val.is::<AnonymousStruct4>() { return "struct { main.Counter }" }
    std::any::type_name_of_val(val)
}

#[derive(Debug)]
pub struct Celsius(pub Arc<GoCell<Option<f64>>>);

impl Clone for Celsius {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Celsius(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Celsius {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Celsius {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Celsius {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<f64> for Celsius {
    fn eq(&self, other: &f64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Celsius {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<f64> for Celsius {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Celsius> for f64 {
    fn eq(&self, other: &Celsius) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Celsius> for f64 {
    fn partial_cmp(&self, other: &Celsius) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Celsius {
    type Output = Celsius;
    fn add(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<f64> for Celsius {
    type Output = Celsius;
    fn add(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Celsius> for f64 {
    type Output = Celsius;
    fn add(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Celsius {
    type Output = Celsius;
    fn sub(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<f64> for Celsius {
    type Output = Celsius;
    fn sub(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Celsius> for f64 {
    type Output = Celsius;
    fn sub(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Celsius {
    type Output = Celsius;
    fn mul(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<f64> for Celsius {
    type Output = Celsius;
    fn mul(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Celsius> for f64 {
    type Output = Celsius;
    fn mul(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Celsius {
    type Output = Celsius;
    fn div(self, other: Self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<f64> for Celsius {
    type Output = Celsius;
    fn div(self, other: f64) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Celsius> for f64 {
    type Output = Celsius;
    fn div(self, other: Celsius) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Neg for Celsius {
    type Output = Celsius;
    fn neg(self) -> Celsius {
        Celsius(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}


#[derive(Debug, Clone)]
pub struct Counter {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl Counter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for Counter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Counter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Counter {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Valuer: std::fmt::Display + Any {
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool;
    fn value(&self) -> i64;
}

impl Clone for Box<dyn Valuer + Send + Sync> {
    fn clone(&self) -> Self {
        Valuer::__go_clone_box_valuer(self.as_ref())
    }
}

pub trait Incer: std::fmt::Display + Any {
    fn __go_clone_box_incer(&self) -> Box<dyn Incer + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_incer(&self, other: &(dyn Incer + Send + Sync)) -> bool;
    fn inc(&mut self);
    fn value(&self) -> i64;
}

impl Clone for Box<dyn Incer + Send + Sync> {
    fn clone(&self) -> Self {
        Incer::__go_clone_box_incer(self.as_ref())
    }
}

#[derive(Clone)]
pub struct IncerAsValuer(pub Box<dyn Incer + Send + Sync>);

impl std::fmt::Display for IncerAsValuer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Valuer for IncerAsValuer {
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Valuer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Incer + Send + Sync>>()) {
            return (*self.0).__go_eq_incer(__other.as_ref());
        }
        if Valuer::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Valuer from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_valuer(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn value(&self) -> i64 {
        (*self.0).value()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Box_ {
    pub counter: Arc<GoCell<Option<Counter>>>,
}

impl Box_ {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.counter.clone();
        Self {
            counter: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Box_ {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.counter.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Celsius {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{:.1}°C", (*Arc::new(GoCell::new(Some((*self.0.lock().unwrap().as_ref().unwrap()) as f64))).lock().unwrap().as_ref().unwrap())))))
    }
}

impl Counter {
    pub fn inc(&mut self) {
        { let __target = self.n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }

    pub fn value(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("counter".to_string())))
    }
}

impl Incer for Counter {
    fn inc(&mut self) {
        Counter::inc(self)
    }
    fn value(&self) -> i64 {
        Counter::value(self)
    }
    fn __go_clone_box_incer(&self) -> Box<dyn Incer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Incer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_incer(&self, other: &(dyn Incer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Counter>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct CounterPtr(pub Arc<GoCell<Option<Counter>>>);

impl std::fmt::Display for CounterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Incer for CounterPtr {
    fn inc(&mut self) {
        let __recv_ptr: *mut Counter = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Counter };
        let __recv = unsafe { &mut *__recv_ptr };
        Counter::inc(__recv)
    }
    fn value(&self) -> i64 {
        let __recv_ptr: *const Counter = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter };
        let __recv = unsafe { &*__recv_ptr };
        Counter::value(__recv)
    }
    fn __go_clone_box_incer(&self) -> Box<dyn Incer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Incer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_incer(&self, other: &(dyn Incer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<CounterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Valuer for Counter {
    fn value(&self) -> i64 {
        Counter::value(self)
    }
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Valuer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Counter>() {
            self == __other
        } else {
            false
        }
    }
}

impl Valuer for CounterPtr {
    fn value(&self) -> i64 {
        let __recv_ptr: *const Counter = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Counter };
        let __recv = unsafe { &*__recv_ptr };
        Counter::value(__recv)
    }
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Valuer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<CounterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Box_ {
    pub fn inc(&mut self) {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.inc()
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }

    pub fn value(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.value()
    }
}

impl Incer for Box_ {
    fn inc(&mut self) {
        Box_::inc(self)
    }
    fn value(&self) -> i64 {
        Box_::value(self)
    }
    fn __go_clone_box_incer(&self) -> Box<dyn Incer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Incer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_incer(&self, other: &(dyn Incer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Box_>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct Box_Ptr(pub Arc<GoCell<Option<Box_>>>);

impl std::fmt::Display for Box_Ptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Incer for Box_Ptr {
    fn inc(&mut self) {
        let __recv_ptr: *mut Box_ = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box_ };
        let __recv = unsafe { &mut *__recv_ptr };
        Box_::inc(__recv)
    }
    fn value(&self) -> i64 {
        let __recv_ptr: *const Box_ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_ };
        let __recv = unsafe { &*__recv_ptr };
        Box_::value(__recv)
    }
    fn __go_clone_box_incer(&self) -> Box<dyn Incer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Incer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_incer(&self, other: &(dyn Incer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Box_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Valuer for Box_ {
    fn value(&self) -> i64 {
        Box_::value(self)
    }
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Valuer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Box_>() {
            false
        } else {
            false
        }
    }
}

impl Valuer for Box_Ptr {
    fn value(&self) -> i64 {
        let __recv_ptr: *const Box_ = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Box_ };
        let __recv = unsafe { &*__recv_ptr };
        Box_::value(__recv)
    }
    fn __go_clone_box_valuer(&self) -> Box<dyn Valuer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Valuer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_valuer(&self, other: &(dyn Valuer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Box_Ptr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn pair() -> Arc<GoCell<Option<Box_>>> {
    Arc::new(GoCell::new(Some(Box_ {
        counter: Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(41))), ..Default::default() }))).clone(),
        ..Default::default()
    })))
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

    let mut s: Arc<GoCell<Option<fmt_Stringer>>> = Arc::new(GoCell::new(Some(AnonymousStruct1 { celsius: Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(21.5))))))) })));
    println!("{} {}", format!("{}", (*(*s.lock().unwrap().as_ref().unwrap()).string().lock().unwrap().as_ref().unwrap())), format!("{}", match s.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    let mut c = Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(0))) })));
    let mut i: Arc<GoCell<Option<Box<dyn Incer + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(AnonymousStruct2 { counter: c.clone() }) as Box<dyn Incer + Send + Sync>)));
    { let __recv = i.clone(); let __recv_ptr: *mut Box<dyn Incer + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Incer + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.inc(); __result };
    { let __recv = i.clone(); let __recv_ptr: *mut Box<dyn Incer + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Incer + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.inc(); __result };
    println!("{} {}", format!("{}", { let __recv = (*i.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(); __result }), format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", {
        let __recv = pair();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).value();
        __result
    }), format!("{}", (*{
        let __recv = pair();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).label();
        __result
    }.lock().unwrap().as_ref().unwrap())));
    let mut p = Arc::new(GoCell::new(Some(AnonymousStruct3 { counter: Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(5))), ..Default::default() }))), tag: Arc::new(GoCell::new(Some("t".to_string()))) })));
    let mut j: Arc<GoCell<Option<Box<dyn Incer + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Incer + Send + Sync>)));
    { let __recv = j.clone(); let __recv_ptr: *mut Box<dyn Incer + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Incer + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.inc(); __result };
    println!("{} {}", format!("{}", { let __recv = (*j.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.value(); __result }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).tag.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(AnonymousStruct4 { counter: Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))) }) as Box<dyn Any + Send + Sync>)));
    let mut b: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(AnonymousStruct2 { counter: Arc::new(GoCell::new(Some(Counter { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))).clone() }) as Box<dyn Any + Send + Sync>)));
    let (_, mut aIs) = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Box_>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Valuer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Counter>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Valuer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Box_Ptr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Valuer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<CounterPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Valuer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Box_>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(Box_Ptr(typed_val.clone())) as Box<dyn Valuer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Counter>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(CounterPtr(typed_val.clone())) as Box<dyn Valuer + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Valuer + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Valuer + Send + Sync>>)), false)
        }
    });
    let (_, mut bIs) = ({
        let val = b.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Box_>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<CounterPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Box_Ptr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Counter>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(CounterPtr(typed_val.clone())) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Box_>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(Box_Ptr(typed_val.clone())) as Box<dyn Incer + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Incer + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Incer + Send + Sync>>)), false)
        }
    });
    let (_, mut aInc) = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Box_>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<CounterPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Box_Ptr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Counter>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(CounterPtr(typed_val.clone())) as Box<dyn Incer + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Box_>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(Box_Ptr(typed_val.clone())) as Box<dyn Incer + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Incer + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Incer + Send + Sync>>)), false)
        }
    });
    println!("{} {} {} {}", format!("{}", aIs), format!("{}", bIs), format!("{}", aInc), format!("{}", strings::contains(Arc::new(GoCell::new(Some({ let __arg_value = format!("{}", { let __type_name = match b.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }); __arg_value }))), Arc::new(GoCell::new(Some("*main.Counter".to_string()))))));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub celsius: Arc<GoCell<Option<Celsius>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.celsius.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            celsius: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.celsius.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.string()
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Celsius(Arc::new(GoCell::new(Some(0.0)))))));
        Self {
            celsius: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.celsius.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct2 {
    pub counter: Arc<GoCell<Option<Counter>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.counter.clone();
        Self {
            counter: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct2 {
    pub fn inc(&mut self) {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.inc()
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }

    pub fn value(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.value()
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.counter.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct3 {
    pub counter: Arc<GoCell<Option<Counter>>>,
    pub tag: Arc<GoCell<Option<String>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.counter.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.tag.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            counter: __go_clone_0_0,
            tag: __go_clone_1_0,
        }
    }
}

impl AnonymousStruct3 {
    pub fn inc(&mut self) {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.inc()
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }

    pub fn value(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.value()
    }
}


impl Default for AnonymousStruct3 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Counter::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            counter: __go_default_0_0,
            tag: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.counter.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.tag.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct4 {
    pub counter: Arc<GoCell<Option<Counter>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.counter.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            counter: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct4 {
    pub fn inc(&mut self) {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.inc()
    }

    pub fn label(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.label()
    }

    pub fn value(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.counter.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.value()
    }
}


impl Default for AnonymousStruct4 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Counter::default())));
        Self {
            counter: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.counter.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl GoValueClone for Counter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Box_ {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
