#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<T>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<U>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<T>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<U>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<reflect_ChanDir>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<reflect_Kind>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<reflect_Value>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

#[derive(Debug)]
pub struct T(pub Arc<GoCell<Option<i64>>>);

impl Clone for T {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        T(Arc::new(GoCell::new(__value)))
    }
}

impl Default for T {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for T {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for T {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for T {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for T {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for T {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<T> for i64 {
    fn eq(&self, other: &T) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<T> for i64 {
    fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for T {
    type Output = T;
    fn add(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for T {
    type Output = T;
    fn add(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<T> for i64 {
    type Output = T;
    fn add(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for T {
    type Output = T;
    fn sub(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for T {
    type Output = T;
    fn sub(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<T> for i64 {
    type Output = T;
    fn sub(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for T {
    type Output = T;
    fn mul(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for T {
    type Output = T;
    fn mul(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<T> for i64 {
    type Output = T;
    fn mul(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for T {
    type Output = T;
    fn div(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for T {
    type Output = T;
    fn div(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<T> for i64 {
    type Output = T;
    fn div(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for T {
    type Output = T;
    fn neg(self) -> T {
        T(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for T {
    type Output = T;
    fn rem(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for T {
    type Output = T;
    fn rem(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<T> for i64 {
    type Output = T;
    fn rem(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for T {
    type Output = T;
    fn bitand(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for T {
    type Output = T;
    fn bitand(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<T> for i64 {
    type Output = T;
    fn bitand(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for T {
    type Output = T;
    fn bitor(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for T {
    type Output = T;
    fn bitor(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<T> for i64 {
    type Output = T;
    fn bitor(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for T {
    type Output = T;
    fn bitxor(self, other: Self) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for T {
    type Output = T;
    fn bitxor(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<T> for i64 {
    type Output = T;
    fn bitxor(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for T {
    type Output = T;
    fn not(self) -> T {
        T(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for T {
    type Output = T;
    fn shl(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for T {
    type Output = T;
    fn shl(self, other: i32) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for T {
    type Output = T;
    fn shl(self, other: i8) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for T {
    type Output = T;
    fn shl(self, other: i16) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for T {
    type Output = T;
    fn shl(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for T {
    type Output = T;
    fn shl(self, other: u32) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for T {
    type Output = T;
    fn shl(self, other: u8) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for T {
    type Output = T;
    fn shl(self, other: u16) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for T {
    type Output = T;
    fn shl(self, other: u64) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for T {
    type Output = T;
    fn shl(self, other: usize) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for T {
    type Output = T;
    fn shr(self, other: T) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for T {
    type Output = T;
    fn shr(self, other: i32) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for T {
    type Output = T;
    fn shr(self, other: i8) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for T {
    type Output = T;
    fn shr(self, other: i16) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for T {
    type Output = T;
    fn shr(self, other: i64) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for T {
    type Output = T;
    fn shr(self, other: u32) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for T {
    type Output = T;
    fn shr(self, other: u8) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for T {
    type Output = T;
    fn shr(self, other: u16) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for T {
    type Output = T;
    fn shr(self, other: u64) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for T {
    type Output = T;
    fn shr(self, other: usize) -> T {
        T(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for T {}

impl Ord for T {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct U {
    pub s: Arc<GoCell<Option<String>>>,
}

impl U {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}


impl Default for U {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            s: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for U {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for U {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.s.lock().unwrap().as_ref().cloned() }; let __right = { other.s.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn string(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn foo(&self);
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

impl T {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("T({})", (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())))))
    }

    pub fn foo(&self) {
    }
}

impl AnonymousInterface1 for T {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        T::string(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<T>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct TPtr(pub Arc<GoCell<Option<T>>>);

impl std::fmt::Display for TPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", format!("{}", __v)), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for TPtr {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const T = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T };
        let __recv = unsafe { &*__recv_ptr };
        T::string(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<TPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for T {
    fn foo(&self) {
        T::foo(self)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<T>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for TPtr {
    fn foo(&self) {
        let __recv_ptr: *const T = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T };
        let __recv = unsafe { &*__recv_ptr };
        T::foo(__recv)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<TPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl U {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        strings::to_upper(Arc::new(GoCell::new(Some({ let __selector_holder = self.s.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))))
    }
}

impl AnonymousInterface1 for U {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        U::string(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<U>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct UPtr(pub Arc<GoCell<Option<U>>>);

impl std::fmt::Display for UPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", format!("{}", __v)), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for UPtr {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const U = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const U };
        let __recv = unsafe { &*__recv_ptr };
        U::string(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<UPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for reflect_ChanDir {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        <reflect_ChanDir>::string(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<reflect_ChanDir>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for reflect_Kind {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        <reflect_Kind>::string(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<reflect_Kind>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for reflect_Value {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        <reflect_Value>::string(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<reflect_Value>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for strings::builder::BuilderPtr {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        {
            let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder };
            let __recv = unsafe { &*__recv_ptr };
            strings::builder::Builder::string(__recv)
        }
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<strings::builder::BuilderPtr>() {
            false
        } else {
            false
        }
    }
}

/// is reports whether v's type is X, or implements X when X is an
/// interface type.
pub fn is___anonymous_interface2(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    let (_, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<T>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<TPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<T>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(TPtr(typed_val.clone())) as Box<dyn AnonymousInterface2 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        }
    });
    ok
}

/// is reports whether v's type is X, or implements X when X is an
/// interface type.
pub fn is___anonymous_interface1(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    let (_, mut ok) = ({
        let val = v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<T>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<U>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_ChanDir>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_Kind>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_Value>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<strings::builder::BuilderPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<TPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<UPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<T>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(TPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<U>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(UPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    });
    ok
}

pub fn kind___anonymous_interface2(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<T>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<TPtr>()).is_some() || _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<T>>>>()).is_some() {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("X".to_string())));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("int".to_string())));;
    }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
}

pub fn kind__any(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if (!_ts_is_nil && _ts_val.is_some()) {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("X".to_string())));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some("int".to_string())));;
    }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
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

    let mut s: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(T(Arc::new(GoCell::new(Some(3 as i64 as i64))))) as Box<dyn AnonymousInterface1 + Send + Sync>)));
    println!("{} {} {}", format!("{}", (*{ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", match s.lock().unwrap().as_ref() { Some(__iface) => __iface.as_ref().__go_print(false), None => "<nil>".to_string() }), format!("{}", { let __left_value = { let __holder = s.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn AnonymousInterface1 + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = Arc::new(GoCell::new(Some(Box::new(T(Arc::new(GoCell::new(Some(3 as i64 as i64))))) as Box<dyn AnonymousInterface1 + Send + Sync>))).clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn AnonymousInterface1 + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_anonymous_interface1(__right), _ => false }; __eq }));
    let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ let __iface_holder = s.clone(); let __iface_guard = __iface_holder.lock().unwrap(); let __iface_opt = __iface_guard.as_ref(); match __iface_opt { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__iface) => { let __iface_any = (**__iface).__go_as_any(); if let Some(typed_val) = __iface_any.downcast_ref::<T>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<U>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<reflect_ChanDir>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<reflect_Kind>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<reflect_Value>() { Box::new(typed_val.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<strings::builder::BuilderPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<TPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else if let Some(typed_val) = __iface_any.downcast_ref::<UPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any + Send + Sync> } else { Box::new((*__iface).clone()) as Box<dyn Any + Send + Sync> } } } })));
    {
        let (mut s2, mut ok) = ({
        let val = a.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<T>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<U>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_ChanDir>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_Kind>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<reflect_Value>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<strings::builder::BuilderPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<TPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<UPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<strings::builder::Builder>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<T>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(TPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<U>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(UPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    });;
        if ok {
            println!("{} {}", format!("{}", "asserted".to_string()), format!("{}", (*{ let __recv = (*s2.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.string(); __result }.lock().unwrap().as_ref().unwrap())));;
        }
    }
    let mut ss = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Box::new(T(Arc::new(GoCell::new(Some(1 as i64 as i64))))) as Box<dyn AnonymousInterface1 + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new(U { s: Arc::new(GoCell::new(Some("u".to_string()))), ..Default::default() }) as Box<dyn AnonymousInterface1 + Send + Sync>)))])));
    { let __range_holder = ss.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        print!("{}{}", format!("{}", match x.lock().unwrap().as_ref() { Some(__iface) => __iface.as_ref().__go_print(false), None => "<nil>".to_string() }), format!("{}", " ".to_string()));
    } }
    println!();
    print!("{} {}\n", format!("{}", "[]main.AnonymousInterface1"), format!("{}", { let _ = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Box<dyn AnonymousInterface2 + Send + Sync>>>>>::from([])))); "map[string]main.AnonymousInterface2" }));
    println!("{} {}", format!("{}", format!("{}", (*({
    let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*main.AnonymousInterface2".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("main.AnonymousInterface2".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
    __result
}).lock().unwrap().as_ref().unwrap()))), format!("{}", {
    let __recv = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("[]main.AnonymousInterface1".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(23)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("main.AnonymousInterface1".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
    __result
}));
    println!("{} {} {}", format!("{}", is___anonymous_interface2(Arc::new(GoCell::new(Some(Box::new(T(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync>))))), format!("{}", is___anonymous_interface2(Arc::new(GoCell::new(Some(Box::new(U { s: Arc::new(GoCell::new(Some(String::new()))) }) as Box<dyn Any + Send + Sync>))))), format!("{}", is___anonymous_interface1(Arc::new(GoCell::new(Some(Box::new(U { s: Arc::new(GoCell::new(Some(String::new()))) }) as Box<dyn Any + Send + Sync>))))));
    println!("{} {} {}", format!("{}", (*kind___anonymous_interface2(Arc::new(GoCell::new(Some(Box::new(T(Arc::new(GoCell::new(Some(1 as i64))))) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind___anonymous_interface2(Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind__any(Arc::new(GoCell::new(Some(Box::new(7i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for U {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
