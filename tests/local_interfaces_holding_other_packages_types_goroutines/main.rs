#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;


struct GoAnyEqProbe<'a, T>(&'a T, &'a T);

trait GoAnyEqByPartialEq {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T: PartialEq> GoAnyEqByPartialEq for GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { self.0 == self.1 }
}

#[allow(dead_code)]
trait GoAnyEqUncomparable {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T> GoAnyEqUncomparable for &GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { panic!("interface comparison with uncomparable dynamic type") }
}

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
    if let Some(v) = value.downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    go_clone_registered_any(value)
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

/// A panic the runtime raised: recover gives it as an error value, as Go
/// gives its runtime.Error, rather than as its text.
#[derive(Clone, Debug)]
struct GoRuntimeError(pub String);

impl std::fmt::Display for GoRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GoRuntimeError {}

fn go_runtime_error_payload(__text: String) -> Box<dyn Any + Send + Sync> {
    // The text of a runtime error: Go's starts with "runtime error: ", but
    // for a failed type assertion's *runtime.TypeAssertionError and the few
    // its runtime raises as plain errors.
    if __text.starts_with("runtime error: ") || __text.starts_with("interface conversion: ") || matches!(__text.as_str(), "assignment to entry in nil map" | "close of closed channel" | "send on closed channel" | "close of nil channel" | "makechan: size out of range") {
        Box::new(GoRuntimeError(__text))
    } else {
        Box::new(__text)
    }
}

thread_local! {
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send + Sync>>> = RefCell::new(None);
}

fn go_recover() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    // A runtime error is recovered as an error value, as Go's runtime.Error.
    __GO_RECOVER_PAYLOAD.with(|slot| Arc::new(GoCell::new(slot.borrow_mut().take().map(|__payload| match __payload.downcast::<GoRuntimeError>() {
        Ok(__err) => Box::new(Arc::new(GoCell::new(Some(Arc::new(*__err) as Arc<dyn std::error::Error + Send + Sync>)))) as Box<dyn Any + Send + Sync>,
        Err(__payload) => __payload,
    }))))
}

fn go_store_panic_payload(payload: Box<dyn Any + Send>) {
    let payload = match payload.downcast::<Box<dyn Any + Send + Sync>>() {
        Ok(boxed) => {
            let mut payload = *boxed;
            loop {
                match payload.downcast::<Box<dyn Any + Send + Sync>>() {
                    Ok(boxed) => {
                        payload = *boxed;
                    }
                    Err(payload) => {
                        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(payload));
                        return;
                    }
                }
            }
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text_of_string(*value))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<&'static str>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text(value.to_string()))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i32>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i64>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let _payload = match payload.downcast::<bool>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(_payload) => _payload,
    };
    panic!("recover: unsupported Rust panic payload; emit panic_any with a Go any payload instead")
}

thread_local! {
    static __GO_PANIC_HOOK_SILENCE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

fn go_silence_panic_hook() -> usize {
    static __GO_PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_HOOK.call_once(|| {
        let __previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |__info| {
            if __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.get()) == 0 {
                __previous(__info);
            }
        }));
    });
    __GO_PANIC_HOOK_SILENCE.with(|__depth| {
        let __previous = __depth.get();
        __depth.set(__previous + 1);
        __previous
    })
}

fn go_restore_panic_hook(__previous: usize) {
    __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.set(__previous));
}

fn go_take_panic_payload() -> Option<Box<dyn Any + Send + Sync>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send + Sync>>) {
    if let Some(payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match payload.downcast::<GoRuntimeError>() {
            Ok(__err) => std::panic::panic_any(__err.0),
            Err(payload) => std::panic::panic_any(payload),
        }
    }
    // This function's panic was recovered. The panic its caller was
    // handling when it ran, if any, is still being handled.
    if __outer.is_some() {
        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = __outer);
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

struct WaitGroup {
    count: std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>,
}

impl WaitGroup {
    fn new() -> Self {
        WaitGroup {
            count: std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new())),
        }
    }

    fn add(&self, n: i64) {
        let (lock, _) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count += n;
    }

    fn done(&self) {
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count -= 1;
        if *count <= 0 {
            cvar.notify_all();
        }
    }

    fn wait(&self) {
        go_cell_check_none_held("a sync.WaitGroup");
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        while *count > 0 {
            count = cvar.wait(count).unwrap();
        }
    }
}

impl Clone for WaitGroup {
    fn clone(&self) -> Self {
        WaitGroup {
            count: self.count.clone(),
        }
    }
}

impl Default for WaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WaitGroup")
    }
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

pub trait shape: std::fmt::Display + Any {
    fn __go_clone_box_shape(&self) -> Box<dyn shape + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shape(&self, other: &(dyn shape + Send + Sync)) -> bool;
    fn area(&self) -> f64;
    fn label(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn shape + Send + Sync> {
    fn clone(&self) -> Self {
        shape::__go_clone_box_shape(self.as_ref())
    }
}

pub trait grower: std::fmt::Display + Any {
    fn __go_clone_box_grower(&self) -> Box<dyn grower + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_grower(&self, other: &(dyn grower + Send + Sync)) -> bool;
    fn grow(&mut self);
}

impl Clone for Box<dyn grower + Send + Sync> {
    fn clone(&self) -> Self {
        grower::__go_clone_box_grower(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct holder {
    pub main: Arc<GoCell<Option<Box<dyn shape + Send + Sync>>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.main.clone();
        Self {
            main: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.main.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl grower for example_com_localifacesgo_shapes::r#mod::CirclePtr {
    fn grow(&mut self) {
        {
            let __recv_ptr: *mut example_com_localifacesgo_shapes::r#mod::Circle = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_localifacesgo_shapes::r#mod::Circle };
            let __recv = unsafe { &mut *__recv_ptr };
            example_com_localifacesgo_shapes::r#mod::Circle::grow(__recv)
        }
    }
    fn __go_clone_box_grower(&self) -> Box<dyn grower + Send + Sync> {
        Box::new(self.clone()) as Box<dyn grower + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_grower(&self, other: &(dyn grower + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifacesgo_shapes::r#mod::CirclePtr>() {
            false
        } else {
            false
        }
    }
}

impl shape for example_com_localifacesgo_shapes::r#mod::CirclePtr {
    fn area(&self) -> f64 {
        {
            let __recv_ptr: *const example_com_localifacesgo_shapes::r#mod::Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_localifacesgo_shapes::r#mod::Circle };
            let __recv = unsafe { &*__recv_ptr };
            example_com_localifacesgo_shapes::r#mod::Circle::area(__recv)
        }
    }
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        {
            let __recv_ptr: *const example_com_localifacesgo_shapes::r#mod::Circle = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_localifacesgo_shapes::r#mod::Circle };
            let __recv = unsafe { &*__recv_ptr };
            example_com_localifacesgo_shapes::r#mod::Circle::label(__recv)
        }
    }
    fn __go_clone_box_shape(&self) -> Box<dyn shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn shape + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifacesgo_shapes::r#mod::CirclePtr>() {
            false
        } else {
            false
        }
    }
}

impl shape for example_com_localifacesgo_shapes::r#mod::Square {
    fn area(&self) -> f64 {
        <example_com_localifacesgo_shapes::r#mod::Square>::area(self)
    }
    fn label(&self) -> Arc<GoCell<Option<String>>> {
        <example_com_localifacesgo_shapes::r#mod::Square>::label(self)
    }
    fn __go_clone_box_shape(&self) -> Box<dyn shape + Send + Sync> {
        Box::new(self.clone()) as Box<dyn shape + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_shape(&self, other: &(dyn shape + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>() {
            false
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_com_localifacesgo_shapes::__go_init_all();

    let mut s: Arc<GoCell<Option<Box<dyn shape + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::Square { side: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }) as Box<dyn shape + Send + Sync>)));
    println!("{} {}", format!("{}", (*{ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(({ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }) as f64, false); __text });
    let mut c = Arc::new(GoCell::new(Some(example_com_localifacesgo_shapes::r#mod::Circle { r: Arc::new(GoCell::new(Some(1.0))), ..Default::default() })));
    let mut g: Arc<GoCell<Option<Box<dyn grower + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::CirclePtr(c.clone())) as Box<dyn grower + Send + Sync>)));
    let mut wg = WaitGroup::new();
    wg.add(1);
    let g_thread = g.clone(); let wg_thread = wg.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
        { let __recv = g_thread.clone(); let __recv_ptr: *mut Box<dyn grower + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn grower + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.grow(); __result };;
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    wg.wait();
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::CirclePtr(c.clone())) as Box<dyn shape + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *s.lock().unwrap() = __iface_value; };
    println!("{} {}", format!("{}", (*{ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(({ let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }) as f64, false); __text });
    let mut h: Arc<GoCell<Option<holder>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::Square { side: Arc::new(GoCell::new(Some(3.0))), ..Default::default() }) as Box<dyn shape + Send + Sync>))); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *(*h.lock().unwrap().as_mut().unwrap()).main.lock().unwrap() = __iface_value; };
    let mut all: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Box<dyn shape + Send + Sync>>>>>>>> = Arc::new(GoCell::new(Some(vec![Default::default(); (2) as usize])));
    { let __idx = (0) as usize; let __rhs = { let __iface_value = (*h.lock().unwrap().as_ref().unwrap()).main.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) }; (*all.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (1) as usize; let __rhs = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::CirclePtr(Arc::new(GoCell::new(Some(example_com_localifacesgo_shapes::r#mod::Circle { r: Arc::new(GoCell::new(Some(2.0))), ..Default::default() }))).clone())) as Box<dyn shape + Send + Sync>))); (*all.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    let mut byName = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Box<dyn shape + Send + Sync>>>>>::from([]))));
    { let __map_key = "sq".to_string(); let __map_value = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::Square { side: Arc::new(GoCell::new(Some(1.0))), ..Default::default() }) as Box<dyn shape + Send + Sync>))); (*byName.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    let mut results = GoChannel::<Option<Box<dyn shape + Send + Sync>>>::new_buffered(1 as usize);
    let results_thread = results.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &results_thread; let __send_value = { let __iface_handle = Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::Square { side: Arc::new(GoCell::new(Some(4.0))), ..Default::default() }) as Box<dyn shape + Send + Sync>))); let __iface_value = (*__iface_handle.lock().unwrap()).clone(); __iface_value }; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut extra = Arc::new(GoCell::new(results.recv().unwrap_or_default()));
    let mut total = { let __recv = (*extra.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result };
    { let __range_holder = all.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        { let __rhs = { let __recv = (*x.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.area(); __result }; total = total + __rhs; };
    } }
    println!("{} {} {}", { let __text = go_float_string((total) as f64, false); __text }, format!("{}", (*{ let __recv = { let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"sq".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }; let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.label(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = (*byName.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    {
        let (_, mut ok) = ({
        let val = Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<example_com_localifacesgo_shapes::r#mod::Square>("shapes.Square", |__value| { let __typed = __value.downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_com_localifacesgo_shapes::r#mod::Square>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(example_com_localifacesgo_shapes::r#mod::Square { ..Default::default() }) as Box<dyn Any + Send + Sync> }))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<example_com_localifacesgo_shapes::r#mod::CirclePtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn grower + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<example_com_localifacesgo_shapes::r#mod::Circle>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(example_com_localifacesgo_shapes::r#mod::CirclePtr(typed_val.clone())) as Box<dyn grower + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn grower + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn grower + Send + Sync>>)), false)
        }
    });;
        if !ok {
            println!("{}", format!("{}", "square cannot grow".to_string()));;
        }
    }
}

impl GoValueClone for holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
