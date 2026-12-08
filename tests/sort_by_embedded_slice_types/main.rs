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

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

#[derive(Debug, Clone)]
pub struct Person {
    pub name: Arc<GoCell<Option<String>>>,
    pub age: Arc<GoCell<Option<i64>>>,
}

impl Person {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.age.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            age: __go_clone_1_0,
        }
    }
}


impl Default for Person {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            name: __go_default_0_0,
            age: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.age.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct People(pub Arc<GoCell<Option<Vec<Person>>>>);

impl Display for People {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct ByName {
    pub people: Arc<GoCell<Option<People>>>,
}

impl ByName {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.people.clone();
        Self {
            people: __go_clone_0_0,
        }
    }
}


impl Default for ByName {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            people: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for ByName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.people.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct ByAge {
    pub people: Arc<GoCell<Option<People>>>,
}

impl ByAge {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.people.clone();
        Self {
            people: __go_clone_0_0,
        }
    }
}


impl Default for ByAge {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            people: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for ByAge {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.people.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait Named: sort::r#mod::Interface + std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync>;
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool;
    fn name_at(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Named + Send + Sync> {
    fn clone(&self) -> Self {
        Named::__go_clone_box_named(self.as_ref())
    }
}

impl sort::r#mod::Interface for Box<dyn Named + Send + Sync> {
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        sort::r#mod::Interface::__go_eq_interface(&(**self), other)
    }
    fn len(&self) -> i64 {
        (**self).len()
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        (**self).less(i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        (**self).swap(i, j)
    }
}

pub trait Roster: Named + std::fmt::Display + Any {
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync>;
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool;
    fn title(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Roster + Send + Sync> {
    fn clone(&self) -> Self {
        Roster::__go_clone_box_roster(self.as_ref())
    }
}

impl Named for Box<dyn Roster + Send + Sync> {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        Named::__go_eq_named(&(**self), other)
    }
    fn name_at(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        (**self).name_at(i)
    }
}

impl sort::r#mod::Interface for Box<dyn Roster + Send + Sync> {
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        sort::r#mod::Interface::__go_eq_interface(&(**self), other)
    }
    fn len(&self) -> i64 {
        (**self).len()
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        (**self).less(i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        (**self).swap(i, j)
    }
}

#[derive(Debug, Clone)]
pub struct team {
    pub by_name: Arc<GoCell<Option<ByName>>>,
}

impl team {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.by_name.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            by_name: __go_clone_0_0,
        }
    }
}


impl Default for team {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(ByName::default())));
        Self {
            by_name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for team {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.by_name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl People {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let mut __self = self.clone();
        {
            let __go_lhs_sequence_0 = __self.0.clone().clone();
            let __go_lhs_index_0 = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = __self.0.clone().clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.__go_value_clone();
            let __tmp_1 = { let __seq_holder = __self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.__go_value_clone();
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }
}

impl ByName {
    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __selector_holder = { let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = { let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }

    pub fn len(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.people.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.len()
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.people.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.swap(i, j)
    }
}

impl sort::r#mod::Interface for ByName {
    fn len(&self) -> i64 {
        ByName::len(self)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = { let __selector_holder = { let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = { let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        ByName::swap(self, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ByName>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct ByNamePtr(pub Arc<GoCell<Option<ByName>>>);

impl std::fmt::Display for ByNamePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl sort::r#mod::Interface for ByNamePtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const ByName = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByName };
        let __recv = unsafe { &*__recv_ptr };
        ByName::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const ByName = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByName };
        let __recv = unsafe { &*__recv_ptr };
        ByName::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const ByName = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByName };
        let __recv = unsafe { &*__recv_ptr };
        ByName::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ByNamePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl ByAge {
    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*{ let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.age.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.age.lock().unwrap().as_ref().unwrap());
            __tmp_x < __tmp_y
        };
    }

    pub fn len(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.people.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.len()
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.people.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.swap(i, j)
    }
}

impl sort::r#mod::Interface for ByAge {
    fn len(&self) -> i64 {
        ByAge::len(self)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        return {
            let __tmp_x = (*{ let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.age.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*{ let __seq_holder = { let __named_slice = self.people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.age.lock().unwrap().as_ref().unwrap());
            __tmp_x < __tmp_y
        };
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        ByAge::swap(self, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ByAge>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct ByAgePtr(pub Arc<GoCell<Option<ByAge>>>);

impl std::fmt::Display for ByAgePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl sort::r#mod::Interface for ByAgePtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const ByAge = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByAge };
        let __recv = unsafe { &*__recv_ptr };
        ByAge::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const ByAge = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByAge };
        let __recv = unsafe { &*__recv_ptr };
        ByAge::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const ByAge = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const ByAge };
        let __recv = unsafe { &*__recv_ptr };
        ByAge::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<ByAgePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl team {
    pub fn name_at(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = { let __seq_holder = { let __named_slice = (*self.by_name.lock().unwrap().as_ref().unwrap()).people.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }

    pub fn title(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("team".to_string())))
    }

    pub fn len(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.by_name.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.len()
    }

    pub fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.by_name.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.less(i, j)
    }

    pub fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.by_name.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.swap(i, j)
    }
}

impl Named for team {
    fn name_at(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        team::name_at(self, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct teamPtr(pub Arc<GoCell<Option<team>>>);

impl std::fmt::Display for teamPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Named for teamPtr {
    fn name_at(&self, i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::name_at(__recv, i)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Roster for team {
    fn title(&self) -> Arc<GoCell<Option<String>>> {
        team::title(self)
    }
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Roster + Send + Sync>
    }
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

impl Roster for teamPtr {
    fn title(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::title(__recv)
    }
    fn __go_clone_box_roster(&self) -> Box<dyn Roster + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Roster + Send + Sync>
    }
    fn __go_eq_roster(&self, other: &(dyn Roster + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for team {
    fn len(&self) -> i64 {
        team::len(self)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        team::less(self, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        team::swap(self, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<team>() {
            false
        } else {
            false
        }
    }
}

impl sort::r#mod::Interface for teamPtr {
    fn len(&self) -> i64 {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::len(__recv)
    }
    fn less(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::less(__recv, i, j)
    }
    fn swap(&self, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const team = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const team };
        let __recv = unsafe { &*__recv_ptr };
        team::swap(__recv, i, j)
    }
    fn __go_clone_box_interface(&self) -> Box<dyn sort::r#mod::Interface + Send + Sync> {
        Box::new(self.clone()) as Box<dyn sort::r#mod::Interface + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_interface(&self, other: &(dyn sort::r#mod::Interface + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<teamPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut r: Arc<GoCell<Option<Box<dyn Roster + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(team { by_name: Arc::new(GoCell::new(Some(ByName { people: Arc::new(GoCell::new(Some(People(Arc::new(GoCell::new(Some(vec![Person { name: Arc::new(GoCell::new(Some("zed".to_string()))), age: Arc::new(GoCell::new(Some(1))), ..Default::default() }, Person { name: Arc::new(GoCell::new(Some("amy".to_string()))), age: Arc::new(GoCell::new(Some(2))), ..Default::default() }]))))))), ..Default::default() }))), ..Default::default() }) as Box<dyn Roster + Send + Sync>)));
    sort::sort({ let __inner: Option<Box<dyn sort::r#mod::Interface + Send + Sync>> = (*r.lock().unwrap()).clone().map(|__v| -> Box<dyn sort::r#mod::Interface + Send + Sync> { Box::new(__v) as Box<dyn sort::r#mod::Interface + Send + Sync> }); Arc::new(GoCell::new(__inner)) });
    println!("{} {} {}", format!("{}", (*{ let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.title(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.len(); __result }), format!("{}", (*{ let __recv = (*r.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.name_at(Arc::new(GoCell::new(Some(0)))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut ps = Arc::new(GoCell::new(Some(People(Arc::new(GoCell::new(Some(vec![Person { name: Arc::new(GoCell::new(Some("cy".to_string()))), age: Arc::new(GoCell::new(Some(30))), ..Default::default() }, Person { name: Arc::new(GoCell::new(Some("al".to_string()))), age: Arc::new(GoCell::new(Some(25))), ..Default::default() }, Person { name: Arc::new(GoCell::new(Some("bo".to_string()))), age: Arc::new(GoCell::new(Some(35))), ..Default::default() }])))))));
    sort::sort(Arc::new(GoCell::new(Some(Box::new(ByName { people: ps.clone(), ..Default::default() }) as Box<dyn sort::r#mod::Interface + Send + Sync>))));
    { let __range_holder = { let __named_slice = ps.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        let p = &p.__go_value_clone();
        print!("{}{}", format!("{}", (*p.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()));
    } }
    println!();
    sort::sort(Arc::new(GoCell::new(Some(Box::new(ByAge { people: ps.clone(), ..Default::default() }) as Box<dyn sort::r#mod::Interface + Send + Sync>))));
    { let __range_holder = { let __named_slice = ps.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        let p = &p.__go_value_clone();
        print!("{}{}", format!("{}", (*p.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", " ".to_string()));
    } }
    println!();
    sort::sort(sort::reverse(Arc::new(GoCell::new(Some(Box::new(ByAge { people: ps.clone(), ..Default::default() }) as Box<dyn sort::r#mod::Interface + Send + Sync>)))).clone());
    println!("{}", format!("{}", (*{ let __seq_holder = { let __named_slice = ps.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.name.lock().unwrap().as_ref().unwrap()).clone()));
}

impl GoValueClone for Person {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for ByName {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for ByAge {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for team {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
