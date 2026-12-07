#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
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

/// The Go func value a func-typed expression holds, or None for a nil func.
/// A copy of a func value is a clone of the same closure.
trait GoFuncValue {
    type Func: ?Sized;
    fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>>;
}

macro_rules! impl_go_func_value {
    ($(($($arg:ident),*)),* $(,)?) => { $(
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { Some(self.clone()) }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.clone() }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<GoCell<Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>>>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.lock().unwrap().clone() }
        }
    )* };
}
impl_go_func_value!((), (A0), (A0, A1), (A0, A1, A2), (A0, A1, A2, A3), (A0, A1, A2, A3, A4), (A0, A1, A2, A3, A4, A5), (A0, A1, A2, A3, A4, A5, A6), (A0, A1, A2, A3, A4, A5, A6, A7), (A0, A1, A2, A3, A4, A5, A6, A7, A8), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11));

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
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target)),
        _ => false,
    }
}

#[derive(Debug, Clone)]
pub struct Request {
    pub path: Arc<GoCell<Option<String>>>,
    pub method: Arc<GoCell<Option<String>>>,
    pub header: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>,
}

impl Request {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.path.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.method.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.header.clone();
        Self {
            path: __go_clone_0_0,
            method: __go_clone_1_0,
            header: __go_clone_2_0,
        }
    }
}


impl Default for Request {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            path: __go_default_0_0,
            method: __go_default_1_0,
            header: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.path.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.method.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_map(&self.header));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Clone)]
pub struct Response {
    pub status: Arc<GoCell<Option<i64>>>,
    pub body: Arc<GoCell<Option<strings::builder::Builder>>>,
}

impl Response {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.status.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.body.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            status: __go_clone_0_0,
            body: __go_clone_1_0,
        }
    }
}


impl Default for Response {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            status: __go_default_0_0,
            body: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.status.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.body.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait Handler: std::fmt::Display + Any {
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool;
    fn serve(&mut self, __arg0: Arc<GoCell<Option<Response>>>, __arg1: Arc<GoCell<Option<Request>>>);
}

impl Clone for Box<dyn Handler + Send + Sync> {
    fn clone(&self) -> Self {
        Handler::__go_clone_box_handler(self.as_ref())
    }
}

pub type HandlerFunc = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>>>;

#[derive(Clone)]
pub struct HandlerFuncAsHandler(pub HandlerFunc);

impl std::fmt::Display for HandlerFuncAsHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<HandlerFuncAsHandler>")
    }
}

impl Handler for HandlerFuncAsHandler {
    fn serve(&mut self, __arg0: Arc<GoCell<Option<Response>>>, __arg1: Arc<GoCell<Option<Request>>>) {
        HandlerFuncMethods::serve(&self.0, __arg0.clone(), __arg1.clone())
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone())
    }
    fn __go_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }
    fn __go_eq_handler(&self, _other: &(dyn Handler + Send + Sync)) -> bool {
        false
    }
}


pub type Middleware = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync>>>>;


#[derive(Clone, Default)]
pub struct Router {
    pub routes: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>>>>>,
    pub mw: Arc<GoCell<Option<Vec<Middleware>>>>,
    pub hits: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
}

impl Router {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.routes.clone();
        let __go_clone_1_0 = { let __guard = self.mw.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.hits.clone();
        Self {
            routes: __go_clone_0_0,
            mw: __go_clone_1_0,
            hits: __go_clone_2_0,
        }
    }
}

impl std::fmt::Display for Router {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.routes));
        let __go_fmt_1 = format!("{}", { let __guard = self.mw.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("[{}]", std::iter::repeat("<func>").take(__v.len()).collect::<Vec<_>>().join(" ")), None => "[]".to_string() } });
        let __go_fmt_2 = format!("{}", format_map(&self.hits));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone)]
pub struct counter {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl counter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for counter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for counter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for counter {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub static ErrNotFound: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *ErrNotFound.lock().unwrap() = None;
    { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("not found".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *ErrNotFound.lock().unwrap() = new_val; }
}


pub trait HandlerFuncMethods {
    fn serve(&self, w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>);
}

impl HandlerFuncMethods for HandlerFunc {
    fn serve(&self, w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>) {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                w.clone(),
                r.clone()
            )
        };
    }
}

impl Router {
    pub fn handle(&mut self, method: Arc<GoCell<Option<String>>>, path: Arc<GoCell<Option<String>>>, h: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) {
        { let __map_key = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*method.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", " ".to_string()));
            __s.push_str(&format!("{}", { let __v = (*path.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        }; let __map_value = { let __iface_value = h.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) }; (*self.routes.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }

    pub fn handle_func(&mut self, method: Arc<GoCell<Option<String>>>, path: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>>>) {
        self.handle(
            Arc::new(GoCell::new(Some({ let __arg_holder = method.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some({ let __arg_holder = path.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })))) as Box<dyn Handler + Send + Sync>))),
        );
    }

    pub fn r#use(&mut self, m: Middleware) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.mw.clone(); let __append_value = Arc::new(GoCell::new({ let __func_value = (*m.lock().unwrap()).clone(); __func_value })); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.mw.lock().unwrap() = __slice_header; };
    }

    pub fn dispatch(&mut self, r: Arc<GoCell<Option<Request>>>) -> (Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let (mut h, mut ok) = { let __map = { let __map_holder = self.routes.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&{
    let mut __s = String::new();
    __s.push_str(&format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).method.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    __s.push_str(&format!("{}", " ".to_string()));
    __s.push_str(&format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    __s
})) { /* MAP_COMMA_OK */ Some(v) => ({ let __held = v.lock().unwrap().clone(); Arc::new(GoCell::new(__held)) }, true), None => (Default::default(), false) } };
        if !ok {
        return (
            Arc::new(GoCell::new(Some(Response { status: Arc::new(GoCell::new(Some(404))), ..Default::default() }))),
            { let __arg_value = Arc::new(GoCell::new(Some(go_error_wrap(format!("{} {}: {}", format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).method.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", match { let __err_handle = { let __err_source = ErrNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value } { Some(__wrapped) => format!("{}", __wrapped), None => "%!w(<nil>)".to_string() })), vec![{ let __err_handle = { let __err_source = ErrNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }])))); __arg_value }
        );
    }
        let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = (({ let __len = ({ let __len_target = { let __field = self.mw.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        { let __iface_handle = { let __f_holder = { let __seq = { let __seq_holder = self.mw.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(h.clone()) }.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *h.lock().unwrap() = __iface_value; };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        let mut w = Arc::new(GoCell::new(Some(Response { status: Arc::new(GoCell::new(Some(200))), ..Default::default() })));
        { let __recv = h.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.serve(w.clone(), r.clone()); __result };
        { let __map_holder = self.hits.clone(); let __key = { let __selector_holder = (*r.lock().unwrap().as_ref().unwrap()).path.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        return (w.clone(), Arc::new(GoCell::new(None)));
    }
}

impl counter {
    pub fn serve(&mut self, w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>) {
        { let __target = self.n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        (*{ let __field_address = (*w.lock().unwrap().as_ref().unwrap()).body.clone(); __field_address }.lock().unwrap().as_mut().unwrap()).write_string(Arc::new(GoCell::new(Some(format!("count={}", (*self.n.lock().unwrap().as_ref().unwrap()))))));
    }
}

impl Handler for counter {
    fn serve(&mut self, __arg0: Arc<GoCell<Option<Response>>>, __arg1: Arc<GoCell<Option<Request>>>) {
        counter::serve(self, __arg0, __arg1)
    }
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Handler + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<counter>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct counterPtr(pub Arc<GoCell<Option<counter>>>);

impl std::fmt::Display for counterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Handler for counterPtr {
    fn serve(&mut self, __arg0: Arc<GoCell<Option<Response>>>, __arg1: Arc<GoCell<Option<Request>>>) {
        let __recv_ptr: *mut counter = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut counter };
        let __recv = unsafe { &mut *__recv_ptr };
        counter::serve(__recv, __arg0, __arg1)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<counterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn new_router() -> Arc<GoCell<Option<Router>>> {
    Arc::new(GoCell::new(Some(Router { routes: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>>::from([])))), hits: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))), ..Default::default() })))
}

pub fn logging(prefix: Arc<GoCell<Option<String>>>, log: Arc<GoCell<Option<Vec<String>>>>) -> Middleware {
    let log_closure_clone = log.clone(); let prefix_closure_clone = prefix.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |next: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>| -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> {
        let mut next = Arc::new(GoCell::new((*next.lock().unwrap()).clone()));
        let log_closure_clone_closure_clone = log_closure_clone.clone(); let next_closure_clone = next.clone(); let prefix_closure_clone_closure_clone = prefix_closure_clone.clone(); return Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>| {
        { let new_val = { let __append_target = log_closure_clone_closure_clone.clone(); let __append_value = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*prefix_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", " ".to_string()));
            __s.push_str(&format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).method.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
            __s.push_str(&format!("{}", " ".to_string()));
            __s.push_str(&format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
            __s
        }; let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; let __cloned_val = { let __guard = new_val.lock().unwrap(); (*__guard).clone() }; *log_closure_clone_closure_clone.lock().unwrap() = __cloned_val; };
        { let __recv = next_closure_clone.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.serve(w.clone(), r.clone()); __result };
        { let new_val = { let __append_target = log_closure_clone_closure_clone.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{} done {}", format!("{}", { let __v = (*prefix_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*w.lock().unwrap().as_ref().unwrap()).status.clone(); __field }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; let __cloned_val = { let __guard = new_val.lock().unwrap(); (*__guard).clone() }; *log_closure_clone_closure_clone.lock().unwrap() = __cloned_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>))))) as Box<dyn Handler + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync>)));
}

pub fn auth(next: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> {
    let mut next = Arc::new(GoCell::new((*next.lock().unwrap()).clone()));
    let next_closure_clone = next.clone(); return Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>| {
        if { let __tmp_x = { let __map = { let __map_holder = (*r.lock().unwrap().as_ref().unwrap()).header.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"token".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }; let __tmp_y = "secret".to_string(); __tmp_x != __tmp_y } {
        { let new_val = 401; *(*w.lock().unwrap().as_ref().unwrap()).status.lock().unwrap() = Some(new_val); };
        { let __recv = (*w.lock().unwrap().as_ref().unwrap()).body.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some("denied".to_string())))); __result };
        return;
    }
        { let __recv = next_closure_clone.clone(); let __recv_ptr: *mut Box<dyn Handler + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Handler + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.serve(w.clone(), r.clone()); __result };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>))))) as Box<dyn Handler + Send + Sync>)));
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    let mut log: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    let mut rt = new_router();
    { let __method_args = (logging(Arc::new(GoCell::new(Some("A".to_string()))), log.clone()),); { let __recv = rt.clone(); let __recv_ptr: *mut Router = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Router }; let __result = unsafe { &mut *__recv_ptr }.r#use(__method_args.0); __result } };
    { let __recv = rt.clone(); let __recv_ptr: *mut Router = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Router }; let __result = unsafe { &mut *__recv_ptr }.r#use(
        Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>| -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> { auth(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync>))),
    ); __result };
    { let __recv = rt.clone(); let __recv_ptr: *mut Router = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Router }; let __result = unsafe { &mut *__recv_ptr }.handle_func(
        Arc::new(GoCell::new(Some("GET".to_string()))),
        Arc::new(GoCell::new(Some("/hello".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move |w: Arc<GoCell<Option<Response>>>, r: Arc<GoCell<Option<Request>>>| {
        { let __recv = (*w.lock().unwrap().as_ref().unwrap()).body.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some(format!("{}{}", "hello ".to_string(), { let __map = { let __map_holder = (*r.lock().unwrap().as_ref().unwrap()).header.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"user".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }))))); __result };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Response>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>))),
    ); __result };
    let mut c = Arc::new(GoCell::new(Some(counter { n: Arc::new(GoCell::new(Some(0))) })));
    { let __recv = rt.clone(); let __recv_ptr: *mut Router = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Router }; let __result = unsafe { &mut *__recv_ptr }.handle(Arc::new(GoCell::new(Some("POST".to_string()))), Arc::new(GoCell::new(Some("/count".to_string()))), Arc::new(GoCell::new(Some(Box::new(counterPtr(c.clone())) as Box<dyn Handler + Send + Sync>)))); __result };
    let mut reqs = Arc::new(GoCell::new(Some(vec![
        Arc::new(GoCell::new(Some(Request { path: Arc::new(GoCell::new(Some("/hello".to_string()))), method: Arc::new(GoCell::new(Some("GET".to_string()))), header: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("token".to_string(), Arc::new(GoCell::new(Some("secret".to_string())))), ("user".to_string(), Arc::new(GoCell::new(Some("ann".to_string()))))])))), ..Default::default() }))),
        Arc::new(GoCell::new(Some(Request { path: Arc::new(GoCell::new(Some("/hello".to_string()))), method: Arc::new(GoCell::new(Some("GET".to_string()))), header: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([])))), ..Default::default() }))),
        Arc::new(GoCell::new(Some(Request { path: Arc::new(GoCell::new(Some("/count".to_string()))), method: Arc::new(GoCell::new(Some("POST".to_string()))), header: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("token".to_string(), Arc::new(GoCell::new(Some("secret".to_string()))))])))), ..Default::default() }))),
        Arc::new(GoCell::new(Some(Request { path: Arc::new(GoCell::new(Some("/count".to_string()))), method: Arc::new(GoCell::new(Some("POST".to_string()))), header: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([("token".to_string(), Arc::new(GoCell::new(Some("secret".to_string()))))])))), ..Default::default() }))),
        Arc::new(GoCell::new(Some(Request { path: Arc::new(GoCell::new(Some("/missing".to_string()))), method: Arc::new(GoCell::new(Some("GET".to_string()))), header: Arc::new(GoCell::new(None)), ..Default::default() }))),
    ])));
    { let __range_holder = reqs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for r in __range_values.iter() {
        let (mut w, mut err) = { let __recv = rt.clone(); let __recv_ptr: *mut Router = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Router }; let __result = unsafe { &mut *__recv_ptr }.dispatch(r.clone()); __result };
        if (*Arc::new(GoCell::new(Some(go_errors_is({ let __err_handle = { let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }, { let __err_handle = { let __err_source = ErrNotFound.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }; let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value })))).lock().unwrap().as_ref().unwrap()) {
        println!("{} {}", format!("{}", (*{ let __field = (*w.lock().unwrap().as_ref().unwrap()).status.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        continue
    }
        { let __go_print_arg_1 = { let __recv = (*w.lock().unwrap().as_ref().unwrap()).body.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }; let __go_print_value = println!("{} {}", format!("{}", (*{ let __field = (*w.lock().unwrap().as_ref().unwrap()).status.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    } }
    println!("{}", format!("{}", (*strings::join(log.clone(), Arc::new(GoCell::new(Some("; ".to_string())))).lock().unwrap().as_ref().unwrap())));
    let mut paths = Arc::new(GoCell::new(Some(Vec::<String>::with_capacity(0))));
    for (p, n) in { let __range_holder = (*rt.lock().unwrap().as_ref().unwrap()).hits.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let n = Arc::new(GoCell::new(Some(n.lock().unwrap().as_ref().unwrap().clone())));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = paths.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}:{}", format!("{}", p), format!("{}", (*n.lock().unwrap().as_mut().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *paths.lock().unwrap() = __slice_header; };
    }
    sort::strings(paths.clone());
    println!("{} {}", format!("{}", format_slice(&paths)), format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Request {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Response {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Router {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for counter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
