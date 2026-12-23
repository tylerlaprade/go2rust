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

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

pub(crate) const V_: i64 = 3;
pub(crate) const X: i64 = 10;
pub(crate) const X_: i64 = 20;


#[derive(Debug, Clone)]
pub struct clone_ {
    pub clone: Rc<RefCell<Option<i64>>>,
    pub clone_: Rc<RefCell<Option<i64>>>,
}

impl clone_ {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.clone.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.clone_.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            clone: __go_clone_0_0,
            clone_: __go_clone_0_1,
        }
    }
}


impl Default for clone_ {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(0)));
        Self {
            clone: __go_default_0_0,
            clone_: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for clone_ {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.clone.borrow().as_ref().unwrap())) } else { format!("{}", (*self.clone.borrow().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.clone_.borrow().as_ref().unwrap())) } else { format!("{}", (*self.clone_.borrow().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{clone:{} clone_:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone)]
pub struct holder {
    pub box_: Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>,
    pub r_: Rc<RefCell<Option<i64>>>,
    pub r: Rc<RefCell<Option<i64>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.box_.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.r_.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_1_1 = { let __guard = self.r.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            box_: __go_clone_0_0,
            r_: __go_clone_1_0,
            r: __go_clone_1_1,
        }
    }
}


impl Default for holder {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(Default::default())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_1_1 = Rc::new(RefCell::new(Some(0)));
        Self {
            box_: __go_default_0_0,
            r_: __go_default_1_0,
            r: __go_default_1_1,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.box_.borrow().as_ref().unwrap())) } else { format!("{}", (*self.box_.borrow().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.r_.borrow().as_ref().unwrap())) } else { format!("{}", (*self.r_.borrow().as_ref().unwrap())) };
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.r.borrow().as_ref().unwrap())) } else { format!("{}", (*self.r.borrow().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Box_:{} r_:{} r:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2);
        }
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


impl holder {
    pub fn set(&mut self, v_: Rc<RefCell<Option<i64>>>, v__: Rc<RefCell<Option<holder>>>) {
        { let new_val = v_.borrow().as_ref().unwrap().clone(); *self.r.borrow_mut() = Some(new_val); };
        { let new_val = { let __selector_holder = (*v__.borrow().as_ref().unwrap()).r_.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *self.r_.borrow_mut() = Some(new_val); };
    }

    pub fn hide(&mut self, x: Rc<RefCell<Option<i64>>>, x_: Rc<RefCell<Option<i64>>>) {
        { let new_val = x.borrow().as_ref().unwrap().clone(); *self.r.borrow_mut() = Some(new_val); };
        { let new_val = x_.borrow().as_ref().unwrap().clone(); *self.r_.borrow_mut() = Some(new_val); };
    }

    pub fn make_(&self, _arg0: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>> {
        let embedded = self.box_.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.make_(_arg0)
    }

    pub fn string_(&self) -> Rc<RefCell<Option<String>>> {
        let embedded = self.box_.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string_()
    }
}

impl example_com_under_kit_::Maker_ for holder {
    fn make_(&self, n_: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>> {
        holder::make_(self, n_)
    }
    fn __go_clone_box_maker_(&self) -> Box<dyn example_com_under_kit_::Maker_> {
        Box::new(self.clone()) as Box<dyn example_com_under_kit_::Maker_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_maker_(&self, other: &dyn example_com_under_kit_::Maker_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holder>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct holderPtr(pub Rc<RefCell<Option<holder>>>);

impl std::fmt::Display for holderPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl example_com_under_kit_::Maker_ for holderPtr {
    fn make_(&self, n_: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>> {
        let __recv_ptr: *const holder = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const holder };
        let __recv = unsafe { &*__recv_ptr };
        holder::make_(__recv, n_)
    }
    fn __go_clone_box_maker_(&self) -> Box<dyn example_com_under_kit_::Maker_> {
        Box::new(self.clone()) as Box<dyn example_com_under_kit_::Maker_>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_maker_(&self, other: &dyn example_com_under_kit_::Maker_) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holderPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn named_() -> (Rc<RefCell<Option<Rc<dyn StdError>>>>, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut err_: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(None));
    let mut n_: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut result0_: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let mut __named_result_err_ = err_.clone();
    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut n__defer_captured = n_.clone(); let mut result0__defer_captured = result0_.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut n__defer_captured = n__defer_captured.clone();
        let mut result0__defer_captured = result0__defer_captured.clone();
        { let mut guard = n__defer_captured.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let mut guard = result0__defer_captured.borrow_mut(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        {
        let mut err_ = Rc::new(RefCell::new(Some(Rc::<dyn StdError>::from(Box::<dyn StdError>::from("inner".to_string())))));;
        if { let __nil_result = (*err_.borrow()).is_some(); __nil_result } {
            {
        { let __rhs_holder = err_.clone(); let new_val = (*__rhs_holder.borrow()).clone(); *__named_result_err_.borrow_mut() = new_val; };;
        { let new_val = 1; *n_.borrow_mut() = Some(new_val); };;
        { let new_val = 2; *result0_.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (__named_result_err_.clone(), (*n_.borrow().as_ref().unwrap()), (*result0_.borrow().as_ref().unwrap()));
    };
        }
    }
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return (err_.clone(), (*n_.borrow().as_ref().unwrap()), (*result0_.borrow().as_ref().unwrap()));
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
            (err_.clone(), (*n_.borrow().as_ref().unwrap()), (*result0_.borrow().as_ref().unwrap()))
        }
    }
}

pub fn unnamed_(result0_: Rc<RefCell<Option<i64>>>) -> (i64, Rc<RefCell<Option<Rc<dyn StdError>>>>) {
    let mut result0 = Rc::new(RefCell::new(Some((*result0_.borrow().as_ref().unwrap()) * 2)));
    return ({ let __arg_value = (*result0.borrow().as_ref().unwrap()) + (*result0_.borrow().as_ref().unwrap()); __arg_value }, Rc::new(RefCell::new(None)));
}

fn main() {
    go_install_panic_exit();
    ::example_com_under_kit_::__go_init_all();

    let mut b = example_com_under_kit_::new_(Rc::new(RefCell::new(Some(example_com_under_kit_::SIZE_))), Rc::new(RefCell::new(Some("t".to_string()))));
    let mut m_: Rc<RefCell<Option<Box<dyn example_com_under_kit_::kit::Maker_>>>> = Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn example_com_under_kit_::kit::Maker_>)));
    let mut h = {
        let __owner = Rc::new(RefCell::new(Some(holder { box_: { let __recv = (*m_.borrow().as_ref().unwrap()).clone(); let __result = __recv.make_(Rc::new(RefCell::new(Some((*example_com_under_kit_::Total_.borrow().as_ref().unwrap()).clone())))); __result }, r_: Rc::new(RefCell::new(Some(1))), r: Rc::new(RefCell::new(Some(2))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.borrow(); __owner_guard.as_ref().unwrap().box_.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.borrow(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __recv = h.clone(); let __recv_ptr: *mut holder = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut holder }; let __result = unsafe { &mut *__recv_ptr }.set(Rc::new(RefCell::new(Some(7))), Rc::new(RefCell::new(Some(holder { r_: Rc::new(RefCell::new(Some(8))), ..Default::default() })))); __result };
    { let __go_print_arg_1 = { let __recv = h.clone(); let __recv_ptr: *const holder = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const holder }; let __result = unsafe { &*__recv_ptr }.string_(); __result }; let __go_print_value = print!("{:#} {} {}\n", go_format_plus(true, || format!("{:#}", { let __v = (*h.borrow().as_ref().unwrap()).__go_value_clone(); __v })), { let __v = (*__go_print_arg_1.borrow().as_ref().unwrap()).clone(); __v }, { let _ = (*(*h.borrow().as_ref().unwrap()).box_.borrow().as_ref().unwrap()).clone(); "kit_.Box_" }); __go_print_value };
    { let __recv = h.clone(); let __recv_ptr: *mut holder = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut holder }; let __result = unsafe { &mut *__recv_ptr }.hide(Rc::new(RefCell::new(Some(20))), Rc::new(RefCell::new(Some(3)))); __result };
    println!("{} {} {} {} {}", format!("{}", (*(*h.borrow().as_ref().unwrap()).r.borrow().as_ref().unwrap())), format!("{}", (*(*h.borrow().as_ref().unwrap()).r_.borrow().as_ref().unwrap())), format!("{}", X), format!("{}", X_), format!("{}", V_));
    let (mut text, mut err) = (Rc::new(RefCell::new(Some(Vec::from({ let __unsupported: std::vec::Vec<u8> = panic!("go2rust: json.Marshal of a value that is not a struct is not supported yet"); #[allow(unreachable_code)] __unsupported })))), Rc::new(RefCell::new(None::<Rc<dyn StdError>>)));
    let mut text = { let __slice_header = GoSliceHeader::go_slice_header(&text); Rc::new(RefCell::new(__slice_header)) };
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((text.borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())), format!("{}", { let __text = match err.borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut t = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("*main.holder".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(22)))), elem: Rc::new(RefCell::new(Some(Box::new(GoReflectType { name: Rc::new(RefCell::new(Some("main.holder".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(25)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![GoReflectField { name: Rc::new(RefCell::new(Some("Box_".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Rc::new(RefCell::new(Some("r_".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Rc::new(RefCell::new(Some("r".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }]))) })))), fields: Rc::new(RefCell::new(Some(vec![]))) })));
    for i in 0..(({ let __range_len = (*t.borrow().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        println!("{} {}", format!("{}", (*(*(*t.borrow().as_ref().unwrap()).method(Rc::new(RefCell::new(Some(i)))).borrow().as_ref().unwrap()).name.borrow().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", match (*(*t.borrow().as_ref().unwrap()).method(Rc::new(RefCell::new(Some(i)))).borrow().as_ref().unwrap()).r#type.borrow().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })));
    }
    for i in 0..(({ let __range_len = { let __recv = (*t.borrow().as_ref().unwrap()).elem(); let __result = (*__recv.borrow().as_ref().unwrap()).num_field(); __result }; __range_len }) as i64) {
        println!("{}", format!("{}", (*(*{ let __recv = (*t.borrow().as_ref().unwrap()).elem(); let __result = (*__recv.borrow().as_ref().unwrap()).field(Rc::new(RefCell::new(Some(i)))); __result }.borrow().as_ref().unwrap()).name.borrow().as_ref().unwrap()).clone()));
    }
    println!("{}", format!("{}", { let __recv = (*{ let __recv = { let __recv = Rc::new(RefCell::new(Some(GoReflectValue { typ: Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(0)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![]))) }))), fields: Rc::new(RefCell::new(Some(vec![]))), bool_getter: Rc::new(RefCell::new(None)), bool_setter: Rc::new(RefCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __result = (*__recv.borrow().as_ref().unwrap()).method_by_name("Make_".to_string()); __result }; let __result = (*__recv.borrow().as_ref().unwrap()).call(Rc::new(RefCell::new(Some(vec![{ let __v = Rc::new(RefCell::new(Some(GoReflectValue { typ: Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(0)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![]))) }))), fields: Rc::new(RefCell::new(Some(vec![]))), bool_getter: Rc::new(RefCell::new(None)), bool_setter: Rc::new(RefCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.borrow().as_ref().unwrap()).clone(); __owned }])))); __result }.borrow().as_ref().unwrap())[(0) as usize].clone().field(0); let __result = (*__recv.borrow().as_ref().unwrap()).int(); __result }));
    print!("{:#} {}\n", go_format_plus(true, || format!("{:#}", clone_ { clone: Rc::new(RefCell::new(Some(1))), clone_: Rc::new(RefCell::new(Some(2))), ..Default::default() })), { let _ = clone_ { clone: Rc::new(RefCell::new(Some(0))), clone_: Rc::new(RefCell::new(Some(0))) }; "main.clone_" });
    let (mut __go_mv_1_0, mut __go_mv_1_1, mut __go_mv_1_2) = named_();
    println!("{} {} {}", format!("{}", { let __text = match __go_mv_1_0.borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", __go_mv_1_1), format!("{}", __go_mv_1_2));
    let (mut __go_mv_2_0, mut __go_mv_2_1) = unnamed_(Rc::new(RefCell::new(Some(4))));
    println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", { let __text = match __go_mv_2_1.borrow().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    println!("{} {}", format!("{}", (*__kit___pick___string(Rc::new(RefCell::new(Some("a".to_string()))), Rc::new(RefCell::new(Some("b".to_string()))), Rc::new(RefCell::new(Some(true)))).borrow().as_ref().unwrap())), format!("{}", __kit___pick___int(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(2))), Rc::new(RefCell::new(Some(false))))));
    let (mut f_, mut f) = (Rc::new(RefCell::new(Some({ let mut __recv = (*h.borrow().as_ref().unwrap()).clone(); Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>> { let mut __recv = __recv.clone(); __recv.make_(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>> }))), Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>, __arg1: Rc<RefCell<Option<i64>>>| -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>> { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).make_(__arg1); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>, Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>>))));
    println!("{} {}", format!("{}", (*(*{ let __f: Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>> = f_.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some(1)))) }.borrow().as_ref().unwrap()).width_.borrow().as_ref().unwrap())), format!("{}", (*(*{ let __f: Rc<dyn Fn(Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>, Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<example_com_under_kit_::kit::Box_>>>> = f.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), Rc::new(RefCell::new(Some(2)))) }.borrow().as_ref().unwrap()).width_.borrow().as_ref().unwrap())));
    let mut i_ = Rc::new(RefCell::new(Some(0i64)));
    'loop_: loop {
        for i__ in 0..((3) as i64) {
        if (*i_.borrow().as_ref().unwrap()) + i__ == 3 {
        println!("{} {}", format!("{}", { let __v = (*i_.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", i__));
        break 'loop_
    }
    }
        { let mut guard = i_.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn __kit___pick___string(x_: Rc<RefCell<Option<String>>>, x: Rc<RefCell<Option<String>>>, first_: Rc<RefCell<Option<bool>>>) -> Rc<RefCell<Option<String>>> {
    if (*first_.borrow().as_ref().unwrap()) {
        return { let __owned = x_.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };
    }
    { let __owned = x.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

pub fn __kit___pick___int(x_: Rc<RefCell<Option<i64>>>, x: Rc<RefCell<Option<i64>>>, first_: Rc<RefCell<Option<bool>>>) -> i64 {
    if (*first_.borrow().as_ref().unwrap()) {
        return (*x_.borrow().as_ref().unwrap());
    }
    (*x.borrow().as_ref().unwrap())
}

impl GoValueClone for clone_ {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for holder {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
