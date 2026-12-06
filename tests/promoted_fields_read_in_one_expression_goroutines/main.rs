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
use std::thread;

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
pub struct Meta {
    pub version: Arc<GoCell<Option<i64>>>,
    pub notes: Arc<GoCell<Option<Vec<String>>>>,
}

impl Meta {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.version.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.notes.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            version: __go_clone_0_0,
            notes: __go_clone_1_0,
        }
    }
}


impl Default for Meta {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            version: __go_default_0_0,
            notes: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Meta {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.version.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.notes));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct Base {
    pub meta: Arc<GoCell<Option<Meta>>>,
    pub i_d: Arc<GoCell<Option<i64>>>,
    pub tags: Arc<GoCell<Option<Vec<String>>>>,
}

impl Base {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.meta.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.i_d.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.tags.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            meta: __go_clone_0_0,
            i_d: __go_clone_1_0,
            tags: __go_clone_2_0,
        }
    }
}


impl Default for Base {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Meta::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            meta: __go_default_0_0,
            i_d: __go_default_1_0,
            tags: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Base {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.meta.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.i_d.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_slice(&self.tags));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


#[derive(Debug, Clone)]
pub struct Item {
    pub base: Arc<GoCell<Option<Base>>>,
    pub name: Arc<GoCell<Option<String>>>,
    pub sizes: Arc<GoCell<Option<Vec<i64>>>>,
}

impl Item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.base.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.sizes.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            base: __go_clone_0_0,
            name: __go_clone_1_0,
            sizes: __go_clone_2_0,
        }
    }
}


impl Default for Item {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Base::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            base: __go_default_0_0,
            name: __go_default_1_0,
            sizes: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.base.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_slice(&self.sizes));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


impl Item {
    pub fn summary(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}#{} v{} tags={} notes={}", format!("{}", (*self.name.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*self.base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*self.base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }))))))
    }

    pub fn weight(&self) -> i64 {
        return {
            let __tmp_x = ({
                let __tmp_x = ({ let __tmp_x = (*(*self.base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y } as i64);
                let __tmp_y = (({ let __len = ({ let __len_target = { let __field = (*self.base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
                __tmp_x + __tmp_y
            } as i64);
            let __tmp_y = ((*(*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap()) as i64);
            __tmp_x + __tmp_y
        };
    }

    pub fn bump(&mut self) {
        { let __target = (*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("bumped to {} with {} tags", format!("{}", (*(*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*self.base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*(*self.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.lock().unwrap() = __slice_header; };
    }
}

impl Base {
}

pub fn pair(a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}{}{}", format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "/".to_string()), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v })))))
}

pub fn both(id: Arc<GoCell<Option<i64>>>, tags: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut tags = Arc::new(GoCell::new((*tags.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", { let __v = (*id.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*strings::join(tags.clone(), Arc::new(GoCell::new(Some("+".to_string())))).lock().unwrap().as_ref().unwrap()))))));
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
    let mut it = {
        let __owner = Arc::new(GoCell::new(Some(Item { base: Arc::new(GoCell::new(Some(Base { i_d: Arc::new(GoCell::new(Some(1))), tags: Arc::new(GoCell::new(Some(vec!["a".to_string(), "b".to_string()]))), ..Default::default() }))), name: Arc::new(GoCell::new(Some("widget".to_string()))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().base.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    let mut x = Arc::new(GoCell::new(Some({
        let __tmp_x = ((*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap()) as i64);
        let __tmp_y = (({ let __len = ({ let __len_target = { let __field = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
        __tmp_x + __tmp_y
    })));
    println!("{} {} {}", format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*pair(
        Arc::new(GoCell::new(Some({ let __selector_holder = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
        Arc::new(GoCell::new(Some({ let __arg_value = ({ let __len = ({ let __len_target = { let __field = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64; __arg_value })))
    ).lock().unwrap().as_ref().unwrap())), format!("{}", (*both(Arc::new(GoCell::new(Some({ let __selector_holder = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), { let __field = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }).lock().unwrap().as_ref().unwrap())));
    print!("{} {} {} {}\n", format!("{}", (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap())), format!("{}", { let __slice_field = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.lock().unwrap().as_ref().unwrap()).clone())) } }), format!("{}", (*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())), format!("{}", { let __slice_field = (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.lock().unwrap().as_ref().unwrap()).clone())) } }));
    let mut p = { let __field_address = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.clone(); __field_address };
    { let __rhs = 4; let mut guard = p.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.lock().unwrap() = __slice_header; };
    { let __recv = it.clone(); let __recv_ptr: *mut Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Item }; let __result = unsafe { &mut *__recv_ptr }.bump(); __result };
    { let __recv = it.clone(); let __recv_ptr: *mut Item = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Item }; let __result = unsafe { &mut *__recv_ptr }.bump(); __result };
    println!("{} {}", format!("{}", (*{ let __recv = it.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.summary(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = it.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.weight(); __result }));
    println!("{} {}", format!("{}", { let __seq = { let __seq_holder = (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({
        let __tmp_x = (({ let __len = ({ let __len_target = { let __field = (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
        let __tmp_y = 1;
        __tmp_x - __tmp_y
    }) as usize].clone() }), format!("{}", {
        let __tmp_x = (({ let __len = ({ let __len_target = { let __field = (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
        let __tmp_y = ((*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap()) as i64);
        __tmp_x + __tmp_y
    }));
    let mut v: Arc<GoCell<Option<Item>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let new_val = 7; *(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap() = Some(new_val); };
    { let new_val = Arc::new(GoCell::new(Some(vec!["z".to_string()]))); (*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_mut().unwrap()).tags = new_val; };
    { let new_val = {
        let __tmp_x = ((*(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap()) as i64);
        let __tmp_y = (({ let __len = ({ let __len_target = { let __field = (*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
        __tmp_x + __tmp_y
    }; *(*(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap() = Some(new_val); };
    println!("{} {} {}", format!("{}", { let __recv = v.clone(); let __recv_ptr: *const Item = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Item }; let __result = unsafe { &*__recv_ptr }.weight(); __result }), format!("{}", {
        let __tmp_x = ({
            let __tmp_x = ((*(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap()) as i64);
            let __tmp_y = (({ let __len = ({ let __len_target = { let __field = (*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
            __tmp_x * __tmp_y
        } as i64);
        let __tmp_y = ((*(*(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap()) as i64);
        __tmp_x + __tmp_y
    }), format!("{}", { let __nil_target = (*(*(*v.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).notes.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }));
    let mut items = Arc::new(GoCell::new(Some(vec![{ let __v = (*it.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }, ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })])));
    let mut total = Arc::new(GoCell::new(Some(0i64)));
    for __range_index in 0..(({ let __range_holder = items.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        { let __target = (*(*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.clone(); let __rhs = ({ let __len = ({ let __len_target = { let __field = (*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64; let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let __rhs = {
            let __tmp_x = (*(*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap());
            let __tmp_y = (*(*(*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap());
            __tmp_x + __tmp_y
        }; let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    println!("{} {} {} {}", format!("{}", { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*(*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*(*{ let __seq = { let __seq_holder = items.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap())));
    let mut byName = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Item>>>>::from([("w".to_string(), it.clone())]))));
    { let new_val = {
        let __tmp_x = ((*(*(*{ let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"w".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap()) as i64);
        let __tmp_y = (({ let __len = ({ let __len_target = { let __field = (*(*{ let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"w".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).tags.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64);
        __tmp_x + __tmp_y
    }; *(*(*{ let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"w".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap() = Some(new_val); };
    println!("{} {} {}", format!("{}", (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).i_d.lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __tmp_x = (*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap());
        let __tmp_y = (*(*(*(*it.lock().unwrap().as_ref().unwrap()).base.lock().unwrap().as_ref().unwrap()).meta.lock().unwrap().as_ref().unwrap()).version.lock().unwrap().as_ref().unwrap());
        __tmp_x == __tmp_y
    }));
}

impl GoValueClone for Meta {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Base {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Item {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
