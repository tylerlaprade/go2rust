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

#[derive(Debug, Clone)]
pub struct R {
    pub n: Arc<Mutex<Option<i64>>>,
}

impl R {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(Mutex::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for R {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(Mutex::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for R {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for R {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Named: std::fmt::Display + Any {
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool;
    fn string(&self) -> Arc<Mutex<Option<String>>>;
}

impl Clone for Box<dyn Named + Send + Sync> {
    fn clone(&self) -> Self {
        Named::__go_clone_box_named(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct Outer {
    pub r: Arc<Mutex<Option<R>>>,
}

impl Outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r.lock().unwrap(); Arc::new(Mutex::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r: __go_clone_0_0,
        }
    }
}


impl Default for Outer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(Mutex::new(Some(R::default())));
        Self {
            r: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}


impl R {
    pub fn times(&self, a: Arc<Mutex<Option<i64>>>) -> i64 {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y };
    }

    pub fn add(&mut self, a: Arc<Mutex<Option<i64>>>) {
        { let __target = self.n.clone(); let __rhs = (*a.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }

    pub fn string(&self) -> Arc<Mutex<Option<String>>> {
        Arc::new(Mutex::new(Some(format!("{}{}", format!("{}", "R".to_string()), format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()))))))
    }
}

impl Named for R {
    fn string(&self) -> Arc<Mutex<Option<String>>> {
        R::string(self)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<R>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct RPtr(pub Arc<Mutex<Option<R>>>);

impl std::fmt::Display for RPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Named for RPtr {
    fn string(&self) -> Arc<Mutex<Option<String>>> {
        let __recv_ptr: *const R = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const R };
        let __recv = unsafe { &*__recv_ptr };
        R::string(__recv)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<RPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer {
    pub fn add(&mut self, a: Arc<Mutex<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.r.clone();
        let mut guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_mut().unwrap();
        embedded_ref.add(a)
    }

    pub fn string(&self) -> Arc<Mutex<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r.clone();
        let guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_ref().unwrap();
        embedded_ref.string()
    }

    pub fn times(&self, a: Arc<Mutex<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r.clone();
        let guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_ref().unwrap();
        embedded_ref.times(a)
    }
}

impl Named for Outer {
    fn string(&self) -> Arc<Mutex<Option<String>>> {
        Outer::string(self)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Outer>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct OuterPtr(pub Arc<Mutex<Option<Outer>>>);

impl std::fmt::Display for OuterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Named for OuterPtr {
    fn string(&self) -> Arc<Mutex<Option<String>>> {
        let __recv_ptr: *const Outer = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Outer };
        let __recv = unsafe { &*__recv_ptr };
        Outer::string(__recv)
    }
    fn __go_clone_box_named(&self) -> Box<dyn Named + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Named + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_named(&self, other: &(dyn Named + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<OuterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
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
    let mut r = Arc::new(Mutex::new(Some(R { n: Arc::new(Mutex::new(Some(2))), ..Default::default() })));
    println!("{}", format!("{}", { let __f = Arc::new(move |__arg0: Arc<Mutex<Option<R>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).times(__arg1); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<R>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>; (__f)(r.clone(), Arc::new(Mutex::new(Some(3)))) }));
    { let __f = Arc::new(move |
        __arg0: Arc<Mutex<Option<R>>>,
        __arg1: Arc<Mutex<Option<i64>>>
    | {
        {
            let __recv = __arg0.clone();
            let __recv_ptr: *mut R = {
                let mut __recv_guard = __recv.lock().unwrap();
                __recv_guard.as_mut().unwrap() as *mut R
            };
            let __result = unsafe { &mut *__recv_ptr }.add(__arg1);
            __result
        }
    }) as Arc<dyn Fn(Arc<Mutex<Option<R>>>, Arc<Mutex<Option<i64>>>) -> () + Send + Sync>; (__f)(r.clone(), Arc::new(Mutex::new(Some(5)))) };
    { let __go_print_arg_1 = { let __f = Arc::new(move |
    __arg0: Arc<Mutex<Option<R>>>,
    __arg1: Arc<Mutex<Option<i64>>>
| -> i64 {
    {
        let __recv = __arg0.clone();
        let __recv_ptr: *const R = {
            let __recv_guard = __recv.lock().unwrap();
            __recv_guard.as_ref().unwrap() as *const R
        };
        let __result = unsafe { &*__recv_ptr }.times(__arg1);
        __result
    }
}) as Arc<dyn Fn(Arc<Mutex<Option<R>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>; (__f)(r.clone(), Arc::new(Mutex::new(Some(2)))) }; let __go_print_arg_2 = { let __f = Arc::new(move |__arg0: Arc<Mutex<Option<R>>>| -> Arc<Mutex<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string(); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<R>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>; (__f)(r.clone()) }; let __go_print_value = println!("{} {} {}", format!("{}", (*{ let __field = (*r.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_1), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut f = Arc::new(Mutex::new(Some(Arc::new(move |__arg0: Arc<Mutex<Option<R>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).times(__arg1); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<R>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>)));
    println!("{}", format!("{}", {
        let __f: Arc<dyn Fn(Arc<Mutex<Option<R>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            r.clone(),
            Arc::new(Mutex::new(Some(10)))
        )
    }));
    let mut n: Arc<Mutex<Option<Box<dyn Named + Send + Sync>>>> = Arc::new(Mutex::new(Some(Box::new({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Named + Send + Sync>)));
    println!("{} {}", format!("{}", (*{ let __f = Arc::new(move |__arg0: Arc<Mutex<Option<Box<dyn Named + Send + Sync>>>>| -> Arc<Mutex<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string(); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<Box<dyn Named + Send + Sync>>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>; (__f)(n.clone()) }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __f = Arc::new(move |__arg0: Arc<Mutex<Option<fmt_Stringer>>>| -> Arc<Mutex<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string(); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<fmt_Stringer>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>; (__f)(Arc::new(Mutex::new(Some({ let __arg_value = fmt_Stringer::__go_from_display({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }); __arg_value })))) }.lock().unwrap().as_ref().unwrap())));
    let mut o = Arc::new(Mutex::new(Some(Outer { r: Arc::new(Mutex::new(Some(R { n: Arc::new(Mutex::new(Some(4))), ..Default::default() }))), ..Default::default() })));
    println!("{} {}", format!("{}", { let __f = Arc::new(move |__arg0: Arc<Mutex<Option<Outer>>>, __arg1: Arc<Mutex<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).times(__arg1); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<Outer>>>, Arc<Mutex<Option<i64>>>) -> i64 + Send + Sync>; (__f)(o.clone(), Arc::new(Mutex::new(Some(2)))) }), format!("{}", (*strings::to_upper({ let __f = Arc::new(move |__arg0: Arc<Mutex<Option<R>>>| -> Arc<Mutex<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string(); __result } }) as Arc<dyn Fn(Arc<Mutex<Option<R>>>) -> Arc<Mutex<Option<String>>> + Send + Sync>; (__f)(Arc::new(Mutex::new(Some({ let __selector_holder = (*o.lock().unwrap().as_ref().unwrap()).r.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })))) }).lock().unwrap().as_ref().unwrap())));
    { let __f = Arc::new(move |
        __arg0: Arc<Mutex<Option<Outer>>>,
        __arg1: Arc<Mutex<Option<i64>>>
    | {
        {
            let __recv = __arg0.clone();
            let __recv_ptr: *mut Outer = {
                let mut __recv_guard = __recv.lock().unwrap();
                __recv_guard.as_mut().unwrap() as *mut Outer
            };
            let __result = unsafe { &mut *__recv_ptr }.add(__arg1);
            __result
        }
    }) as Arc<dyn Fn(Arc<Mutex<Option<Outer>>>, Arc<Mutex<Option<i64>>>) -> () + Send + Sync>; (__f)(o.clone(), Arc::new(Mutex::new(Some(1)))) };
    println!("{}", format!("{}", (*(*(*o.lock().unwrap().as_ref().unwrap()).r.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for R {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Outer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
