#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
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
    let __float = __payload
        .downcast_ref::<f64>()
        .map(|__value| (format!("{:e}", __value), __value.to_string()))
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| (format!("{:e}", __value), __value.to_string())));
    if let Some((__scientific, __plain)) = __float {
        let Some((__digits, __exponent)) = __scientific.split_once('e') else {
            return __plain.replace("inf", "Inf").replacen("Inf", if __plain.starts_with('-') { "Inf" } else { "+Inf" }, 1);
        };
        let __exponent: i32 = __exponent.parse().unwrap();
        if (-4..6).contains(&__exponent) {
            return __plain;
        }
        return format!("{}e{}{:02}", __digits, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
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

#[derive(Debug, Clone, Default)]
struct GoReflectStructTag {
    raw: Arc<GoCell<Option<String>>>,
}

impl GoReflectStructTag {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let raw = (*self.raw.lock().unwrap().as_ref().unwrap()).clone();
        let key = (*key.lock().unwrap().as_ref().unwrap()).clone();
        Arc::new(GoCell::new(Some(go_reflect_tag_get(&raw, &key))))
    }
}

#[derive(Debug, Clone, Default)]
struct GoReflectField {
    name: Arc<GoCell<Option<String>>>,
    tag: Arc<GoCell<Option<GoReflectStructTag>>>,
}

#[derive(Debug, Clone, Default)]
struct GoReflectType {
    name: Arc<GoCell<Option<String>>>,
    kind: Arc<GoCell<Option<reflect_Kind>>>,
    elem: Arc<GoCell<Option<Box<GoReflectType>>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectField>>>>,
}

impl std::fmt::Display for GoReflectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for GoReflectType {
    fn eq(&self, other: &Self) -> bool {
        *self.name.lock().unwrap() == *other.name.lock().unwrap() &&
            *self.kind.lock().unwrap() == *other.kind.lock().unwrap()
    }
}

impl Eq for GoReflectType {}

impl GoReflectType {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some((*self.name.lock().unwrap().as_ref().unwrap()).clone())))
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.kind.clone()
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        let elem_guard = self.elem.lock().unwrap();
        let elem = elem_guard.as_ref().expect("reflect.Type.Elem requires an element type").as_ref().clone();
        Arc::new(GoCell::new(Some(elem)))
    }

    fn num_field(&self) -> i64 {
        self.fields.lock().unwrap().as_ref().unwrap().len() as i64
    }

    fn field(&self, index: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<GoReflectField>>> {
        let index = *index.lock().unwrap().as_ref().unwrap() as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }
}

type GoReflectBoolGetter = Box<dyn Fn() -> bool + Send + Sync>;
type GoReflectBoolSetter = Box<dyn FnMut(Arc<GoCell<Option<bool>>>) -> () + Send + Sync>;

#[derive(Clone)]
struct GoReflectValue {
    typ: Arc<GoCell<Option<GoReflectType>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectValue>>>>,
    bool_getter: Arc<GoCell<Option<GoReflectBoolGetter>>>,
    bool_setter: Arc<GoCell<Option<GoReflectBoolSetter>>>,
    unsupported: Option<&'static str>,
}

impl GoReflectValue {
    fn panic_if_unsupported(&self, op: &str) {
        if let Some(message) = self.unsupported {
            panic!("{}: {}", op, message);
        }
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Elem");
        Arc::new(GoCell::new(Some(self.clone())))
    }

    fn r#type(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        self.panic_if_unsupported("reflect.Value.Type");
        self.typ.clone()
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.panic_if_unsupported("reflect.Value.Kind");
        self.typ.lock().unwrap().as_ref().unwrap().kind()
    }

    fn field(&self, index: i64) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Field");
        let index = index as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }

    fn set<T>(&self, _value: T) {
        self.panic_if_unsupported("reflect.Value.Set");
        panic!("reflect.Value.Set requires typed lowering")
    }

    fn set_bool(&mut self, value: Arc<GoCell<Option<bool>>>) {
        self.panic_if_unsupported("reflect.Value.SetBool");
        let mut setter_guard = self.bool_setter.lock().unwrap();
        let setter = setter_guard.as_mut().expect("reflect.Value.SetBool requires a settable bool field");
        setter(value);
    }

    fn bool(&self) -> bool {
        self.panic_if_unsupported("reflect.Value.Bool");
        let getter_guard = self.bool_getter.lock().unwrap();
        let getter = getter_guard.as_ref().expect("reflect.Value.Bool requires a bool field");
        getter()
    }
}

fn go_reflect_tag_get(raw: &str, key: &str) -> String {
    let prefix = format!("{}:\"", key);
    let Some(start) = raw.find(&prefix) else {
        return String::new();
    };
    let rest = &raw[start + prefix.len()..];
    let mut value = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            value.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            break;
        } else {
            value.push(ch);
        }
    }
    value
}

pub type None = Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>;


pub type Result_ = Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>;


pub type Several = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>>>;


pub type Variadic = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>;


#[derive(Clone, Default)]
pub struct Node {
    pub next: Taking,
}

impl Node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.next.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            next: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub type Taking = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Node>>>) -> Arc<GoCell<Option<Vec<Node>>>> + Send + Sync>>>>;


pub type Generic__string = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>;


pub type Generic__int = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> i64 + Send + Sync>>>>;


pub type OnPointer = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>;


pub type Without = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<u8>>>) -> u16 + Send + Sync>>>>;


#[derive(Debug, Clone)]
pub struct Request {
    pub path: Arc<GoCell<Option<String>>>,
}

impl Request {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.path.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            path: __go_clone_0_0,
        }
    }
}


impl Default for Request {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            path: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.path.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait Handler: std::fmt::Display + Any {
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool;
    fn serve(&self, __arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, __arg1: Arc<GoCell<Option<Request>>>);
}

impl Clone for Box<dyn Handler + Send + Sync> {
    fn clone(&self) -> Self {
        Handler::__go_clone_box_handler(self.as_ref())
    }
}

pub type HandlerFunc = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>>>;

#[derive(Clone)]
pub struct HandlerFuncAsHandler(pub HandlerFunc);

impl std::fmt::Display for HandlerFuncAsHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<HandlerFuncAsHandler>")
    }
}

impl Handler for HandlerFuncAsHandler {
    fn serve(&self, __arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, __arg1: Arc<GoCell<Option<Request>>>) {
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


#[derive(Clone, Default)]
pub struct Embeds {
    pub several: Several,
}

impl Embeds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.several.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            several: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Embeds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait NoneMethods {
    fn m(&self);
}

impl NoneMethods for None {
    fn m(&self) {
        let mut __self = self.clone();
    }
}

pub trait Result_Methods {
    fn m(&self);
}

impl Result_Methods for Result_ {
    fn m(&self) {
        let mut __self = self.clone();
    }
}

pub trait SeveralMethods {
    fn alpha(&self, __arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
    fn beta(&self);
    fn hidden(&self);
}

impl SeveralMethods for Several {
    fn alpha(&self, __arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let mut __self = self.clone();
        Arc::new(GoCell::new(Some("alpha".to_string())))
    }

    fn beta(&self) {
        let mut __self = self.clone();
    }

    fn hidden(&self) {
        let mut __self = self.clone();
    }
}

pub trait VariadicMethods {
    fn call(&self, format: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>;
}

impl VariadicMethods for Variadic {
    fn call(&self, format: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(Arc::new(GoCell::new(Some({ let __arg_holder = format.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new(2i64) as Box<dyn Any + Send + Sync>]))))
        }
    }
}

pub trait TakingMethods {
    fn m(&self);
}

impl TakingMethods for Taking {
    fn m(&self) {
        let mut __self = self.clone();
    }
}

pub trait Generic__intMethods {
    fn twice(&self, x: Arc<GoCell<Option<i64>>>) -> i64;
}

impl Generic__intMethods for Generic__int {
    fn twice(&self, x: Arc<GoCell<Option<i64>>>) -> i64 {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> i64 + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_value = {
                    let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> i64 + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
                    (__f)(
                        Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                        Arc::new(GoCell::new(None))
                    )
                }; __arg_value }))),
                Arc::new(GoCell::new(None))
            )
        }
    }
}

pub trait Generic__stringMethods {
    fn twice(&self, x: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>>;
}

impl Generic__stringMethods for Generic__string {
    fn twice(&self, x: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                {
                    let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
                    (__f)(
                        Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                        Arc::new(GoCell::new(None))
                    )
                },
                Arc::new(GoCell::new(None))
            )
        }
    }
}

pub trait OnPointerMethods {
    fn m(&self);
}

impl OnPointerMethods for OnPointer {
    fn m(&self) {
    }
}

pub trait HandlerFuncMethods {
    fn serve(&self, w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, r: Arc<GoCell<Option<Request>>>);
}

impl HandlerFuncMethods for HandlerFunc {
    fn serve(&self, w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, r: Arc<GoCell<Option<Request>>>) {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                w.clone(),
                r.clone()
            )
        };
    }
}

impl Embeds {
    pub fn alpha(&self, __arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.several.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.alpha(__arg0)
    }

    pub fn beta(&self) {
        // Forward to embedded type's method
        let embedded = self.several.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.beta()
    }

    pub fn hidden(&self) {
        // Forward to embedded type's method
        let embedded = self.several.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.hidden()
    }
}

pub fn show___none() {
    let mut t = reflect::type_for::<Arc<dyn Fn() -> () + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_1_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___result() {
    let mut t = reflect::type_for::<Arc<dyn Fn() -> i64 + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_2_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___several() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_3: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_3_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_3_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_3.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___variadic() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_4: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_4_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_4_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_4.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___taking() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Node>>>) -> Arc<GoCell<Option<Vec<Node>>>> + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_5: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_5_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_5_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_5.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___generic_string() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_6: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_6_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_6_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_6.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___on_pointer() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_7: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_7_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_7_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_7.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___without() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<u8>>>) -> u16 + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_8: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_8_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_8_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_8.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn show___handler_func() {
    let mut t = reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>();
    print!("{}{}{}{}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", " variadic ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).is_variadic()), format!("{}", " in".to_string()));
    let mut __rf_done_9: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = (*t.lock().unwrap().as_ref().unwrap()).ins(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_9_0: Arc<GoCell<Option<reflect_Type>>>| -> bool {
        let mut r#in = Arc::new(GoCell::new(Some({ let __v = (*__rf_param_9_0.lock().unwrap().as_ref().unwrap()).clone(); __v })));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", match r#in.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<reflect_Type>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_9.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    print!("{}", format!("{}", " out".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_out(); __range_len }) as i64) {
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", format!("{}", (*((*t.lock().unwrap().as_ref().unwrap()).out(Arc::new(GoCell::new(Some(i))))).lock().unwrap().as_ref().unwrap()))));
    }
    print!("{}", format!("{}", " methods".to_string()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()), format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
    println!();
}

pub fn convert___none__func0_0() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn() -> () + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn() -> () + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___result__func0_1() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn() -> i64 + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn() -> i64 + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___result__func0_1_2() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn() -> i64 + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___result___none() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn() -> i64 + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn() -> () + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___several__func4_3() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___several__func4_2() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___variadic__func2_1() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___variadic__func2_1_2() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___generic_int__func2_1() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> i64 + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Vec<i64>>>>) -> i64 + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___handler_func__func2_0() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>(), reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

pub fn convert___handler_func___handler() {
    let (mut a, mut b) = (reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Request>>>) -> () + Send + Sync>>(), reflect::type_for::<Box<dyn Handler + Send + Sync>>());
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", match a.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "and".to_string()), format!("{}", match b.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "convertible".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).convertible_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).convertible_to(a.clone())), format!("{}", "assignable".to_string()), format!("{}", (*a.lock().unwrap().as_ref().unwrap()).assignable_to(b.clone())), format!("{}", (*b.lock().unwrap().as_ref().unwrap()).assignable_to(a.clone())));
}

fn main() {
    go_install_panic_exit();
    ::io::__go_init_all();

    show___none();
    show___result();
    show___several();
    show___variadic();
    show___taking();
    show___generic_string();
    show___on_pointer();
    show___without();
    show___handler_func();
    convert___none__func0_0();
    convert___result__func0_1();
    convert___result__func0_1_2();
    convert___result___none();
    convert___several__func4_3();
    convert___several__func4_2();
    convert___variadic__func2_1();
    convert___variadic__func2_1_2();
    convert___generic_int__func2_1();
    convert___handler_func__func2_0();
    convert___handler_func___handler();
    let mut variadic = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
    println!("{}", format!("{}", { let __seq = { let __seq_holder = (*variadic.lock().unwrap().as_ref().unwrap()).call(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    println!("{}", format!("{}", { let __seq = { let __seq_holder = {
        let __recv = (*variadic.lock().unwrap().as_ref().unwrap()).method_by_name("Call".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    println!("{}", format!("{}", { let __text = match ({
        let __f_holder = { let val = {
            let __recv = (*variadic.lock().unwrap().as_ref().unwrap()).convert(reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone(); let guard = val.lock().unwrap(); match guard.as_ref() { Some(any_val) => any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>>().expect("type assertion failed").clone(), None => panic!("type assertion on nil interface") } };
        (|__f_arg0, __f_arg1| {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().expect("call of nil function").clone();
            let __f_result = (*__f)(__f_arg0, __f_arg1);
            __f_result
        })(Arc::new(GoCell::new(Some("%d".to_string()))), Arc::new(GoCell::new(Some(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new(2i64) as Box<dyn Any + Send + Sync>, Box::new(3i64) as Box<dyn Any + Send + Sync>]))))
    }).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut made = ({ let val = {
        let __recv = reflect::make_func(reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync>>(), Arc::new(GoCell::new(Some(Arc::new(move |r#in: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        let mut r#in = Arc::new(GoCell::new((*r#in.lock().unwrap()).clone()));
        let mut n = Arc::new(GoCell::new(Some({
            let __tmp_x = {
                let __tmp_x = {
                    let __tmp_x = (*Arc::new(GoCell::new(Some({
                        let __recv = {
                            let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                            __seq[(0) as usize].clone()
                        };
                        let __result = __recv.int();
                        __result
                    } as i64))).lock().unwrap().as_ref().unwrap());
                    let __tmp_y = {
                        let __recv = {
                            let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                            __seq[(1) as usize].clone()
                        };
                        let __result = __recv.len();
                        __result
                    };
                    __tmp_x + __tmp_y
                };
                let __tmp_y = {
                    let __recv = {
                        let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                        __seq[(2) as usize].clone()
                    };
                    let __result = __recv.len();
                    __result
                };
                __tmp_x + __tmp_y
            };
            let __tmp_y = {
                let __recv = {
                    let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                    __seq[(3) as usize].clone()
                };
                let __result = __recv.len();
                __result
            };
            __tmp_x + __tmp_y
        })));
        return Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        }; let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    }.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Several>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut made = Arc::new(GoCell::new(GoFuncValue::go_func_value(&made)));
    let (mut p, mut err, mut f) = {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>>>>) -> (Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>, f64) + Send + Sync> = made.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(1))),
            Arc::new(GoCell::new(Some("ab".to_string()))),
            Arc::new(GoCell::new(Some(("cde".to_string()).as_bytes().to_go_slice()))),
            Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>::from([("f".to_string(), Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)))]))))
        )
    };
    { let __go_print_arg_1 = made.alpha(Arc::new(GoCell::new(Some(0)))); let __go_print_arg_2 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = (*(*{
    let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.Several".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
        Arc::new(GoCell::new(Some(0))),
    );
    __result
}.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call(Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), { let __text = go_float_string((f) as f64, false); __text }, format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    println!("{}", format!("{}", { let __seq = { let __seq_holder = {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Alpha".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
}

pub fn __go_nil_recv_arc_dyn__fn__arc__go_cell__option_bool_________arc__go_cell__option__string_______send____sync__m(__recv: Arc<GoCell<Option<OnPointer>>>) {
}

impl GoValueClone for Node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Request {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Embeds {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
