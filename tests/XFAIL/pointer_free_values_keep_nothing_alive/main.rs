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
pub struct block {
    pub data: Arc<GoCell<Option<[u8; 1048576]>>>,
}

impl block {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.data.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            data: __go_clone_0_0,
        }
    }
}


impl Default for block {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1048576, _>(|_| 0))));
        Self {
            data: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for block {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.data));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) static bytes_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u8>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static words: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<u64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static trio: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<AnonymousStruct1>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *bytes_1.lock().unwrap() = Some(Vec::nil());
    *words.lock().unwrap() = Some(Vec::nil());
    *trio.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *bytes_1.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(vec![0u8; ({ let __tmp_x = 3; let __tmp_y = 8; __tmp_x * __tmp_y }) as usize]))).lock().unwrap().as_ref().unwrap()).clone());
    *words.lock().unwrap() = Some((*Arc::new(GoCell::new(Some(vec![0u64; (3) as usize]))).lock().unwrap().as_ref().unwrap()).clone());
    *trio.lock().unwrap() = Some(Arc::new(GoCell::new(Some(AnonymousStruct1::default()))));
}


fn main() {
    go_install_panic_exit();
    ::encoding_binary::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::time::__go_init_all();

    __go_init_all();
    let mut freed = GoChannel::<String>::new_buffered(9 as usize);
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); let freed_thread = freed.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        for name in &vec!["bytes".to_string(), "words".to_string(), "trio".to_string()] {
        for i in 0..((3) as i64) {
        let mut b = Arc::new(GoCell::new(Some(block::default())));
        let freed_thread_closure_clone = freed_thread.clone(); let name_closure_clone = name.clone(); runtime::set_finalizer(b.clone(), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<block>>>| {
        { let __send_chan = &freed_thread_closure_clone; let __send_value = name_closure_clone.clone(); __send_chan.send(__send_value); }
    }) as Arc<dyn Fn(Arc<GoCell<Option<block>>>) -> () + Send + Sync>))));
        let mut addr = Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&b) as usize))).lock().unwrap().as_ref().unwrap()) as usize)));
        { let _switch_val = (*name).clone();
    if _switch_val == ("bytes".to_string()) {
            { let mut __recv_value = (*encoding_binary::LittleEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint64(
                Arc::new(GoCell::new(Some({
                    let __seq_holder = bytes_1.clone();
                    let __seq_guard = __seq_holder.lock().unwrap();
                    let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
                    let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
                    std::mem::drop(__seq_guard);
                    let __low = ({ let __tmp_x = 8; let __tmp_y = i; __tmp_x * __tmp_y }) as usize;
                    let __high = __seq.len();
                    let __max = __source_cap;
                    __seq.reslice3_zeroed(__low, __high, __max)
                }))),
                Arc::new(GoCell::new(Some(({ let __v = (*addr.lock().unwrap().as_ref().unwrap()); __v }) as u64))),
            ); __result };
        } else if _switch_val == ("words".to_string()) {
            { let __idx = (i) as usize; let __rhs = (*Arc::new(GoCell::new(Some(({ let __v = (*addr.lock().unwrap().as_ref().unwrap()); __v }) as u64))).lock().unwrap().as_ref().unwrap()).clone(); (*words.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        } else if _switch_val == ("trio".to_string()) {
            { unimplemented!("unsafe.Pointer dereference assignment"); };
        }
    }
    }
    };
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    let mut seen = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<bool>>>>::from([]))));
    let mut deadline = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((5 as i64 * time::SECOND) as i64))))))));
    while { let __tmp_x = (({ let __len = (*seen.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 3; __tmp_x < __tmp_y } {
        runtime::g_c();
        {
    let __go_select_channel_0 = freed.clone();
    let __go_select_channel_1 = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::MILLISECOND) as i64)))))))).clone();
    let __go_select_channel_2 = deadline.clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let name = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut name = Arc::new(GoCell::new(Some(name)));
            { let __map_key = ({ let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(true))); (*seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
            break;
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            break;
        }
        if let Some(_) = __go_select_channel_2.try_recv_select() {
            let mut names: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
            for (name, _) in { let __range_holder = seen.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = names.clone(); let __append_value = name.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *names.lock().unwrap() = __slice_header; };
    }
            sort::strings(names.clone());
            println!("{} {}", format!("{}", "freed only from".to_string()), format!("{}", format_slice(&names)));
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
    }
    println!("{}", format!("{}", "freed from bytes, words and a struct of uintptrs".to_string()));
    runtime::keep_alive(bytes_1.clone());
    runtime::keep_alive(words.clone());
    runtime::keep_alive(trio.clone());
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<usize>>>,
    pub b: Arc<GoCell<Option<usize>>>,
    pub c: Arc<GoCell<Option<usize>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_2 = { let __guard = self.c.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
            c: __go_clone_0_2,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_2 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
            c: __go_default_0_2,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.c.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for block {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
