#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};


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

/// Handler takes interfaces another package declares: func literals, method
/// values, unnamed func types of the same signature and calls all agree.
pub type Handler = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>;


pub type Copier = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>>;


#[derive(Debug, Clone)]
pub struct Stats {
    pub count: Arc<GoCell<Option<i64>>>,
}

impl Stats {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.count.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            count: __go_clone_0_0,
        }
    }
}


impl Default for Stats {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            count: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.count.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Stats {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.count.lock().unwrap().as_ref().cloned() }; let __right = { other.count.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct Server {
    pub on_event: Handler,
    pub saved: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>,
}

impl Server {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.on_event.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.saved.clone();
        Self {
            on_event: __go_clone_0_0,
            saved: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", (*self.saved.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl Stats {
    pub fn handler(&mut self, tag: Arc<GoCell<Option<String>>>) -> Handler {
        let mut s_closure_clone = (*self).clone(); let tag_closure_clone = tag.clone(); return Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let mut s_closure_clone = s_closure_clone.clone();
        { let __target = s_closure_clone.count.clone(); let __rhs = (*n.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        if { let __tmp_x = ({ let __v = (*tag_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "fail".to_string(); __tmp_x == __tmp_y } {
        return Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("{}{}", "failed ".to_string(), { let __v = (*tag_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }))))));
    }
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)));
    }
}

pub fn run(h: Handler, n: Arc<GoCell<Option<i64>>>) {
    {
        let mut err = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                context::background().clone(),
                Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            println!("{} {}", format!("{}", "err:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
        }
    }
}

pub fn run_plain(h: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>) {
    println!("{} {}", format!("{}", "plain:".to_string()), format!("{}", { let __text = match {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = h.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            context::t_o_d_o().clone(),
            Arc::new(GoCell::new(Some(4)))
        )
    }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
}

fn main() {
    go_install_panic_exit();
    ::context::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    run(
        Arc::new(GoCell::new(Some(Arc::new(move |ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        println!("{} {} {}", format!("{}", "got".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __nil_result = (*{ let __recv = (*ctx.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }.lock().unwrap()).is_none(); __nil_result }));
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))),
        Arc::new(GoCell::new(Some(3)))
    );
    let mut s = Arc::new(GoCell::new(Some(Stats { count: Arc::new(GoCell::new(Some(0))) })));
    run(
        { let __recv = s.clone(); let __recv_ptr: *mut Stats = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Stats }; let __result = unsafe { &mut *__recv_ptr }.handler(Arc::new(GoCell::new(Some("x".to_string())))); __result },
        Arc::new(GoCell::new(Some(2)))
    );
    run(
        { let __recv = s.clone(); let __recv_ptr: *mut Stats = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Stats }; let __result = unsafe { &mut *__recv_ptr }.handler(Arc::new(GoCell::new(Some("fail".to_string())))); __result },
        Arc::new(GoCell::new(Some(5)))
    );
    println!("{} {}", format!("{}", "count".to_string()), format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).count.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut h: Handler = Arc::new(GoCell::new(Some(Arc::new(move |ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("bad {}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)));
    run(Arc::new(GoCell::new({ let __func_value = (*h.lock().unwrap()).clone(); __func_value })), Arc::new(GoCell::new(Some(1))));
    run_plain(Arc::new(GoCell::new(Some(Arc::new(move |ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(format!("plain {}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>))));
    run_plain(Arc::new(GoCell::new({ let __func_value = (*h.lock().unwrap()).clone(); __func_value })));
    let mut handlers = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>>>>>>>>>::from([]))));
    { let __map_key = "a".to_string(); let __map_value = { let __slice = { let __map_holder = handlers.clone(); let __lookup_key = &"a".to_string(); let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_values = vec![
        Arc::new(GoCell::new({ let __func_value = (*h.lock().unwrap()).clone(); __func_value })),
        { let __recv = s.clone(); let __recv_ptr: *mut Stats = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Stats }; let __result = unsafe { &mut *__recv_ptr }.handler(Arc::new(GoCell::new(Some("y".to_string())))); __result },
    ]; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) }; (*handlers.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __range_holder = { let __map = { let __map_holder = handlers.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"a".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for f in __range_values.iter().cloned() {
        println!("{}", format!("{}", { let __text = match {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                context::background().clone(),
                Arc::new(GoCell::new(Some(1)))
            )
        }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    } }
    println!("{} {}", format!("{}", "count".to_string()), format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).count.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut nilCheck = Arc::new(GoCell::new(Some(Arc::new(move |ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        if { let __nil_result = (*ctx.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("nil context".to_string())))));
    }
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync>)));
    let mut nilCheck = Arc::new(GoCell::new(GoFuncValue::go_func_value(&nilCheck)));
    println!("{} {}", format!("{}", { let __text = match {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = nilCheck.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(0)))
        )
    }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = nilCheck.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            context::background().clone(),
            Arc::new(GoCell::new(Some(0)))
        )
    }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut srv = Arc::new(GoCell::new(Some(Server { on_event: Default::default(), saved: Default::default() })));
    let srv_closure_clone = srv.clone(); { let __func_lit_target = (*srv_closure_clone.lock().unwrap().as_ref().unwrap()).on_event.clone(); let new_val = { let srv_closure_clone_closure_clone = srv_closure_clone.clone(); Arc::new(move |ctx: Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        { let __iface_handle = ctx.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*srv_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).saved.lock().unwrap() = __iface_value; };
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> }; *__func_lit_target.lock().unwrap() = Some(new_val); };
    let (mut ctx, mut cancel) = context::with_cancel(context::background().clone());
    let mut cancel = Arc::new(GoCell::new(GoFuncValue::go_func_value(&cancel)));
    let _ = { let __f_holder = (*srv.lock().unwrap().as_ref().unwrap()).on_event.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn context::r#mod::Context + Send + Sync>>>>, Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(ctx.clone(), Arc::new(GoCell::new(Some(9)))) };
    {
        let __f: GoCancelFunc = cancel.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    };
    println!("{}", format!("{}", { let __text = match { let mut __recv = (*(*srv.lock().unwrap().as_ref().unwrap()).saved.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.err(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut copyAll: Copier = Arc::new(GoCell::new(Some(Arc::new(move |dst: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, src: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>| -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        io::copy(dst.clone(), src.clone())
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>)));
    let mut sb: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let (mut n, mut err) = { let __call_arg1 = Arc::new(GoCell::new(Some(Box::new(strings::reader::ReaderPtr(strings::new_reader(Arc::new(GoCell::new(Some("hello".to_string())))).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>))); {
    let __f: Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> = copyAll.lock().unwrap().as_ref().unwrap().clone();
    (__f)(
        Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(sb.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))),
        __call_arg1
    )
} };
    println!("{} {} {}", format!("{}", n), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __recv = sb.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for Stats {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Server {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
