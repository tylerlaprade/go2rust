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
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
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

pub trait Animal: std::fmt::Display + Any {
    fn __go_clone_box_animal(&self) -> Box<dyn Animal + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_animal(&self, other: &(dyn Animal + Send + Sync)) -> bool;
    fn sound(&self) -> Arc<GoCell<Option<String>>>;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Animal + Send + Sync> {
    fn clone(&self) -> Self {
        Animal::__go_clone_box_animal(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Dog {
    pub name: Arc<GoCell<Option<String>>>,
}

impl Dog {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for Dog {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Dog {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Dog {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


/// Loud overrides Sound and keeps the embedded Animal's Name.
#[derive(Clone, Default)]
pub struct Loud {
    pub animal: Arc<GoCell<Option<Box<dyn Animal + Send + Sync>>>>,
}

impl Loud {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.animal.clone();
        Self {
            animal: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for Loud {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.animal.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait Store: std::fmt::Display + Any {
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool;
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool);
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>);
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>>;
}

impl Clone for Box<dyn Store + Send + Sync> {
    fn clone(&self) -> Self {
        Store::__go_clone_box_store(self.as_ref())
    }
}

#[derive(Debug, Clone, Default)]
pub struct mapStore {
    pub m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<String>>>>>>>,
}

impl mapStore {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.m.clone();
        Self {
            m: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for mapStore {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.m));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


/// logged overrides Put and keeps Get and the unexported keys.
#[derive(Clone, Default)]
pub struct logged {
    pub store: Arc<GoCell<Option<Box<dyn Store + Send + Sync>>>>,
    pub log: Arc<GoCell<Option<Vec<String>>>>,
}

impl logged {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.store.clone();
        let __go_clone_1_0 = { let __guard = self.log.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            store: __go_clone_0_0,
            log: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for logged {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.store.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.log));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


/// upper gets Put from logged and keys from the Store inside logged.
#[derive(Clone, Default)]
pub struct upper {
    pub logged: Arc<GoCell<Option<logged>>>,
}

impl upper {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.logged.clone();
        Self {
            logged: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for upper {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.logged.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Dog {
    pub fn sound(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("woof".to_string())))
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl Animal for Dog {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Dog::name(self)
    }
    fn sound(&self) -> Arc<GoCell<Option<String>>> {
        Dog::sound(self)
    }
    fn __go_clone_box_animal(&self) -> Box<dyn Animal + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Animal + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_animal(&self, other: &(dyn Animal + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Dog>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct DogPtr(pub Arc<GoCell<Option<Dog>>>);

impl std::fmt::Display for DogPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Animal for DogPtr {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Dog = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Dog };
        let __recv = unsafe { &*__recv_ptr };
        Dog::name(__recv)
    }
    fn sound(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Dog = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Dog };
        let __recv = unsafe { &*__recv_ptr };
        Dog::sound(__recv)
    }
    fn __go_clone_box_animal(&self) -> Box<dyn Animal + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Animal + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_animal(&self, other: &(dyn Animal + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<DogPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Loud {
    pub fn sound(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", (*strings::to_upper({ let mut __recv = (*self.animal.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sound(); __result }).lock().unwrap().as_ref().unwrap()), "!".to_string()))));
    }

    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.animal.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.name()
    }
}

impl Animal for Loud {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        Loud::name(self)
    }
    fn sound(&self) -> Arc<GoCell<Option<String>>> {
        Loud::sound(self)
    }
    fn __go_clone_box_animal(&self) -> Box<dyn Animal + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Animal + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_animal(&self, other: &(dyn Animal + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Loud>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct LoudPtr(pub Arc<GoCell<Option<Loud>>>);

impl std::fmt::Display for LoudPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Animal for LoudPtr {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Loud = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Loud };
        let __recv = unsafe { &*__recv_ptr };
        Loud::name(__recv)
    }
    fn sound(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const Loud = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Loud };
        let __recv = unsafe { &*__recv_ptr };
        Loud::sound(__recv)
    }
    fn __go_clone_box_animal(&self) -> Box<dyn Animal + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Animal + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_animal(&self, other: &(dyn Animal + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<LoudPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl mapStore {
    pub fn get(&self, k: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let (mut v, mut ok) = { let __map = { let __map_holder = self.m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }))) { /* MAP_COMMA_OK */ Some(v) => (Arc::new(GoCell::new(Some(v.lock().unwrap().as_ref().unwrap().clone()))), true), None => (Arc::new(GoCell::new(Some(String::new()))), false) } };
        return ({ let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }, ok);
    }

    pub fn put(&mut self, k: Arc<GoCell<Option<String>>>, v: Arc<GoCell<Option<String>>>) {
        { let __map_key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some((*v.lock().unwrap().as_ref().unwrap()).clone()))); (*self.m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }

    pub fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let mut ks: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
        for (k, _) in { let __range_holder = self.m.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = ks.clone(); let __append_value = k.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *ks.lock().unwrap() = __slice_header; };
    }
        sort::strings(ks.clone());
        return ks.clone();
    }
}

impl Store for mapStore {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        mapStore::get(self, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        mapStore::put(self, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        mapStore::keys(self)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<mapStore>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct mapStorePtr(pub Arc<GoCell<Option<mapStore>>>);

impl std::fmt::Display for mapStorePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Store for mapStorePtr {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let __recv_ptr: *const mapStore = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const mapStore };
        let __recv = unsafe { &*__recv_ptr };
        mapStore::get(__recv, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        let __recv_ptr: *mut mapStore = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut mapStore };
        let __recv = unsafe { &mut *__recv_ptr };
        mapStore::put(__recv, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let __recv_ptr: *const mapStore = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const mapStore };
        let __recv = unsafe { &*__recv_ptr };
        mapStore::keys(__recv)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<mapStorePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl logged {
    pub fn put(&mut self, k: Arc<GoCell<Option<String>>>, v: Arc<GoCell<Option<String>>>) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = self.log.clone(); let __append_value = format!("{}{}", "put ".to_string(), { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *self.log.lock().unwrap() = __slice_header; };
        { let mut __recv = (*self.store.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.put(Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    }

    pub fn get(&self, _arg0: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let embedded = self.store.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.get(_arg0)
    }

    pub fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let embedded = self.store.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.keys()
    }
}

impl Store for logged {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        logged::get(self, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        logged::put(self, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        logged::keys(self)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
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

impl Store for loggedPtr {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let __recv_ptr: *const logged = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const logged };
        let __recv = unsafe { &*__recv_ptr };
        logged::get(__recv, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        let __recv_ptr: *mut logged = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut logged };
        let __recv = unsafe { &mut *__recv_ptr };
        logged::put(__recv, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let __recv_ptr: *const logged = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const logged };
        let __recv = unsafe { &*__recv_ptr };
        logged::keys(__recv)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<loggedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl upper {
    pub fn get(&self, k: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let (mut v, mut ok) = { let __recv = self.logged.clone(); let __recv_ptr: *const logged = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const logged }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some({ let __arg_holder = k.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
        return (
            { let __arg_value = strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __arg_value },
            ok
        );
    }

    pub fn put(&mut self, k: Arc<GoCell<Option<String>>>, v: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.logged.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.put(k, v)
    }

    pub fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let embedded = self.logged.clone();
        let guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_ref().unwrap();
        embedded_ref.keys()
    }
}

impl Store for upper {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        upper::get(self, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        upper::put(self, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        upper::keys(self)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<upper>() {
            false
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

impl Store for upperPtr {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, bool) {
        let __recv_ptr: *const upper = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const upper };
        let __recv = unsafe { &*__recv_ptr };
        upper::get(__recv, key)
    }
    fn put(&mut self, key: Arc<GoCell<Option<String>>>, value: Arc<GoCell<Option<String>>>) {
        let __recv_ptr: *mut upper = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut upper };
        let __recv = unsafe { &mut *__recv_ptr };
        upper::put(__recv, key, value)
    }
    fn keys(&self) -> Arc<GoCell<Option<Vec<String>>>> {
        let __recv_ptr: *const upper = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const upper };
        let __recv = unsafe { &*__recv_ptr };
        upper::keys(__recv)
    }
    fn __go_clone_box_store(&self) -> Box<dyn Store + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Store + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_store(&self, other: &(dyn Store + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<upperPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn dump(s: Arc<GoCell<Option<Box<dyn Store + Send + Sync>>>>) {
    { let __range_holder = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.keys(); __result }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for k in __range_values.iter() {
        let (mut v, _) = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(Arc::new(GoCell::new(Some((*k).clone())))); __result };
        print!("{}{}{}{}", format!("{}", k), format!("{}", "=".to_string()), format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
    } }
    println!();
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

    let mut a: Arc<GoCell<Option<Box<dyn Animal + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(Dog { name: Arc::new(GoCell::new(Some("rex".to_string()))), ..Default::default() }) as Box<dyn Animal + Send + Sync>)));
    let mut l = Arc::new(GoCell::new(Some(Loud { animal: { let __iface_value = a.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) }, ..Default::default() })));
    println!("{} {}", format!("{}", (*{ let __recv = l.clone(); let __recv_ptr: *const Loud = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Loud }; let __result = unsafe { &*__recv_ptr }.name(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = l.clone(); let __recv_ptr: *const Loud = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Loud }; let __result = unsafe { &*__recv_ptr }.sound(); __result }.lock().unwrap().as_ref().unwrap())));
    let mut b: Arc<GoCell<Option<Box<dyn Animal + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = l.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Animal + Send + Sync>)));
    println!("{} {}", format!("{}", (*{ let __recv = (*b.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*b.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sound(); __result }.lock().unwrap().as_ref().unwrap())));
    let mut base = Arc::new(GoCell::new(Some(mapStore { m: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<String>>>>::from([])))), ..Default::default() })));
    let mut lg = {
        let __owner = Arc::new(GoCell::new(Some(logged { store: Arc::new(GoCell::new(Some(Box::new(mapStorePtr(base.clone())) as Box<dyn Store + Send + Sync>))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().store.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __recv = lg.clone(); let __recv_ptr: *mut logged = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut logged }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some("a".to_string()))), Arc::new(GoCell::new(Some("x".to_string())))); __result };
    { let __recv = lg.clone(); let __recv_ptr: *mut logged = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut logged }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some("b".to_string()))), Arc::new(GoCell::new(Some("y".to_string())))); __result };
    let (mut v, mut ok) = { let __recv = lg.clone(); let __recv_ptr: *const logged = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const logged }; let __result = unsafe { &*__recv_ptr }.get(Arc::new(GoCell::new(Some("a".to_string())))); __result };
    { let __go_print_arg_1 = { let __recv = lg.clone(); let __recv_ptr: *const logged = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const logged }; let __result = unsafe { &*__recv_ptr }.keys(); __result };
let mut __go_print_arg_1 = { let __slice_header = GoSliceHeader::go_slice_header(&__go_print_arg_1); Arc::new(GoCell::new(__slice_header)) }; let __go_print_value = println!("{} {} {} {}", format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok), format!("{}", { let __slice_field = (*lg.lock().unwrap().as_ref().unwrap()).log.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*lg.lock().unwrap().as_ref().unwrap()).log.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", format_slice(&__go_print_arg_1))); __go_print_value };
    dump(Arc::new(GoCell::new(Some(Box::new(loggedPtr(lg.clone())) as Box<dyn Store + Send + Sync>))));
    let mut u = Arc::new(GoCell::new(Some(upper { logged: lg.clone(), ..Default::default() })));
    { let __recv = u.clone(); let __recv_ptr: *mut upper = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut upper }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some("c".to_string()))), Arc::new(GoCell::new(Some("z".to_string())))); __result };
    dump(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = u.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Store + Send + Sync>; __arg_value }))));
    { let __go_print_arg_2 = Arc::new(GoCell::new(Some(({ let __len = (*{ let __recv = u.clone(); let __recv_ptr: *const upper = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const upper }; let __result = unsafe { &*__recv_ptr }.keys(); __result }.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); let __go_print_value = println!("{} {}", format!("{}", format_slice_values(&(*(*(*u.lock().unwrap().as_ref().unwrap()).logged.lock().unwrap().as_ref().unwrap()).log.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut s: Arc<GoCell<Option<Box<dyn Store + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = u.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Store + Send + Sync>)));
    { let (__tmp_0, __tmp_1) = { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(Arc::new(GoCell::new(Some("nope".to_string())))); __result }; ok = __tmp_1; };
    println!("{}", format!("{}", ok));
}

impl GoValueClone for Dog {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Loud {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for mapStore {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for logged {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for upper {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
