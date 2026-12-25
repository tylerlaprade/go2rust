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

pub(crate) const COUNT: i64 = 100;


#[derive(Debug, Clone)]
pub struct resource {
    pub id: Arc<GoCell<Option<i64>>>,
    pub buf: Arc<GoCell<Option<[u8; 128]>>>,
}

impl resource {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.id.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.buf.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            id: __go_clone_0_0,
            buf: __go_clone_1_0,
        }
    }
}


impl Default for resource {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 128, _>(|_| 0))));
        Self {
            id: __go_default_0_0,
            buf: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for resource {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.buf));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for resource {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.id.lock().unwrap().as_ref().cloned() }; let __right = { other.id.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.buf.lock().unwrap().as_ref().cloned() }; let __right = { other.buf.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait named: std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn named + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_key_text(&self) -> String { format!("{}", self) }
    fn __go_eq_named(&self, other: &(dyn named + Send + Sync)) -> bool;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn named + Send + Sync> {
    fn clone(&self) -> Self {
        named::__go_clone_box_named(self.as_ref())
    }
}

#[derive(Clone)]
pub struct GonamedInterfaceKey(pub Arc<GoCell<Option<Box<dyn named + Send + Sync>>>>);

impl GonamedInterfaceKey {
    pub fn new(value: Arc<GoCell<Option<Box<dyn named + Send + Sync>>>>) -> Self { GonamedInterfaceKey(value) }
    pub fn value(&self) -> Arc<GoCell<Option<Box<dyn named + Send + Sync>>>> { self.0.clone() }
    fn addr(&self) -> usize { Arc::as_ptr(&self.0) as usize }
    fn identity(&self) -> (u64, String) {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() {
            None => (0, String::new()),
            Some(__v) => {
                let mut __hasher = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&__v.as_ref().__go_as_any().type_id(), &mut __hasher);
                (std::hash::Hasher::finish(&__hasher), __v.as_ref().__go_key_text())
            }
        }
    }
}
impl PartialEq for GonamedInterfaceKey {
    fn eq(&self, other: &Self) -> bool {
        let __left_guard = self.0.lock().unwrap();
        let __right_guard = other.0.lock().unwrap();
        match (__left_guard.as_ref(), __right_guard.as_ref()) {
            (None, None) => true,
            (Some(__left), Some(__right)) => __left.as_ref().__go_eq_named(__right.as_ref()),
            _ => false,
        }
    }
}
impl Eq for GonamedInterfaceKey {}
impl PartialOrd for GonamedInterfaceKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(std::cmp::Ord::cmp(self, other)) }
}
impl Ord for GonamedInterfaceKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other { return std::cmp::Ordering::Equal; }
        match self.identity().cmp(&other.identity()) {
            std::cmp::Ordering::Equal => self.addr().cmp(&other.addr()),
            ordering => ordering,
        }
    }
}
impl std::fmt::Debug for GonamedInterfaceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let __value = self.0.lock().unwrap().as_ref().map(|__v| format!("{}", __v)).unwrap_or_default();
        write!(f, "{}", __value)
    }
}
impl std::fmt::Display for GonamedInterfaceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let __value = self.0.lock().unwrap().as_ref().map(|__v| format!("{}", __v)).unwrap_or_default();
        write!(f, "{}", __value)
    }
}

impl resource {
    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*self.id.lock().unwrap().as_ref().unwrap()))))))
    }
}

impl named for resource {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        resource::name(self)
    }
    fn __go_clone_box_named(&self) -> Box<dyn named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named(&self, other: &(dyn named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<resource>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct resourcePtr(pub Arc<GoCell<Option<resource>>>);

impl std::fmt::Display for resourcePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl named for resourcePtr {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const resource = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const resource };
        let __recv = unsafe { &*__recv_ptr };
        resource::name(__recv)
    }
    fn __go_clone_box_named(&self) -> Box<dyn named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_key_text(&self) -> String {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() }
    }
    fn __go_eq_named(&self, other: &(dyn named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<resourcePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn collected(ran: GoChannel<i64>) -> bool {
    let mut seen = Arc::new(GoCell::new(Some(0i64)));
    for _ in 0..((20) as i64) {
        runtime::g_c();
        time::sleep(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::MILLISECOND) as i64))))))));
        while { let __tmp_x = (ran.len() as i64); let __tmp_y = 0; __tmp_x > __tmp_y } {
        ran.recv().unwrap_or_default();
        { let mut guard = seen.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    return { let __tmp_x = { let __v = (*seen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x > __tmp_y };
}

///go:noinline
pub fn finalize_with_a_capture(ran: GoChannel<i64>) {
    for i in 0..((100) as i64) {
        let mut r = Arc::new(GoCell::new(Some(resource { id: Arc::new(GoCell::new(Some(i))), ..Default::default() })));
        let i_closure_clone = i.clone(); let ran_closure_clone = ran.clone(); runtime::set_finalizer(r.clone(), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<resource>>>| {
        { let __send_chan = &ran_closure_clone; let __send_value = i_closure_clone; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn(Arc<GoCell<Option<resource>>>) -> () + Send + Sync>))));
    }
}

///go:noinline
pub fn watched(i: Arc<GoCell<Option<i64>>>, ran: GoChannel<i64>) -> Arc<GoCell<Option<resource>>> {
    let mut r = Arc::new(GoCell::new(Some(resource { id: Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })));
    let ran_closure_clone = ran.clone(); runtime::set_finalizer(r.clone(), Arc::new(GoCell::new(Some(Arc::new(move |r: Arc<GoCell<Option<resource>>>| {
        { let __send_chan = &ran_closure_clone; let __send_value = { let __sent = (*(*r.lock().unwrap().as_ref().unwrap()).id.lock().unwrap().as_ref().unwrap()); __sent }; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn(Arc<GoCell<Option<resource>>>) -> () + Send + Sync>))));
    return r.clone();
}

///go:noinline
pub fn keep_functions_beside_resources(ran: GoChannel<i64>) -> Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>>>> {
    let mut kept: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>>>> = Arc::new(GoCell::new(None));

    for i in 0..((100) as i64) {
        let mut r = watched(Arc::new(GoCell::new(Some(i))), ran.clone());
        let i_closure_clone = i.clone(); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = kept.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        i_closure_clone
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *kept.lock().unwrap() = __slice_header; };
        runtime::keep_alive(r.clone());
    }
    return kept.clone();
}

///go:noinline
pub fn delete_from_a_map(ran: GoChannel<i64>) -> Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<resource>>>>>>> {
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<resource>>>>::from([]))));
    for i in 0..((100) as i64) {
        { let __map_key = i; let __map_value = watched(Arc::new(GoCell::new(Some(i))), ran.clone()); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    for i in 0..((100) as i64) {
        { let __map_handle = m.clone(); let __delete_key = &i; let mut __map_guard = __map_handle.lock().unwrap(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
    }
    return m.clone();
}

///go:noinline
pub fn clear_a_map(ran: GoChannel<i64>) -> Arc<GoCell<Option<BTreeMap<GonamedInterfaceKey, Arc<GoCell<Option<Box<dyn named + Send + Sync>>>>>>>> {
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<GonamedInterfaceKey, Arc<GoCell<Option<Box<dyn named + Send + Sync>>>>>::from([]))));
    for i in 0..((100) as i64) {
        { let __map_key = GonamedInterfaceKey::new(Arc::new(GoCell::new(Some(Box::new(resourcePtr(watched(Arc::new(GoCell::new(Some(i))), ran.clone()).clone())) as Box<dyn named + Send + Sync>)))); let __map_value = Arc::new(GoCell::new(Some(Box::new(resourcePtr(Arc::new(GoCell::new(Some(resource { id: Arc::new(GoCell::new(Some(i))), ..Default::default() }))).clone())) as Box<dyn named + Send + Sync>))); (*m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    { let __clear_holder = m.clone(); let mut __clear_guard = __clear_holder.lock().unwrap(); if let Some(__clear_map) = __clear_guard.as_mut() { __clear_map.clear(); } };
    return m.clone();
}

///go:noinline
pub fn pass_through_a_channel(ran: GoChannel<i64>) -> GoChannel<Arc<GoCell<Option<resource>>>> {
    let mut c = GoChannel::<Arc<GoCell<Option<resource>>>>::new_buffered((COUNT) as usize);
    for i in 0..((100) as i64) {
        { let __send_chan = &c; let __send_value = { let __sent = watched(Arc::new(GoCell::new(Some(i))), ran.clone()).clone(); __sent }; __send_chan.send(__send_value); }
    }
    for _ in 0..((100) as i64) {
        c.recv().unwrap_or_default();
    }
    c.clone()
}

///go:noinline
pub fn call_method_values(ran: GoChannel<i64>) -> i64 {
    let mut total: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    for i in 0..((100) as i64) {
        let mut f = Arc::new(GoCell::new(Some({ let __recv = watched(Arc::new(GoCell::new(Some(i))), ran.clone()); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut resource = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut resource }; unsafe { &mut *__recv_ptr }.name() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })));
        { let __rhs = ({ let __len = (*{
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64; let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    return { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    let mut ran = GoChannel::<i64>::new_buffered((COUNT) as usize);
    finalize_with_a_capture(ran.clone());
    println!("{} {}", format!("{}", "a finalizer that captures:".to_string()), format!("{}", collected(ran.clone())));
    let mut functions = keep_functions_beside_resources(ran.clone());
    let mut functions = { let __slice_header = GoSliceHeader::go_slice_header(&functions); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {} {}", format!("{}", "functions beside resources:".to_string()), format!("{}", collected(ran.clone())), format!("{}", { let __f_holder = { let __seq = { let __seq_holder = functions.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = COUNT; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }; let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }));
    let mut m = delete_from_a_map(ran.clone());
    println!("{} {} {}", format!("{}", "deleted from a map:".to_string()), format!("{}", collected(ran.clone())), format!("{}", ({ let __len = (*m.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut n = clear_a_map(ran.clone());
    println!("{} {} {}", format!("{}", "cleared from a map:".to_string()), format!("{}", collected(ran.clone())), format!("{}", ({ let __len = (*n.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut c = pass_through_a_channel(ran.clone());
    println!("{} {} {}", format!("{}", "received from a channel:".to_string()), format!("{}", collected(ran.clone())), format!("{}", c.len()));
    let mut total = call_method_values(ran.clone());
    println!("{} {} {}", format!("{}", "method values:".to_string()), format!("{}", collected(ran.clone())), format!("{}", total));
}

impl GoValueClone for resource {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
