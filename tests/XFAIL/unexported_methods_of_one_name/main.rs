#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::rc::{Rc};


// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
}

fn format_any(value: &dyn Any) -> String {
    format_any_at(value, false)
}

fn format_any_at(value: &dyn Any, nested: bool) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
    } else if let Some(v) = value.downcast_ref::<String>() {
        v.clone()
    } else if let Some(v) = value.downcast_ref::<&str>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<bool>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<isize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<usize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct1>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn StdError>>>>>() {
        match (*v.borrow()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
        go_format_any_pointer(nested, Rc::as_ptr(v) as *const (), || v.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.borrow()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
        go_format_any_pointer(nested, Rc::as_ptr(v) as *const (), || v.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.borrow()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<both>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<byPointer>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<byValue>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<deeper>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<example_lib::r#mod::T>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<generic__int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<localT>() {
        format!("{}", v)
    } else if let Some(__go_text) = go_format_registered_any(value) {
        __go_text
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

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

fn go_any_try_clone(value: &dyn Any) -> Option<Box<dyn Any>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn StdError>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<byValue>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<both>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<byPointer>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<byValue>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<deeper>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<example_lib::r#mod::T>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<generic__int>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<localT>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    go_clone_registered_any(value)
}

fn go_any_clone(value: &dyn Any) -> Box<dyn Any> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

#[allow(dead_code)]
fn go_any_handle_copy(handle: &Rc<RefCell<Option<Box<dyn Any>>>>) -> Rc<RefCell<Option<Box<dyn Any>>>> {
    let __copy = match handle.borrow().as_ref() {
        None => None,
        Some(value) => match go_any_try_clone(&**value) {
            Some(copy) => Some(copy),
            None => return handle.clone(),
        },
    };
    Rc::new(RefCell::new(__copy))
}

/// Stores Go's copy of source's value in target's cell. A source that no
/// one else holds gives up its value; a value whose type has no copy comes
/// back for the caller to share instead.
#[allow(dead_code)]
fn go_any_store(target: &Rc<RefCell<Option<Box<dyn Any>>>>, source: Rc<RefCell<Option<Box<dyn Any>>>>) -> Option<Rc<RefCell<Option<Box<dyn Any>>>>> {
    if Rc::ptr_eq(target, &source) {
        return None;
    }
    let __value = if Rc::strong_count(&source) == 1 {
        source.borrow_mut().take()
    } else {
        let __copy = match source.borrow().as_ref() {
            None => None,
            Some(value) => match go_any_try_clone(&**value) {
                Some(copy) => Some(copy),
                None => return Some(source.clone()),
            },
        };
        __copy
    };
    *target.borrow_mut() = __value;
    None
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
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send>>> = RefCell::new(None);
}

fn go_panic_value(__value: Box<dyn Any>, __text: String) -> ! {
    __GO_PANIC_VALUE.with(|slot| *slot.borrow_mut() = Some((__text.clone(), __value)));
    std::panic::panic_any(__text)
}

fn go_recover() -> Rc<RefCell<Option<Box<dyn Any>>>> {
    let __payload = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take());
    Rc::new(RefCell::new(__payload.map(|__payload| {
        // A value raised with go_panic_value comes back as itself.
        if let Some((__text, __value)) = __GO_PANIC_VALUE.with(|slot| slot.borrow_mut().take()) {
            let __raised = __payload.downcast_ref::<String>().map(|__payload| *__payload == __text).unwrap_or(false)
                || __payload.downcast_ref::<GoRuntimeError>().map(|__payload| __payload.0 == __text).unwrap_or(false);
            if __raised {
                return __value;
            }
        }
        // A runtime error is recovered as an error value, as Go's runtime.Error.
        match __payload.downcast::<GoRuntimeError>() {
            Ok(__err) => Box::new(Rc::new(RefCell::new(Some(Rc::new(*__err) as Rc<dyn std::error::Error>)))) as Box<dyn Any>,
            Err(__payload) => __payload as Box<dyn Any>,
        }
    })))
}

fn go_store_panic_payload(mut __payload: Box<dyn Any + Send>) {
    // A payload raised again by go_resume_unrecovered_panic arrives boxed
    // once more.
    loop {
        match __payload.downcast::<Box<dyn Any + Send>>() {
            Ok(__inner) => __payload = *__inner,
            Err(__outer) => {
                __payload = __outer;
                break;
            }
        }
    }
    let __payload: Box<dyn Any + Send> = match __payload.downcast::<&'static str>() {
        Ok(__text) => go_runtime_error_payload(go_runtime_error_text(__text.to_string())),
        Err(__payload) => match __payload.downcast::<String>() {
            Ok(__text) => go_runtime_error_payload(go_runtime_error_text_of_string(*__text)),
            Err(__payload) => __payload,
        },
    };
    __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(__payload));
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

fn go_take_panic_payload() -> Option<Box<dyn Any + Send>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send>>) {
    if let Some(__payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match __payload.downcast::<String>() {
            Ok(__text) => std::panic::panic_any(*__text),
            // panic_any, not resume_unwind: the panic hook must see a panic
            // that nothing recovers, to end the program as Go does.
            Err(__payload) => match __payload.downcast::<GoRuntimeError>() {
                Ok(__err) => std::panic::panic_any(__err.0),
                Err(__payload) => std::panic::panic_any(__payload),
            },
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

#[derive(Debug, Clone, Default)]
struct GoReflectStructTag {
    raw: Rc<RefCell<Option<String>>>,
}

impl GoReflectStructTag {
    fn get(&self, key: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
        let raw = (*self.raw.borrow().as_ref().unwrap()).clone();
        let key = (*key.borrow().as_ref().unwrap()).clone();
        Rc::new(RefCell::new(Some(go_reflect_tag_get(&raw, &key))))
    }
}

#[derive(Debug, Clone, Default)]
struct GoReflectField {
    name: Rc<RefCell<Option<String>>>,
    tag: Rc<RefCell<Option<GoReflectStructTag>>>,
}

#[derive(Debug, Clone, Default)]
struct GoReflectType {
    name: Rc<RefCell<Option<String>>>,
    kind: Rc<RefCell<Option<reflect_Kind>>>,
    elem: Rc<RefCell<Option<Box<GoReflectType>>>>,
    fields: Rc<RefCell<Option<Vec<GoReflectField>>>>,
}

impl std::fmt::Display for GoReflectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name.borrow().as_ref().unwrap())
    }
}

impl PartialEq for GoReflectType {
    fn eq(&self, other: &Self) -> bool {
        *self.name.borrow() == *other.name.borrow() &&
            *self.kind.borrow() == *other.kind.borrow()
    }
}

impl Eq for GoReflectType {}

impl GoReflectType {
    fn string(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some((*self.name.borrow().as_ref().unwrap()).clone())))
    }

    fn kind(&self) -> Rc<RefCell<Option<reflect_Kind>>> {
        self.kind.clone()
    }

    fn elem(&self) -> Rc<RefCell<Option<GoReflectType>>> {
        let elem_guard = self.elem.borrow();
        let elem = elem_guard.as_ref().expect("reflect.Type.Elem requires an element type").as_ref().clone();
        Rc::new(RefCell::new(Some(elem)))
    }

    fn num_field(&self) -> i64 {
        self.fields.borrow().as_ref().unwrap().len() as i64
    }

    fn field(&self, index: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<GoReflectField>>> {
        let index = *index.borrow().as_ref().unwrap() as usize;
        Rc::new(RefCell::new(Some(self.fields.borrow().as_ref().unwrap()[index].clone())))
    }
}

type GoReflectBoolGetter = Box<dyn Fn() -> bool>;
type GoReflectBoolSetter = Box<dyn FnMut(Rc<RefCell<Option<bool>>>) -> ()>;

#[derive(Clone)]
struct GoReflectValue {
    typ: Rc<RefCell<Option<GoReflectType>>>,
    fields: Rc<RefCell<Option<Vec<GoReflectValue>>>>,
    bool_getter: Rc<RefCell<Option<GoReflectBoolGetter>>>,
    bool_setter: Rc<RefCell<Option<GoReflectBoolSetter>>>,
    unsupported: Option<&'static str>,
}

impl GoReflectValue {
    fn panic_if_unsupported(&self, op: &str) {
        if let Some(message) = self.unsupported {
            panic!("{}: {}", op, message);
        }
    }

    fn elem(&self) -> Rc<RefCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Elem");
        Rc::new(RefCell::new(Some(self.clone())))
    }

    fn r#type(&self) -> Rc<RefCell<Option<GoReflectType>>> {
        self.panic_if_unsupported("reflect.Value.Type");
        self.typ.clone()
    }

    fn kind(&self) -> Rc<RefCell<Option<reflect_Kind>>> {
        self.panic_if_unsupported("reflect.Value.Kind");
        self.typ.borrow().as_ref().unwrap().kind()
    }

    fn field(&self, index: i64) -> Rc<RefCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Field");
        let index = index as usize;
        Rc::new(RefCell::new(Some(self.fields.borrow().as_ref().unwrap()[index].clone())))
    }

    fn set<T>(&self, _value: T) {
        self.panic_if_unsupported("reflect.Value.Set");
        panic!("reflect.Value.Set requires typed lowering")
    }

    fn set_bool(&mut self, value: Rc<RefCell<Option<bool>>>) {
        self.panic_if_unsupported("reflect.Value.SetBool");
        let mut setter_guard = self.bool_setter.borrow_mut();
        let setter = setter_guard.as_mut().expect("reflect.Value.SetBool requires a settable bool field");
        setter(value);
    }

    fn bool(&self) -> bool {
        self.panic_if_unsupported("reflect.Value.Bool");
        let getter_guard = self.bool_getter.borrow();
        let getter = getter_guard.as_ref().expect("reflect.Value.Bool requires a bool field");
        getter()
    }
}

fn go_reflect_tag_get(raw: &str, key: &str) -> String {
    let prefix = format!("{}:\"", key);
    let Some(start) = raw.find(&prefix) else {
        return String::new();
    };
    let rest = &raw[start + prefix.len()..];
    let mut value = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            value.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            break;
        } else {
            value.push(ch);
        }
    }
    value
}

pub trait localI: std::fmt::Display + Any {
    fn __go_clone_box_local_i(&self) -> Box<dyn localI>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool;
    fn m(&mut self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn localI> {
    fn clone(&self) -> Self {
        localI::__go_clone_box_local_i(self.as_ref())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct localT {
    pub s: Rc<RefCell<Option<String>>>,
}

impl localT {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}


impl Default for localT {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            s: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for localT {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.s.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct both {
    pub local_t: Rc<RefCell<Option<localT>>>,
    pub t: Rc<RefCell<Option<example_lib::r#mod::T>>>,
}

impl both {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.local_t.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.t.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            local_t: __go_clone_0_0,
            t: __go_clone_1_0,
        }
    }
}


impl Default for both {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(localT::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(Default::default())));
        Self {
            local_t: __go_default_0_0,
            t: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for both {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.local_t.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.t.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait wants: example_lib::r#mod::I + std::fmt::Display + Any {
    fn __go_clone_box_wants(&self) -> Box<dyn wants>;
    fn __go_eq_wants(&self, other: &dyn wants) -> bool;
}

impl Clone for Box<dyn wants> {
    fn clone(&self) -> Self {
        wants::__go_clone_box_wants(self.as_ref())
    }
}

impl example_lib::r#mod::I for Box<dyn wants> {
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::r#mod::I> {
        Box::new((*self).clone()) as Box<dyn example_lib::r#mod::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_i(&self, other: &dyn example_lib::r#mod::I) -> bool {
        example_lib::r#mod::I::__go_eq_i(&(**self), other)
    }
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        (**self).m()
    }
}

#[derive(Clone)]
pub struct wantsAsAnonymousInterface1(pub Box<dyn wants>);

impl std::fmt::Display for wantsAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for wantsAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn wants>>()) {
            return (*self.0).__go_eq_wants(__other.as_ref());
        }
        if example_lib::r#mod::I::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

#[derive(Clone)]
pub struct wantsAslocalI(pub Box<dyn wants>);

impl std::fmt::Display for wantsAslocalI {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl localI for wantsAslocalI {
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new((*self).clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn wants>>()) {
            return (*self.0).__go_eq_wants(__other.as_ref());
        }
        if localI::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to localI from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_local_i(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        (*self.0).m()
    }
}

#[derive(Clone)]
pub struct outer {
    pub wants: Rc<RefCell<Option<Box<dyn wants>>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}

impl outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.wants.clone();
        let __go_clone_1_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            wants: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for outer {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(None));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            wants: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.wants.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct byValue {
    pub t: Rc<RefCell<Option<example_lib::r#mod::T>>>,
    pub s: Rc<RefCell<Option<String>>>,
}

impl byValue {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.t.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.s.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            t: __go_clone_0_0,
            s: __go_clone_1_0,
        }
    }
}


impl Default for byValue {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            t: __go_default_0_0,
            s: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for byValue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.t.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.s.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct byPointer {
    pub t: Rc<RefCell<Option<example_lib::r#mod::T>>>,
    pub s: Rc<RefCell<Option<String>>>,
}

impl byPointer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.t.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.s.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            t: __go_clone_0_0,
            s: __go_clone_1_0,
        }
    }
}


impl Default for byPointer {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            t: __go_default_0_0,
            s: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for byPointer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.t.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.s.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct generic__int {
    pub t: Rc<RefCell<Option<example_lib::r#mod::T>>>,
    pub v: Rc<RefCell<Option<i64>>>,
}

impl generic__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.t.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.v.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            t: __go_clone_0_0,
            v: __go_clone_1_0,
        }
    }
}


impl Default for generic__int {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            t: __go_default_0_0,
            v: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for generic__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.t.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.v.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct deeper {
    pub by_pointer: Rc<RefCell<Option<byPointer>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}

impl deeper {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.by_pointer.clone();
        let __go_clone_1_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            by_pointer: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for deeper {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(None));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            by_pointer: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for deeper {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.by_pointer.borrow(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub trait AnonymousInterface1: example_lib::r#mod::I + std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1>;
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool;
}

impl Clone for Box<dyn AnonymousInterface1> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

impl example_lib::r#mod::I for Box<dyn AnonymousInterface1> {
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::r#mod::I> {
        Box::new((*self).clone()) as Box<dyn example_lib::r#mod::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_i(&self, other: &dyn example_lib::r#mod::I) -> bool {
        example_lib::r#mod::I::__go_eq_i(&(**self), other)
    }
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        (**self).m()
    }
}

#[derive(Clone)]
pub struct AnonymousInterface1AslocalI(pub Box<dyn AnonymousInterface1>);

impl std::fmt::Display for AnonymousInterface1AslocalI {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl localI for AnonymousInterface1AslocalI {
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new((*self).clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface1>>()) {
            return (*self.0).__go_eq_anonymous_interface1(__other.as_ref());
        }
        if localI::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to localI from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_local_i(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        (*self.0).m()
    }
}

#[derive(Clone)]
pub struct AnonymousInterface1Aswants(pub Box<dyn AnonymousInterface1>);

impl std::fmt::Display for AnonymousInterface1Aswants {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl wants for AnonymousInterface1Aswants {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new((*self).clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface1>>()) {
            return (*self.0).__go_eq_anonymous_interface1(__other.as_ref());
        }
        if example_lib::r#mod::I::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to wants from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_wants(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

impl localT {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", "main.m ".to_string(), (*self.s.clone().borrow().as_ref().unwrap())))))
    }
}

impl localI for localT {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        localT::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<localT>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct localTPtr(pub Rc<RefCell<Option<localT>>>);

impl std::fmt::Display for localTPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl localI for localTPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut localT = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut localT };
        let __recv = unsafe { &mut *__recv_ptr };
        localT::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<localTPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl byValue {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", "main.byValue ".to_string(), (*self.s.clone().borrow().as_ref().unwrap())))))
    }
}

impl AnonymousInterface1 for byValue {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValue>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct byValuePtr(pub Rc<RefCell<Option<byValue>>>);

impl std::fmt::Display for byValuePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for byValuePtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValuePtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for byValue {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        byValue::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValue>() {
            false
        } else {
            false
        }
    }
}

impl localI for byValuePtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut byValue = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut byValue };
        let __recv = unsafe { &mut *__recv_ptr };
        byValue::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValuePtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for byValue {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValue>() {
            false
        } else {
            false
        }
    }
}

impl wants for byValuePtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValuePtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for byValue {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", "main.byValue ".to_string(), (*self.s.clone().borrow().as_ref().unwrap())))))
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValue>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for byValuePtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const byValue = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const byValue };
        let __recv = unsafe { &*__recv_ptr };
        byValue::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byValuePtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl byPointer {
    pub fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        { let __target = self.s.clone(); let __rhs = ("!".to_string()); (*__target.borrow_mut().as_mut().unwrap()).push_str(&__rhs); };
        Rc::new(RefCell::new(Some(format!("{}{}", "main.byPointer ".to_string(), (*self.s.clone().borrow().as_ref().unwrap())))))
    }
}

#[derive(Clone)]
pub struct byPointerPtr(pub Rc<RefCell<Option<byPointer>>>);

impl std::fmt::Display for byPointerPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for byPointerPtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for byPointer {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        byPointer::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointer>() {
            false
        } else {
            false
        }
    }
}

impl localI for byPointerPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut byPointer = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut byPointer };
        let __recv = unsafe { &mut *__recv_ptr };
        byPointer::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for byPointerPtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for byPointer {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        { let __target = self.s.clone(); let __rhs = ("!".to_string()); (*__target.borrow_mut().as_mut().unwrap()).push_str(&__rhs); };
        Rc::new(RefCell::new(Some(format!("{}{}", "main.byPointer ".to_string(), (*self.s.clone().borrow().as_ref().unwrap())))))
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointer>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for byPointerPtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const byPointer = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const byPointer };
        let __recv = unsafe { &*__recv_ptr };
        byPointer::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<byPointerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl generic__int {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", format!("{}", "main.generic ".to_string()), format!("{}", (*self.v.borrow().as_ref().unwrap()))))))
    }
}

impl AnonymousInterface1 for generic__int {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__int>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct generic__intPtr(pub Rc<RefCell<Option<generic__int>>>);

impl std::fmt::Display for generic__intPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for generic__intPtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__intPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for generic__int {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        generic__int::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__int>() {
            false
        } else {
            false
        }
    }
}

impl localI for generic__intPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut generic__int = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut generic__int };
        let __recv = unsafe { &mut *__recv_ptr };
        generic__int::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__intPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for generic__int {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__int>() {
            false
        } else {
            false
        }
    }
}

impl wants for generic__intPtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__intPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for generic__int {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some(format!("{}{}", format!("{}", "main.generic ".to_string()), format!("{}", (*self.v.borrow().as_ref().unwrap()))))))
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__int>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for generic__intPtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const generic__int = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const generic__int };
        let __recv = unsafe { &*__recv_ptr };
        generic__int::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<generic__intPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl both {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.local_t.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.m()
    }
}

impl AnonymousInterface1 for both {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<both>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct bothPtr(pub Rc<RefCell<Option<both>>>);

impl std::fmt::Display for bothPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for bothPtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<bothPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for both {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        both::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<both>() {
            false
        } else {
            false
        }
    }
}

impl localI for bothPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut both = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut both };
        let __recv = unsafe { &mut *__recv_ptr };
        both::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<bothPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for both {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<both>() {
            false
        } else {
            false
        }
    }
}

impl wants for bothPtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<bothPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for both {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        both::m(self)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<both>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for bothPtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const both = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const both };
        let __recv = unsafe { &*__recv_ptr };
        both::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<bothPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl deeper {
    pub fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.by_pointer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.m()
    }
}

impl AnonymousInterface1 for deeper {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeper>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct deeperPtr(pub Rc<RefCell<Option<deeper>>>);

impl std::fmt::Display for deeperPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for deeperPtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeperPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for deeper {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        deeper::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeper>() {
            false
        } else {
            false
        }
    }
}

impl localI for deeperPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut deeper = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut deeper };
        let __recv = unsafe { &mut *__recv_ptr };
        deeper::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeperPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for deeper {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeper>() {
            false
        } else {
            false
        }
    }
}

impl wants for deeperPtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeperPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for deeper {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        deeper::m(self)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeper>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for deeperPtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const deeper = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const deeper };
        let __recv = unsafe { &*__recv_ptr };
        deeper::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deeperPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl outer {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.wants.clone();
        let mut embedded_ref = { let __iface = (*embedded.borrow()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.m()
    }
}

impl AnonymousInterface1 for outer {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outer>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct outerPtr(pub Rc<RefCell<Option<outer>>>);

impl std::fmt::Display for outerPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for outerPtr {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1>
    }
    fn __go_eq_anonymous_interface1(&self, other: &dyn AnonymousInterface1) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl localI for outer {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        outer::m(self)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outer>() {
            false
        } else {
            false
        }
    }
}

impl localI for outerPtr {
    fn m(&mut self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *mut outer = { let mut __recv_guard = self.0.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut outer };
        let __recv = unsafe { &mut *__recv_ptr };
        outer::m(__recv)
    }
    fn __go_clone_box_local_i(&self) -> Box<dyn localI> {
        Box::new(self.clone()) as Box<dyn localI>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_local_i(&self, other: &dyn localI) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wants for outer {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outer>() {
            false
        } else {
            false
        }
    }
}

impl wants for outerPtr {
    fn __go_clone_box_wants(&self) -> Box<dyn wants> {
        Box::new(self.clone()) as Box<dyn wants>
    }
    fn __go_eq_wants(&self, other: &dyn wants) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl example_lib::I for outer {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        outer::m(self)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outer>() {
            false
        } else {
            false
        }
    }
}

impl example_lib::I for outerPtr {
    fn m(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const outer = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const outer };
        let __recv = unsafe { &*__recv_ptr };
        outer::m(__recv)
    }
    fn __go_clone_box_i(&self) -> Box<dyn example_lib::I> {
        Box::new(self.clone()) as Box<dyn example_lib::I>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &dyn example_lib::I) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<outerPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn call(w: Rc<RefCell<Option<Box<dyn wants>>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*{ let __recv = w.clone(); let __recv_ptr: *mut Box<dyn wants> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn wants> }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", ", ".to_string()));
        __s.push_str(&format!("{}", (*example_lib::call({ let __inner: Option<Box<dyn example_lib::r#mod::I>> = (*w.borrow()).clone().map(|__v| -> Box<dyn example_lib::r#mod::I> { Box::new(__v) as Box<dyn example_lib::r#mod::I> }); Rc::new(RefCell::new(__inner)) }).borrow().as_ref().unwrap())));
        __s
    })))
}

pub fn literal(w: Rc<RefCell<Option<Box<dyn AnonymousInterface1>>>>) -> Rc<RefCell<Option<String>>> {
    let mut f = Rc::new(RefCell::new(Some({ let mut __recv = (*w.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> Rc<RefCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.m() }) as Rc<dyn Fn() -> Rc<RefCell<Option<String>>>> })));
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*{ let __f: Rc<dyn Fn() -> Rc<RefCell<Option<String>>>> = f.borrow().as_ref().unwrap().clone(); (__f)() }.borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", ", ".to_string()));
        __s.push_str(&format!("{}", (*example_lib::call({ let __inner: Option<Box<dyn example_lib::r#mod::I>> = (*w.borrow()).clone().map(|__v| -> Box<dyn example_lib::r#mod::I> { Box::new(__v) as Box<dyn example_lib::r#mod::I> }); Rc::new(RefCell::new(__inner)) }).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn hiding() {
    let (mut v, mut p, mut g) = (Rc::new(RefCell::new(Some(byValue { t: Rc::new(RefCell::new(Some(example_lib::r#mod::T { n: Rc::new(RefCell::new(Some(5))), ..Default::default() }))), s: Rc::new(RefCell::new(Some("v".to_string()))), ..Default::default() }))), {
    let __owner = Rc::new(RefCell::new(Some(byPointer { t: Rc::new(RefCell::new(Some(example_lib::r#mod::T { n: Rc::new(RefCell::new(Some(6))), ..Default::default() }))), s: Rc::new(RefCell::new(Some("p".to_string()))), ..Default::default() })));
    let __embedded = { let __owner_guard = __owner.borrow(); __owner_guard.as_ref().unwrap().t.clone() };
    let __embedded_key = { let __embedded_guard = __embedded.borrow(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
    go_register_embedded_owner(__embedded_key, __owner.clone());
    __owner
}, Rc::new(RefCell::new(Some(generic__int { t: Rc::new(RefCell::new(Some(example_lib::r#mod::T { n: Rc::new(RefCell::new(Some(7))), ..Default::default() }))), v: Rc::new(RefCell::new(Some(8))), ..Default::default() }))));
    { let __go_print_arg_1 = { let __recv = v.clone(); let __recv_ptr: *mut byValue = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut byValue }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }; let __go_print_arg_2 = example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))); let __go_print_arg_3 = example_lib::call(Rc::new(RefCell::new(Some(Box::new(byValuePtr(v.clone().clone())) as Box<dyn example_lib::r#mod::I>)))); let __go_print_arg_4 = call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))); let __go_print_arg_5 = call(Rc::new(RefCell::new(Some(Box::new(byValuePtr(v.clone().clone())) as Box<dyn wants>)))); let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", { let __v = (*__go_print_arg_1.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*v.borrow().as_ref().unwrap()).t.borrow().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_2.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_3.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_4.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_5.borrow().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let __go_print_arg_6 = { let __recv = p.clone(); let __recv_ptr: *mut byPointer = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut byPointer }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }; let __go_print_arg_7 = example_lib::call(Rc::new(RefCell::new(Some(Box::new(byPointerPtr(p.clone())) as Box<dyn example_lib::r#mod::I>)))); let __go_print_arg_8 = example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))); let __go_print_arg_9 = call(Rc::new(RefCell::new(Some(Box::new(byPointerPtr(p.clone())) as Box<dyn wants>)))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __v = (*__go_print_arg_6.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*p.borrow().as_ref().unwrap()).t.borrow().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_7.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_8.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_9.borrow().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let __go_print_arg_10 = { let __recv = g.clone(); let __recv_ptr: *mut generic__int = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut generic__int }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }; let __go_print_arg_11 = example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = g.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))); let __go_print_arg_12 = call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = g.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))); let __go_print_arg_13 = call(Rc::new(RefCell::new(Some(Box::new(generic__intPtr(g.clone().clone())) as Box<dyn wants>)))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __v = (*__go_print_arg_10.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*g.borrow().as_ref().unwrap()).t.borrow().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_11.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_12.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_13.borrow().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut d = Rc::new(RefCell::new(Some(deeper { by_pointer: p.clone(), n: Rc::new(RefCell::new(Some(9))), ..Default::default() })));
    println!("{} {} {} {}", format!("{}", (*{ let __recv = d.clone(); let __recv_ptr: *mut deeper = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut deeper }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())), format!("{}", (*example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = d.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))).borrow().as_ref().unwrap())), format!("{}", (*call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = d.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))).borrow().as_ref().unwrap())), format!("{}", (*call(Rc::new(RefCell::new(Some(Box::new(deeperPtr(d.clone().clone())) as Box<dyn wants>)))).borrow().as_ref().unwrap())));
    let mut unnamed = Rc::new(RefCell::new(Some(AnonymousStruct1 { by_value: Rc::new(RefCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), n: Rc::new(RefCell::new(Some(10))) })));
    println!("{} {} {}", format!("{}", (*{ let __recv = unnamed.clone(); let __recv_ptr: *mut AnonymousStruct1 = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut AnonymousStruct1 }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())), format!("{}", (*example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = unnamed.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))).borrow().as_ref().unwrap())), format!("{}", (*call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = unnamed.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))).borrow().as_ref().unwrap())));
    { let __range_values = vec![{ go_register_any_runtime_type::<byValue>("main.byValue", |__value| { let __typed = __value.downcast_ref::<byValue>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<byValue>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<byValue>().expect("registered interface equality type mismatch"); __right.downcast_ref::<byValue>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __element = (*v.borrow().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any> }, { go_register_any_runtime_type::<Rc<RefCell<Option<byValue>>>>("*main.byValue", |__value| { let __typed = __value.downcast_ref::<Rc<RefCell<Option<byValue>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Rc::as_ptr(__typed) as *const (), || __typed.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.borrow()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Rc<RefCell<Option<byValue>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Rc<RefCell<Option<byValue>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Rc<RefCell<Option<byValue>>>>().map_or(false, |__r| Rc::ptr_eq(__l, __r) || (__l.borrow().is_none() && __r.borrow().is_none())) })); Box::new(v.clone().clone()) as Box<dyn Any> }, { go_register_any_runtime_type::<byPointer>("main.byPointer", |__value| { let __typed = __value.downcast_ref::<byPointer>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<byPointer>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<byPointer>().expect("registered interface equality type mismatch"); __right.downcast_ref::<byPointer>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __v = (*p.borrow().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any> }, { go_register_any_runtime_type::<Rc<RefCell<Option<byPointer>>>>("*main.byPointer", |__value| { let __typed = __value.downcast_ref::<Rc<RefCell<Option<byPointer>>>>().expect("registered interface formatter type mismatch"); go_format_any_pointer(false, Rc::as_ptr(__typed) as *const (), || __typed.try_borrow().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*__typed.borrow()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() }) }, |__value| { let __typed = __value.downcast_ref::<Rc<RefCell<Option<byPointer>>>>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Rc<RefCell<Option<byPointer>>>>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Rc<RefCell<Option<byPointer>>>>().map_or(false, |__r| Rc::ptr_eq(__l, __r) || (__l.borrow().is_none() && __r.borrow().is_none())) })); Box::new(p.clone()) as Box<dyn Any> }, { go_register_any_runtime_type::<generic__int>("main.generic[int]", |__value| { let __typed = __value.downcast_ref::<generic__int>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<generic__int>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<generic__int>().expect("registered interface equality type mismatch"); __right.downcast_ref::<generic__int>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __element = (*g.borrow().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any> }, { go_register_any_runtime_type::<deeper>("main.deeper", |__value| { let __typed = __value.downcast_ref::<deeper>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<deeper>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<deeper>().expect("registered interface equality type mismatch"); __right.downcast_ref::<deeper>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __element = (*d.borrow().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any> }, Box::new({ let __element = (*unnamed.borrow().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any>]; for x in __range_values.into_iter() {
        let (_, mut isLocal) = ({
        let val = Rc::new(RefCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localT>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localTPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<localT>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(localTPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
        }
    });
        let (_, mut isWants) = ({
        let val = Rc::new(RefCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
        }
    });
        println!("{} {} {} {}", format!("{}", isLocal), format!("{}", isWants), format!("{}", example_lib::is(Rc::new(RefCell::new(Some(go_any_clone(x.as_ref())))))), format!("{}", { let __recv = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("interface {}".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(20)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![]))) }))); let __result = (*__recv.borrow().as_ref().unwrap()).num_method(); __result }));
    } }
}

fn main() {
    go_install_panic_exit();
    ::example_lib::__go_init_all();

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hiding();
        let mut b = Rc::new(RefCell::new(Some(both { local_t: Rc::new(RefCell::new(Some(localT { s: Rc::new(RefCell::new(Some("x".to_string()))), ..Default::default() }))), t: Rc::new(RefCell::new(Some(example_lib::r#mod::T { n: Rc::new(RefCell::new(Some(4))), ..Default::default() }))), ..Default::default() })));
        let mut i: Rc<RefCell<Option<Box<dyn localI>>>> = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn localI>)));
        let mut j: Rc<RefCell<Option<Box<dyn example_lib::r#mod::I>>>> = Rc::new(RefCell::new(Some(Box::new(bothPtr(b.clone().clone())) as Box<dyn example_lib::r#mod::I>)));
        println!("{} {} {}", format!("{}", (*{ let __recv = i.clone(); let __recv_ptr: *mut Box<dyn localI> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn localI> }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())), format!("{}", (*example_lib::call(j.clone()).borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = b.clone(); let __recv_ptr: *mut both = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut both }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())));
        println!("{} {} {}", format!("{}", (*call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))).borrow().as_ref().unwrap())), format!("{}", (*call(Rc::new(RefCell::new(Some(Box::new(bothPtr(b.clone().clone())) as Box<dyn wants>)))).borrow().as_ref().unwrap())), format!("{}", (*literal(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn AnonymousInterface1>; __arg_value })))).borrow().as_ref().unwrap())));
        let mut e: Rc<RefCell<Option<Box<dyn Any>>>> = Rc::new(RefCell::new(Some({ go_register_any_runtime_type::<both>("main.both", |__value| { let __typed = __value.downcast_ref::<both>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<both>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<both>().expect("registered interface equality type mismatch"); __right.downcast_ref::<both>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any> })));
        let (_, mut isLocal) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localT>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localTPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<localT>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(localTPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
        }
    });
        let (_, mut isWants) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
        }
    });
        println!("{} {} {}", format!("{}", isLocal), format!("{}", isWants), format!("{}", example_lib::is(go_any_handle_copy(&e))));
        { let new_val = { go_register_any_runtime_type::<example_lib::r#mod::T>("lib.T", |__value| { let __typed = __value.downcast_ref::<example_lib::r#mod::T>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<example_lib::r#mod::T>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<example_lib::r#mod::T>().expect("registered interface equality type mismatch"); __right.downcast_ref::<example_lib::r#mod::T>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(example_lib::r#mod::T { ..Default::default() }) as Box<dyn Any> }; *e.borrow_mut() = Some(new_val); };
        { let (__tmp_0, __tmp_1) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localT>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localTPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<localT>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(localTPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
        }
    }); isLocal = __tmp_1; };
        { let (__tmp_0, __tmp_1) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
        }
    }); isWants = __tmp_1; };
        println!("{} {} {}", format!("{}", isLocal), format!("{}", isWants), format!("{}", example_lib::is(go_any_handle_copy(&e))));
        { let new_val = { go_register_any_runtime_type::<localT>("main.localT", |__value| { let __typed = __value.downcast_ref::<localT>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<localT>().expect("registered interface clone type mismatch"); Box::new(__typed.__go_value_clone()) as Box<dyn Any> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<localT>().expect("registered interface equality type mismatch"); __right.downcast_ref::<localT>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(localT { s: Rc::new(RefCell::new(Some(String::new()))) }) as Box<dyn Any> }; *e.borrow_mut() = Some(new_val); };
        { let (__tmp_0, __tmp_1) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localT>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<localTPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<localT>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(localTPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn localI>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn localI>>)), false)
        }
    }); isLocal = __tmp_1; };
        { let (__tmp_0, __tmp_1) = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                (Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                (Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn wants>))), true)
            } else {
                (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<Box<dyn wants>>)), false)
        }
    }); isWants = __tmp_1; };
        println!("{} {} {}", format!("{}", isLocal), format!("{}", isWants), format!("{}", example_lib::is(go_any_handle_copy(&e))));
        let mut o = Rc::new(RefCell::new(Some(outer { wants: Rc::new(RefCell::new(Some(Box::new((*b.borrow().as_ref().unwrap()).__go_value_clone()) as Box<dyn wants>))), n: Rc::new(RefCell::new(Some(1))), ..Default::default() })));
        println!("{} {} {}", format!("{}", (*{ let __recv = o.clone(); let __recv_ptr: *mut outer = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut outer }; let __result = unsafe { &mut *__recv_ptr }.m(); __result }.borrow().as_ref().unwrap())), format!("{}", (*example_lib::call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = o.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_lib::r#mod::I>; __arg_value })))).borrow().as_ref().unwrap())), format!("{}", (*call(Rc::new(RefCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = o.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn wants>; __arg_value })))).borrow().as_ref().unwrap())));
        println!("{} {} {} {}", format!("{}", { let __recv = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("main.both".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(25)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![GoReflectField { name: Rc::new(RefCell::new(Some("localT".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Rc::new(RefCell::new(Some("T".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }]))) }))); let __result = (*__recv.borrow().as_ref().unwrap()).num_method(); __result }), format!("{}", { let __recv = reflect::type_for::<Box<dyn wants>>(); let __result = (*__recv.borrow().as_ref().unwrap()).num_method(); __result }), format!("{}", format!("{}", (*(reflect::type_for::<Box<dyn wants>>()).borrow().as_ref().unwrap()))), format!("{}", format!("{}", (*(Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("func(main.AnonymousInterface1) string".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(19)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![]))) })))).borrow().as_ref().unwrap()))));
        let mut t = reflect::type_for::<Box<dyn wants>>();
        for k in 0..(({ let __range_len = (*t.borrow().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.borrow().as_ref().unwrap()).method(Rc::new(RefCell::new(Some(k))));
        println!("{} {} {}", format!("{}", (*(*m.borrow().as_ref().unwrap()).name.borrow().as_ref().unwrap()).clone()), format!("{}", (*(*m.borrow().as_ref().unwrap()).pkg_path.borrow().as_ref().unwrap()).clone()), format!("{}", match (*m.borrow().as_ref().unwrap()).r#type.borrow().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    }
        println!("{} {} {} {}", format!("{}", { let __recv = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("main.both".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(25)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![GoReflectField { name: Rc::new(RefCell::new(Some("localT".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Rc::new(RefCell::new(Some("T".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }]))) }))); let __result = (*__recv.borrow().as_ref().unwrap()).implements(t.clone()); __result }), format!("{}", { let __recv = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("main.localT".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(25)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![GoReflectField { name: Rc::new(RefCell::new(Some("s".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }]))) }))); let __result = (*__recv.borrow().as_ref().unwrap()).implements(t.clone()); __result }), format!("{}", { let __recv = reflect::type_for::<example_lib::r#mod::T>(); let __result = (*__recv.borrow().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn example_lib::r#mod::I>>()); __result }), format!("{}", { let __recv = reflect::type_for::<example_lib::r#mod::T>(); let __result = (*__recv.borrow().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn localI>>()); __result }));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", match (go_recover()).borrow().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }));
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        let _ = ({
        let val = e.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<both>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<byPointerPtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<byValue>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<deeper>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__int>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<outer>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<bothPtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<byValuePtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<deeperPtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<generic__intPtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<outerPtr>() {
                Rc::new(RefCell::new(Some(Box::new(typed_val.clone()) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byPointer>>>>() {
                Rc::new(RefCell::new(Some(Box::new(byPointerPtr(typed_val.clone())) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<both>>>>() {
                Rc::new(RefCell::new(Some(Box::new(bothPtr(typed_val.clone())) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<byValue>>>>() {
                Rc::new(RefCell::new(Some(Box::new(byValuePtr(typed_val.clone())) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<deeper>>>>() {
                Rc::new(RefCell::new(Some(Box::new(deeperPtr(typed_val.clone())) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<generic__int>>>>() {
                Rc::new(RefCell::new(Some(Box::new(generic__intPtr(typed_val.clone())) as Box<dyn wants>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<outer>>>>() {
                Rc::new(RefCell::new(Some(Box::new(outerPtr(typed_val.clone())) as Box<dyn wants>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });

        // Execute deferred functions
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
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub by_value: Rc<RefCell<Option<byValue>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.by_value.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            by_value: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn m(&self) -> Rc<RefCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.by_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.m()
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(byValue::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            by_value: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.by_value.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl GoValueClone for localT {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for both {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for outer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for byValue {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for byPointer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for generic__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for deeper {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
