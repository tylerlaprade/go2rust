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


/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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

fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

#[allow(dead_code)]
fn go_any_handle_copy(handle: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let __copy = match handle.lock().unwrap().as_ref() {
        None => None,
        Some(value) => match go_any_try_clone(&**value) {
            Some(copy) => Some(copy),
            None => return handle.clone(),
        },
    };
    Arc::new(GoCell::new(__copy))
}

/// Stores Go's copy of source's value in target's cell. A source that no
/// one else holds gives up its value; a value whose type has no copy comes
/// back for the caller to share instead.
#[allow(dead_code)]
fn go_any_store(target: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, source: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Option<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> {
    if Arc::ptr_eq(target, &source) {
        return None;
    }
    let __value = if Arc::strong_count(&source) == 1 {
        source.lock().unwrap().take()
    } else {
        let __copy = match source.lock().unwrap().as_ref() {
            None => None,
            Some(value) => match go_any_try_clone(&**value) {
                Some(copy) => Some(copy),
                None => return Some(source.clone()),
            },
        };
        __copy
    };
    *target.lock().unwrap() = __value;
    None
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

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return "func()" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return "func(string) string" }
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>>() { return "func(int) interface {}" }
    if val.is::<GoNilAny>() { return "<nil>" }
    std::any::type_name_of_val(val)
}

#[derive(Debug, Clone)]
pub struct Greeter {
    pub name: Arc<GoCell<Option<String>>>,
}

impl Greeter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for Greeter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Greeter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl Greeter {
    pub fn greet(&self, s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*self.name.clone().lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", " greets ".to_string()));
            __s.push_str(&format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s
        })));
    }

    pub fn rename(&mut self, s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        { let new_val = s.lock().unwrap().as_ref().unwrap().clone(); *self.name.lock().unwrap() = Some(new_val); };
        return { let __owned = s.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }
}

pub fn shout(s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    strings::to_upper(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))
}

pub fn self_(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> { self_(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>)))
}

pub fn call(h: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, arg: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = h.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>()).is_some() {
        let r#fn = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = r#fn.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = arg.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
            )
        };;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>()).is_some() {
        let r#fn = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = r#fn.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };;
        return Arc::new(GoCell::new(Some("called".to_string())));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>>()).is_some() {
        let r#fn = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", "self-returning ".to_string()), format!("{}", !{ let __nil_result = (*{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = r#fn.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some(1)))
            )
        }.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result })))));;
    } else {
        let r#fn = _ts_subject.clone();
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("not a func: {}", { let __type_name = match h.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }))));;
    }
    }
    unreachable!();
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

    let mut v: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>> = Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { shout(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)));
    let mut lit = Arc::new(GoCell::new(Some(Arc::new(move |s: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "!".to_string()))));
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)));
    let mut g = Arc::new(GoCell::new(Some(Greeter { name: Arc::new(GoCell::new(Some("bo".to_string()))), ..Default::default() })));
    let mut hs = Arc::new(GoCell::new(Some(vec![Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { shout(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new({ let __func_value = (*v.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new({ let __func_value = (*lit.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some({ let mut __recv = { let __v = (*g.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.greet(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some({ let __recv = g.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut Greeter = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Greeter }; unsafe { &mut *__recv_ptr }.rename(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>, Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> { self_(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>, Box::new(42i64) as Box<dyn Any + Send + Sync>])));
    { let __range_holder = hs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for h in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        println!("{}", format!("{}", (*call(Arc::new(GoCell::new(Some(go_any_clone(h.as_ref())))), Arc::new(GoCell::new(Some("hi".to_string())))).lock().unwrap().as_ref().unwrap())));
    } }
    println!("{}", format!("{}", (*{ let __field = (*g.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    let mut direct: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { shout(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>)));
    let (mut f, mut ok) = ({
        let val = direct.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() {
                (typed_val.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>)), false)
        }
    });
    let mut f = Arc::new(GoCell::new(GoFuncValue::go_func_value(&f)));
    let (_, mut notInt) = ({
        let val = direct.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>>>>() {
                (typed_val.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>>)), false)
        }
    });
    println!("{} {} {}", format!("{}", ok), format!("{}", (*{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some("x".to_string())))
        )
    }.lock().unwrap().as_ref().unwrap())), format!("{}", notInt));
    let mut copied = Arc::new(GoCell::new(Some({ let __idx = (0) as usize; let __seq_holder = hs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })));
    println!("{}", format!("{}", (*call(go_any_handle_copy(&copied), Arc::new(GoCell::new(Some("copy".to_string())))).lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for Greeter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
