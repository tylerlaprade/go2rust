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
use std::thread;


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

/// Pointer methods that copy their receiver into a local and test the
/// local for nil run for a nil receiver, called directly or by fmt.
#[derive(Debug, Clone)]
pub struct Node {
    pub val: Arc<GoCell<Option<i64>>>,
    pub next: Arc<GoCell<Option<Node>>>,
}

impl Node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.val.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            val: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for Node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            val: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl Node {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.val.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { match { let __pointee = (*self.next.lock().unwrap()).clone(); __pointee } { Some(__pointee) => __pointee.__go_pointer_text(), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl Node {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut parts: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
        let mut c = n.clone();
    while { let __nil_result = (*c.lock().unwrap()).is_some(); __nil_result } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = parts.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *parts.lock().unwrap() = __slice_header; };
        { let new_val = (*c.lock().unwrap().as_ref().unwrap()).next.clone(); c = new_val; };
    }
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", "[".to_string()));
            __s.push_str(&format!("{}", (*strings::join(parts.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", "]".to_string()));
            __s
        })));
        } else {
        let mut parts: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
        let mut c = Arc::new(GoCell::new(Some(self.clone())));
    while { let __nil_result = (*c.lock().unwrap()).is_some(); __nil_result } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = parts.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *parts.lock().unwrap() = __slice_header; };
        { let new_val = (*c.lock().unwrap().as_ref().unwrap()).next.clone(); c = new_val; };
    }
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", "[".to_string()));
            __s.push_str(&format!("{}", (*strings::join(parts.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", "]".to_string()));
            __s
        })));
        }
    }

    pub fn len(&self) -> i64 {
        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut count = Arc::new(GoCell::new(Some(0i64)));
        let mut cur = n.clone();
        while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        { let mut guard = count.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).next.clone(); cur = new_val; };
    }
        return { let __v = (*count.lock().unwrap().as_ref().unwrap()).clone(); __v };
        } else {
        let mut count = Arc::new(GoCell::new(Some(0i64)));
        let mut cur = Arc::new(GoCell::new(Some(self.clone())));
        while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        { let mut guard = count.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).next.clone(); cur = new_val; };
    }
        return { let __v = (*count.lock().unwrap().as_ref().unwrap()).clone(); __v };
        }
    }

    pub fn sum(&self) -> i64 {
    let mut total: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

        if let Some(mut n) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut p = n.clone();
    while { let __nil_result = (*p.lock().unwrap()).is_some(); __nil_result } {
        { let __rhs = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap()); let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let new_val = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); p = new_val; };
    }
        return (*total.lock().unwrap().as_ref().unwrap());
        } else {
        let mut p = Arc::new(GoCell::new(Some(self.clone())));
    while { let __nil_result = (*p.lock().unwrap()).is_some(); __nil_result } {
        { let __rhs = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap()); let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let new_val = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); p = new_val; };
    }
        return (*total.lock().unwrap().as_ref().unwrap());
        }
    }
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
    let mut empty: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
    println!("{} {} {}", format!("{}", (*__go_nil_recv_node_string(empty.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", __go_nil_recv_node_len(empty.clone())), format!("{}", __go_nil_recv_node_sum(empty.clone())));
    let mut list = Arc::new(GoCell::new(Some(Node {
        val: Arc::new(GoCell::new(Some(1))),
        next: Arc::new(GoCell::new(Some(Node {
            val: Arc::new(GoCell::new(Some(2))),
            next: Arc::new(GoCell::new(Some(Node { val: Arc::new(GoCell::new(Some(3))), next: Default::default(), ..Default::default() }))).clone(),
            ..Default::default()
        }))).clone(),
        ..Default::default()
    })));
    println!("{} {} {} {}", format!("{}", (*__go_nil_recv_node_string(list.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", __go_nil_recv_node_len(list.clone())), format!("{}", __go_nil_recv_node_sum(list.clone())), format!("{}", __go_nil_recv_node_len({ let __field = (*{ let __base = (*{ let __base = (*list.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).next.clone(); __field })));
    println!("{} {}", format!("{}", { let __pointer = list.clone(); let v = &__pointer; (*__go_nil_recv_node_string(v.clone()).lock().unwrap().as_ref().unwrap()).clone() }), format!("{}", { let __pointer = empty.clone(); let v = &__pointer; (*__go_nil_recv_node_string(v.clone()).lock().unwrap().as_ref().unwrap()).clone() }));
}

pub fn __go_nil_recv_node_len(n: Arc<GoCell<Option<Node>>>) -> i64 {
    let mut count = Arc::new(GoCell::new(Some(0i64)));
    let mut cur = n.clone();
    while { let __nil_result = (*cur.lock().unwrap()).is_some(); __nil_result } {
        { let mut guard = count.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*cur.lock().unwrap().as_ref().unwrap()).next.clone(); cur = new_val; };
    }
    return { let __v = (*count.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn __go_nil_recv_node_string(n: Arc<GoCell<Option<Node>>>) -> Arc<GoCell<Option<String>>> {
    let mut parts: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    let mut c = n.clone();
    while { let __nil_result = (*c.lock().unwrap()).is_some(); __nil_result } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = parts.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*{ let __field = (*c.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *parts.lock().unwrap() = __slice_header; };
        { let new_val = (*c.lock().unwrap().as_ref().unwrap()).next.clone(); c = new_val; };
    }
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", "[".to_string()));
        __s.push_str(&format!("{}", (*strings::join(parts.clone(), Arc::new(GoCell::new(Some(" ".to_string())))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", "]".to_string()));
        __s
    })));
}

pub fn __go_nil_recv_node_sum(n: Arc<GoCell<Option<Node>>>) -> i64 {
    let mut total: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let mut p = n.clone();
    while { let __nil_result = (*p.lock().unwrap()).is_some(); __nil_result } {
        { let __rhs = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).val.clone(); __field }.lock().unwrap().as_ref().unwrap()); let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let new_val = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); p = new_val; };
    }
    return (*total.lock().unwrap().as_ref().unwrap());
}

impl GoValueClone for Node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
