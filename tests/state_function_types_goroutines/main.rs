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

/// A function type that returns itself, the state function idiom of
/// hand-written lexers: each state does its work and returns the next one.
#[derive(Debug, Clone)]
pub struct lexer {
    pub input: Arc<GoCell<Option<String>>>,
    pub pos: Arc<GoCell<Option<i64>>>,
    pub items: Arc<GoCell<Option<Vec<String>>>>,
}

impl lexer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.input.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.pos.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            input: __go_clone_0_0,
            pos: __go_clone_1_0,
            items: __go_clone_2_0,
        }
    }
}


impl Default for lexer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            input: __go_default_0_0,
            pos: __go_default_1_0,
            items: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for lexer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.input.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.pos.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_slice(&self.items));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub type stateFn = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>>>>;

#[derive(Clone)]
pub struct stateFnRet(pub stateFn);

impl Default for stateFnRet {
    fn default() -> Self {
        stateFnRet(Arc::new(GoCell::new(None)))
    }
}


/// A counter as a chain of closures.
pub type step_ = Arc<GoCell<Option<Arc<dyn Fn() -> step_Ret + Send + Sync>>>>;

#[derive(Clone)]
pub struct step_Ret(pub step_);

impl Default for step_Ret {
    fn default() -> Self {
        step_Ret(Arc::new(GoCell::new(None)))
    }
}


#[derive(Clone, Default)]
pub struct machine {
    pub state: step_,
}

impl machine {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.state.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            state: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for machine {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub fn lex_text(l: Arc<GoCell<Option<lexer>>>) -> stateFnRet {
    if {
        let __tmp_x = ((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64);
        let __tmp_y = (({ let __len = (*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64);
        __tmp_x >= __tmp_y
    } {
        return stateFnRet(Arc::new(GoCell::new(None)));
    }
    if {
        let __tmp_x = { let __s = &((*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap())) as usize] };
        let __tmp_y = ('{' as u8) as u8;
        __tmp_x == __tmp_y
    } {
        return stateFnRet(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_action(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>))));
    }
    let mut start = Arc::new(GoCell::new(Some({ let __selector_holder = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    while {
        let __go_cond_0 = {
            let __tmp_x = ((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64);
            let __tmp_y = (({ let __len = (*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64);
            __tmp_x < __tmp_y
        };
        if __go_cond_0 {
            let __go_cond_1 = {
                let __tmp_x = { let __s = &((*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).clone()); __s.as_bytes()[((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap())) as usize] };
                let __tmp_y = ('{' as u8) as u8;
                __tmp_x != __tmp_y
            };
            __go_cond_1
        } else {
            false
        }
    } {
        { let __target = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*l.lock().unwrap().as_ref().unwrap()).items.clone(); let __append_value = format!("{}{}", "text:".to_string(), (*Arc::new(GoCell::new(Some({ let __s = &((*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __v = (*start.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __high = ((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap())) as usize; __s[__low..__high].to_string() }))).lock().unwrap().as_ref().unwrap())); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*l.lock().unwrap().as_ref().unwrap()).items.lock().unwrap() = __slice_header; };
    stateFnRet(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_text(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>))))
}

pub fn lex_action(l: Arc<GoCell<Option<lexer>>>) -> stateFnRet {
    let mut end = strings::index_byte(Arc::new(GoCell::new(Some({ let __s = &((*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).clone()); let __low = ((*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap())) as usize; __s[__low..].to_string() }))), Arc::new(GoCell::new(Some(('}' as u8) as u8))));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*l.lock().unwrap().as_ref().unwrap()).items.clone(); let __append_value = format!("{}{}", "action:".to_string(), (*Arc::new(GoCell::new(Some({ let __s = &((*(*l.lock().unwrap().as_ref().unwrap()).input.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __tmp_x = (*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let __high = ({ let __tmp_x = (*{ let __field = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = end; __tmp_x + __tmp_y }) as usize; __s[__low..__high].to_string() }))).lock().unwrap().as_ref().unwrap())); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*l.lock().unwrap().as_ref().unwrap()).items.lock().unwrap() = __slice_header; };
    { let __target = (*l.lock().unwrap().as_ref().unwrap()).pos.clone(); let __rhs = { let __tmp_x = end; let __tmp_y = 1; __tmp_x + __tmp_y }; let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    stateFnRet(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_text(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>))))
}

pub fn run(l: Arc<GoCell<Option<lexer>>>) {
    let mut state = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_text(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>)));
    while { let __nil_result = (*state.lock().unwrap()).is_some(); __nil_result } {
        { let __func_value = GoFuncValue::go_func_value(&(({
            let __f: Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync> = state.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                l.clone()
            )
        }).0)); *state.lock().unwrap() = __func_value; };
    }
}

pub fn countdown(n: Arc<GoCell<Option<i64>>>, out: Arc<GoCell<Option<Vec<i64>>>>) -> step_Ret {
    let n_closure_clone = n.clone(); let out_closure_clone = out.clone(); step_Ret(Arc::new(GoCell::new(Some(Arc::new(move || -> step_Ret {
        { let new_val = { let __append_target = out_closure_clone.clone(); let __append_value = ({ let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; let __cloned_val = { let __guard = new_val.lock().unwrap(); (*__guard).clone() }; *out_closure_clone.lock().unwrap() = __cloned_val; };
        if { let __tmp_x = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        return step_Ret(Arc::new(GoCell::new(None)));
    }
        step_Ret((countdown(
            Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))),
            out_closure_clone.clone()
        )).0)
    }) as Arc<dyn Fn() -> step_Ret + Send + Sync>))))
}

/// The same program with a goroutine, so every value is behind a lock.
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
    let mut l = Arc::new(GoCell::new(Some(lexer { input: Arc::new(GoCell::new(Some("hello {name} and {age}!".to_string()))), ..Default::default() })));
    run(l.clone());
    println!("{}", format!("{}", (*strings::join({ let __field = (*l.lock().unwrap().as_ref().unwrap()).items.clone(); __field }, Arc::new(GoCell::new(Some("|".to_string())))).lock().unwrap().as_ref().unwrap())));
    let mut s: stateFn = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_action(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>)));
    println!("{} {}", format!("{}", { let __nil_result = (*s.lock().unwrap()).is_some(); __nil_result }), format!("{}", { let __nil_result = (*({
        let __f: Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync> = s.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(lexer { input: Arc::new(GoCell::new(Some("{x}".to_string()))), ..Default::default() })))
        )
    }).0.lock().unwrap()).is_some(); __nil_result }));
    let mut seen: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));
    let mut m = Arc::new(GoCell::new(Some(machine { state: (countdown(Arc::new(GoCell::new(Some(3))), seen.clone())).0, ..Default::default() })));
    while { let __nil_target = (*m.lock().unwrap().as_ref().unwrap()).state.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result } {
        { let new_val = Arc::new(GoCell::new(GoFuncValue::go_func_value(&(({ let __f_holder = (*m.lock().unwrap().as_ref().unwrap()).state.clone(); let __f: Arc<dyn Fn() -> step_Ret + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).0)))); (*m.lock().unwrap().as_mut().unwrap()).state = new_val; };
    }
    println!("{}", format!("{}", format_slice(&seen)));
    let mut states = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>>>>>::from([("text".to_string(), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_text(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>)))), ("action".to_string(), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<lexer>>>| -> stateFnRet { lex_action(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync>))))]))));
    let mut l2 = Arc::new(GoCell::new(Some(lexer { input: Arc::new(GoCell::new(Some("{a}b".to_string()))), ..Default::default() })));
    let mut next = ({ let __f_holder = { let __map = { let __map_holder = states.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"action".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }; let __f: Arc<dyn Fn(Arc<GoCell<Option<lexer>>>) -> stateFnRet + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(l2.clone()) }).0;
    let mut next = Arc::new(GoCell::new(GoFuncValue::go_func_value(&next)));
    println!("{} {}", format!("{}", { let __nil_result = (*next.lock().unwrap()).is_some(); __nil_result }), format!("{}", { let __slice_field = (*l2.lock().unwrap().as_ref().unwrap()).items.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*{ let __field = (*l2.lock().unwrap().as_ref().unwrap()).items.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())) } }));
}

impl GoValueClone for lexer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for machine {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
