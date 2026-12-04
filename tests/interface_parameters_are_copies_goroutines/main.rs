#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display};
use std::sync::{Arc};
use std::thread;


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

pub trait Handler: std::fmt::Display + Any {
    fn __go_clone_box_handler(&self) -> Box<dyn Handler + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_handler(&self, other: &(dyn Handler + Send + Sync)) -> bool;
    fn serve(&self, depth: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn Handler + Send + Sync> {
    fn clone(&self) -> Self {
        Handler::__go_clone_box_handler(self.as_ref())
    }
}

pub type HandlerFunc = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>;

#[derive(Clone)]
pub struct HandlerFuncAsHandler(pub HandlerFunc);

impl std::fmt::Display for HandlerFuncAsHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<HandlerFuncAsHandler>")
    }
}

impl Handler for HandlerFuncAsHandler {
    fn serve(&self, depth: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        HandlerFuncMethods::serve(&self.0, depth.clone())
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


pub trait HandlerFuncMethods {
    fn serve(&self, depth: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>>;
}

impl HandlerFuncMethods for HandlerFunc {
    fn serve(&self, depth: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = depth.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        }
    }
}

pub fn wrap(tag: Arc<GoCell<Option<String>>>) -> Middleware {
    let tag_closure_clone = tag.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |next: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>| -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> {
        let mut next = Arc::new(GoCell::new((*next.lock().unwrap()).clone()));
        let next_closure_clone = next.clone(); let tag_closure_clone_closure_clone = tag_closure_clone.clone(); return Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |depth: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        if { let __tmp_x = { let __v = (*depth.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x > __tmp_y } {
        return Arc::new(GoCell::new(Some("too deep".to_string())));
    }
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*tag_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", "(".to_string()));
            __s.push_str(&format!("{}", (*{ let __recv = (*next_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.serve(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*depth.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })))); __result }.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", ")".to_string()));
            __s
        })));
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))))) as Box<dyn Handler + Send + Sync>)));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync>)));
}

pub fn replace(mut h: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    let mut h: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> = Arc::new(GoCell::new(h.lock().unwrap().as_ref().map(|__v| Handler::__go_clone_box_handler(__v.as_ref()))));
    let mut h = Arc::new(GoCell::new((*h.lock().unwrap()).clone()));
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("replaced".to_string())))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))))) as Box<dyn Handler + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *h.lock().unwrap() = __iface_value; };
    return { let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.serve(Arc::new(GoCell::new(Some(0)))); __result };
}

pub fn later(err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>> {
    let mut err = Arc::new(GoCell::new((*err.lock().unwrap()).clone()));
    let err_closure_clone = err.clone(); Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __err_source = err_closure_clone.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) }
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)))
}

pub fn writer(w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync>>>> {
    let mut w = Arc::new(GoCell::new((*w.lock().unwrap()).clone()));
    let w_closure_clone = w.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| {
        io::write_string(w_closure_clone.clone(), Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync>)));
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

    let mut h: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("core".to_string())))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))))) as Box<dyn Handler + Send + Sync>)));
    let mut mws = Arc::new(GoCell::new(Some(vec![wrap(Arc::new(GoCell::new(Some("a".to_string())))), wrap(Arc::new(GoCell::new(Some("b".to_string()))))])));
    let mut i = Arc::new(GoCell::new(Some({ let __tmp_x = (({ let __len = (*mws.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 1; __tmp_x - __tmp_y })));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x >= __tmp_y } {
        { let __iface_handle = { let __f_holder = { let __seq = { let __seq_holder = mws.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(h.clone()) }.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *h.lock().unwrap() = __iface_value; };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
    println!("{}", format!("{}", (*{ let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.serve(Arc::new(GoCell::new(Some(0)))); __result }.lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*replace(h.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*h.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.serve(Arc::new(GoCell::new(Some(0)))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut err = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("first".to_string())))));
    let mut get = later({ let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    let mut get = Arc::new(GoCell::new(GoFuncValue::go_func_value(&get)));
    { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("second".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    println!("{} {}", format!("{}", { let __text = match {
        let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = get.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut a: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));let mut b: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut w: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(a.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>)));
    let mut put = writer(w.clone());
    let mut put = Arc::new(GoCell::new(GoFuncValue::go_func_value(&put)));
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(b.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *w.lock().unwrap() = __iface_value; };
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> = put.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("hello".to_string())))
        )
    };
    println!("{} {} {}", format!("{}", (*{ let __recv = a.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.len(); __result }), format!("{}", { let __nil_result = (*w.lock().unwrap()).is_some(); __nil_result }));
    let mut done = GoChannel::<String>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut g: Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(HandlerFuncAsHandler(Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("inner".to_string())))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))))) as Box<dyn Handler + Send + Sync>)));;
        { let __iface_handle = { let __f_holder = wrap(Arc::new(GoCell::new(Some("x".to_string())))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Handler + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(g.clone()) }.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *g.lock().unwrap() = __iface_value; };;
        { let __send_chan = &done_thread; let __send_value = (*{ let __recv = (*g.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.serve(Arc::new(GoCell::new(Some(0)))); __result }.lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", done.recv().unwrap_or_default()));
}