#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex};
use std::thread;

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
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>>>> {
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
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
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

pub type Op = Arc<Mutex<Option<Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>>>>;

#[derive(Clone)]
pub struct OpAsApplier(pub Op);

impl std::fmt::Display for OpAsApplier {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<OpAsApplier>")
    }
}

impl Applier for OpAsApplier {
    fn apply(&self, a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>) -> i64 {
        OpMethods::apply(&self.0, a.clone(), b.clone())
    }
    fn __go_clone_box_applier(&self) -> Box<dyn Applier + Send + Sync> {
        Box::new(self.clone())
    }
    fn __go_as_any(&self) -> &dyn std::any::Any {
        &self.0
    }
    fn __go_eq_applier(&self, _other: &(dyn Applier + Send + Sync)) -> bool {
        false
    }
}


pub type Handler = Arc<Mutex<Option<Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>>>>;


pub trait Applier: std::fmt::Display + Any {
    fn __go_clone_box_applier(&self) -> Box<dyn Applier + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_applier(&self, other: &(dyn Applier + Send + Sync)) -> bool;
    fn apply(&self, a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>) -> i64;
}

impl Clone for Box<dyn Applier + Send + Sync> {
    fn clone(&self) -> Self {
        Applier::__go_clone_box_applier(self.as_ref())
    }
}

#[derive(Clone)]
pub struct server {
    pub handle: Handler,
    pub name: Arc<Mutex<Option<String>>>,
}

impl server {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.handle.lock().unwrap(); Arc::new(Mutex::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.name.lock().unwrap(); Arc::new(Mutex::new((*__guard).clone())) };
        Self {
            handle: __go_clone_0_0,
            name: __go_clone_1_0,
        }
    }
}


impl Default for server {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(Mutex::new(None));
        let __go_default_1_0 = Arc::new(Mutex::new(Some(String::new())));
        Self {
            handle: __go_default_0_0,
            name: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for server {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait OpMethods {
    fn apply(&self, a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>) -> i64;
    fn twice(&self, a: Arc<Mutex<Option<i64>>>) -> i64;
}

impl OpMethods for Op {
    fn apply(&self, a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>) -> i64 {
        {
            let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                a.clone(),
                b.clone()
            )
        }
    }

    fn twice(&self, a: Arc<Mutex<Option<i64>>>) -> i64 {
        {
            let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(Mutex::new(Some({
                    let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = self.lock().unwrap().as_ref().unwrap().clone();
                    (__f)(
                        a.clone(),
                        a.clone()
                    )
                }))),
                a.clone()
            )
        }
    }
}

pub trait HandlerMethods {
    fn serve(&self, s: Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>>;
}

impl HandlerMethods for Handler {
    fn serve(&self, s: Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> {
        return Arc::new(Mutex::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", "<".to_string()));
            __s.push_str(&format!("{}", (*{
                let __f: Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync> = self.lock().unwrap().as_ref().unwrap().clone();
                (__f)(
                    Arc::new(Mutex::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
                )
            }.lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", ">".to_string()));
            __s
        })));
    }
}

pub fn run(f: Arc<Mutex<Option<Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>>>>, s: Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> {
    {
        let __f: Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        )
    }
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

    let mut done = GoChannel::<String>::new_buffered(1 as usize);
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        done_thread.send("started".to_string());;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", done.recv().unwrap_or_default()));
    let mut add = Arc::new(Mutex::new(Some(Arc::new(move |a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>| -> i64 {
        return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y };
    }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>)));
    let mut add = Arc::new(Mutex::new(GoFuncValue::go_func_value(&add)));
    let mut f = Arc::new(Mutex::new(Some({ let mut __recv = { let __func_value = { let __func_value = (*add.lock().unwrap()).clone(); __func_value }; Arc::new(Mutex::new(__func_value)) }; Arc::new(move |__arg0: Arc<Mutex<Option<i64>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.apply(__arg0, __arg1) }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> })));
    let mut twice = Arc::new(Mutex::new(Some({ let mut __recv = { let __func_value = { let __func_value = (*add.lock().unwrap()).clone(); __func_value }; Arc::new(Mutex::new(__func_value)) }; Arc::new(move |__arg0: Arc<Mutex<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.twice(__arg0) }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> })));
    { let new_val = Arc::new(move |a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>| -> i64 {
        return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y };
    }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>; *add.lock().unwrap() = Some(new_val); };
    println!("{} {} {}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new(Some(1))),
            Arc::new(Mutex::new(Some(2)))
        )
    }), format!("{}", {
        let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = twice.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new(Some(3)))
        )
    }), format!("{}", add.apply(Arc::new(Mutex::new(Some(3))), Arc::new(Mutex::new(Some(4))))));
    let mut g = Arc::new(Mutex::new(Some(Arc::new(move |__arg0: Op, __arg1: Arc<Mutex<Option<i64>>>, __arg2: Arc<Mutex<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = __recv.apply(__arg1, __arg2); __result } }) as Arc<dyn Fn(Op, Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>)));
    println!("{} {} {}", format!("{}", {
        let __f: Arc<dyn Fn(Op, Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = g.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new({ let __func_value = (*add.lock().unwrap()).clone(); __func_value })),
            Arc::new(Mutex::new(Some(5))),
            Arc::new(Mutex::new(Some(6)))
        )
    }), format!("{}", { let __f = Arc::new(move |__arg0: Op, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = __recv.twice(__arg1); __result } }) as Arc<dyn Fn(Op, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>; (__f)(Arc::new(Mutex::new({ let __func_value = (*add.lock().unwrap()).clone(); __func_value })), Arc::new(Mutex::new(Some(2)))) }), format!("{}", (*{ let __f = Arc::new(move |__arg0: Handler, __arg1: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> { { let __recv = __arg0.clone(); let __result = __recv.serve(__arg1); __result } }) as Arc<dyn Fn(Handler, Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>; (__f)(Arc::new(Mutex::new(Some(Arc::new(move |__arg0: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> { strings::trim_space(__arg0) }) as Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>))), Arc::new(Mutex::new(Some(" x ".to_string())))) }.lock().unwrap().as_ref().unwrap())));
    let mut srv = Arc::new(Mutex::new(Some(server { handle: Arc::new(Mutex::new(Some(Arc::new(move |__arg0: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> { strings::to_upper(__arg0) }) as Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>))), ..Default::default() })));
    let mut serve = Arc::new(Mutex::new(Some({ let mut __recv = { let __func_value = { let __func_value = (*(*srv.lock().unwrap().as_ref().unwrap()).handle.lock().unwrap()).clone(); __func_value }; Arc::new(Mutex::new(__func_value)) }; Arc::new(move |__arg0: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> { let mut __recv = __recv.clone(); __recv.serve(__arg0) }) as Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync> })));
    { let new_val = Arc::new(Mutex::new(Some(Arc::new(move |__arg0: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> { strings::to_lower(__arg0) }) as Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>))); (*srv.lock().unwrap().as_mut().unwrap()).handle = new_val; };
    println!("{} {} {}", format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync> = serve.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new(Some("Go".to_string())))
        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*srv.lock().unwrap().as_ref().unwrap()).handle.clone(); let __result = __recv.serve(Arc::new(Mutex::new(Some("Go".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*run(Arc::new(Mutex::new({ let __func_value = (*serve.lock().unwrap()).clone(); __func_value })), Arc::new(Mutex::new(Some("Rust".to_string())))).lock().unwrap().as_ref().unwrap())));
    let mut named = Arc::new(Mutex::new(Some(server { name: Arc::new(Mutex::new(Some("srv".to_string()))), ..Default::default() })));
    let named_closure_clone = named.clone(); { let __func_lit_target = (*named_closure_clone.lock().unwrap().as_ref().unwrap()).handle.clone(); let new_val = { let named_closure_clone_closure_clone = named_closure_clone.clone(); Arc::new(move |s: Arc<Mutex<Option<String>>>| -> Arc<Mutex<Option<String>>> {
        return Arc::new(Mutex::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", "@".to_string()));
            __s.push_str(&format!("{}", (*{ let __field = (*named_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
            __s
        })));
    }) as Arc<dyn Fn(Arc<Mutex<Option<String>>>) -> Arc<Mutex<Option<String>>> + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", (*{ let __recv = (*named.lock().unwrap().as_ref().unwrap()).handle.clone(); let __result = __recv.serve(Arc::new(Mutex::new(Some("req".to_string())))); __result }.lock().unwrap().as_ref().unwrap())));
    let mut ap: Arc<Mutex<Option<Box<dyn Applier + Send + Sync>>>> = Arc::new(Mutex::new(Some(Box::new(OpAsApplier(add.clone())) as Box<dyn Applier + Send + Sync>)));
    let mut applyIt = Arc::new(Mutex::new(Some({ let mut __recv = ({ let __v = (*ap.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<Mutex<Option<i64>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.apply(__arg0, __arg1) }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> })));
    println!("{} {}", format!("{}", (*ap.lock().unwrap().as_ref().unwrap()).apply(Arc::new(Mutex::new(Some(2))), Arc::new(Mutex::new(Some(5))))), format!("{}", {
        let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = applyIt.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(Mutex::new(Some(3))),
            Arc::new(Mutex::new(Some(3)))
        )
    }));
    let mut ops = Arc::new(Mutex::new(Some(vec![Arc::new(Mutex::new(Some({ let mut __recv = { let __func_value = { let __func_value = (*add.lock().unwrap()).clone(); __func_value }; Arc::new(Mutex::new(__func_value)) }; Arc::new(move |__arg0: Arc<Mutex<Option<i64>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.apply(__arg0, __arg1) }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> }))), Arc::new(Mutex::new(Some({ let mut __recv = { let __func_value = GoFuncValue::go_func_value(&(Arc::new(Mutex::new(Some(Arc::new(move |a: Arc<Mutex<Option<i64>>>, b: Arc<Mutex<Option<i64>>>| -> i64 {
        return { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y };
    }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>))))); Arc::new(Mutex::new(__func_value)) }; Arc::new(move |__arg0: Arc<Mutex<Option<i64>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.apply(__arg0, __arg1) }) as Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> })))])));
    { let __range_holder = ops.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for op in __range_values.iter().cloned() {
        print!("{}{}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<Mutex<Option<i64>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = op.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(Mutex::new(Some(9))),
                Arc::new(Mutex::new(Some(4)))
            )
        }), format!("{}", " ".to_string()));
    } }
    println!();
}

impl GoValueClone for server {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
