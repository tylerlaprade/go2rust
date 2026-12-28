#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::fmt::{Display, Formatter};
use std::rc::{Rc};


/// The Go func value a func-typed expression holds, or None for a nil func.
/// A copy of a func value is a clone of the same closure.
trait GoFuncValue {
    type Func: ?Sized;
    fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>>;
}

macro_rules! impl_go_func_value {
    ($(($($arg:ident),*)),* $(,)?) => { $(
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::rc::Rc<dyn Fn($($arg),*) -> R> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { Some(self.clone()) }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for Option<std::rc::Rc<dyn Fn($($arg),*) -> R>> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { self.clone() }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn($($arg),*) -> R>>>> {
            type Func = dyn Fn($($arg),*) -> R;
            fn go_func_value(&self) -> Option<std::rc::Rc<Self::Func>> { self.borrow().clone() }
        }
    )* };
}
impl_go_func_value!((), (A0), (A0, A1), (A0, A1, A2), (A0, A1, A2, A3), (A0, A1, A2, A3, A4), (A0, A1, A2, A3, A4, A5), (A0, A1, A2, A3, A4, A5, A6), (A0, A1, A2, A3, A4, A5, A6, A7), (A0, A1, A2, A3, A4, A5, A6, A7, A8), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11));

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
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn() -> ()>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn() -> i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<Box<dyn getter>>>>) -> i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>) -> i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>, Rc<RefCell<Option<i64>>>) -> ()>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> ()>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    go_clone_registered_any(value)
}

fn go_any_clone(value: &dyn Any) -> Box<dyn Any> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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

#[derive(Clone, Default)]
pub struct bag {
    pub f: Rc<RefCell<Option<Rc<dyn Fn() -> ()>>>>,
}

impl bag {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.f.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            f: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for bag {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub trait getter: std::fmt::Display + Any {
    fn __go_clone_box_getter(&self) -> Box<dyn getter>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_getter(&self, other: &dyn getter) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn getter> {
    fn clone(&self) -> Self {
        getter::__go_clone_box_getter(self.as_ref())
    }
}

impl getter for example_p::r#mod::TPtr {
    fn get(&self) -> i64 {
        {
            let __recv_ptr: *const example_p::r#mod::T = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const example_p::r#mod::T };
            let __recv = unsafe { &*__recv_ptr };
            example_p::r#mod::T::get(__recv)
        }
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter> {
        Box::new(self.clone()) as Box<dyn getter>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &dyn getter) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<example_p::r#mod::TPtr>() {
            false
        } else {
            false
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::example_p::__go_init_all();

    let mut t = Rc::new(RefCell::new(Some(example_p::r#mod::T { ..Default::default() })));
    let mut mine = Rc::new(RefCell::new(Some(vec![example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>)))), example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| -> i64 { __p__gen__int(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64>)))) as Box<dyn Any>)))), example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<example_p::r#mod::T>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).get(); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>) -> i64>)))) as Box<dyn Any>; __arg_value })))), example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<example_p::r#mod::T>>>, __arg1: Rc<RefCell<Option<i64>>>| { { let __recv = __arg0.clone(); let __result = (*__recv.borrow_mut().as_mut().unwrap()).set(__arg1); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>, Rc<RefCell<Option<i64>>>) -> ()>)))) as Box<dyn Any>; __arg_value })))), example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value })))), example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let __recv = t.clone(); Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| { let __recv_ptr: *mut example_p::r#mod::T = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_p::r#mod::T }; unsafe { &mut *__recv_ptr }.set(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> ()> })))) as Box<dyn Any>; __arg_value }))))])));
    { let __range_holder = example_p::codes(t.clone()).clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, c) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        println!("{} {}", format!("{}", i), format!("{}", c == (*mine.borrow().as_ref().unwrap())[(i) as usize].clone()));
    } }
    println!("{} {}", format!("{}", "variable".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some(Box::new(example_p::F.clone()) as Box<dyn Any>)))) == example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>))))));
    println!("{} {}", format!("{}", "literal".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some(Box::new(example_p::literal().clone()) as Box<dyn Any>)))) == example_p::at(Rc::new(RefCell::new(Some(Box::new(example_p::literal().clone()) as Box<dyn Any>))))));
    let mut b = { let __recv = Rc::new(RefCell::new(Some(GoReflectValue { typ: Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(0)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![]))) }))), fields: Rc::new(RefCell::new(Some(vec![]))), bool_getter: Rc::new(RefCell::new(None)), bool_setter: Rc::new(RefCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __result = (*__recv.borrow().as_ref().unwrap()).field(0); __result };
    println!("{} {} {}", format!("{}", "field".to_string()), format!("{}", (*b.borrow().as_ref().unwrap()).pointer() == example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>))))), format!("{}", (*Rc::new(RefCell::new(Some((*(*b.borrow().as_ref().unwrap()).unsafe_pointer().borrow().as_ref().unwrap()) as usize))).borrow().as_ref().unwrap()) == example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>))))));
    println!("{} {} {}", format!("{}", "printed".to_string()), format!("{}", (*Rc::new(RefCell::new(Some(format!("{:p}", Rc::as_ptr(&example_p::plain))))).borrow().as_ref().unwrap()).clone() == (*Rc::new(RefCell::new(Some(format!("{}", format!("{:#x}", example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>))))))))).borrow().as_ref().unwrap()).clone()), format!("{}", (*Rc::new(RefCell::new(Some(format!("{}", format!("{}", bag { f: Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>))), ..Default::default() }))))).borrow().as_ref().unwrap()).clone() == (*Rc::new(RefCell::new(Some(format!("{{{}}}", format!("{:#x}", example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move || { example_p::plain() }) as Rc<dyn Fn() -> ()>)))) as Box<dyn Any>))))))))).borrow().as_ref().unwrap()).clone()));
    let mut g: Rc<RefCell<Option<Box<dyn getter>>>> = Rc::new(RefCell::new(Some(Box::new(example_p::r#mod::TPtr(t.clone())) as Box<dyn getter>)));
    println!("{} {} {} {}", format!("{}", "interface".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*g.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*g.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value }))))), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*g.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value }))))), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<Box<dyn getter>>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).get(); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<Box<dyn getter>>>>) -> i64>)))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<Box<dyn getter>>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).get(); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<Box<dyn getter>>>>) -> i64>)))) as Box<dyn Any>; __arg_value }))))));
    let (mut m, _) = { let __recv = Rc::new(RefCell::new(Some(GoReflectType { name: Rc::new(RefCell::new(Some("p.T".to_string()))), kind: Rc::new(RefCell::new(Some(reflect_Kind(25)))), elem: Rc::new(RefCell::new(None::<Box<GoReflectType>>)), fields: Rc::new(RefCell::new(Some(vec![GoReflectField { name: Rc::new(RefCell::new(Some("n".to_string()))), tag: Rc::new(RefCell::new(Some(GoReflectStructTag { raw: Rc::new(RefCell::new(Some("".to_string()))) }))) }]))) }))); let __result = (*__recv.borrow().as_ref().unwrap()).method_by_name(Rc::new(RefCell::new(Some("Get".to_string())))); __result };
    println!("{} {}", format!("{}", "reflect".to_string()), format!("{}", (*(*m.borrow().as_ref().unwrap()).func.borrow().as_ref().unwrap()).pointer() == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<example_p::r#mod::T>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).get(); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>) -> i64>)))) as Box<dyn Any>; __arg_value }))))));
    println!("{} {}", format!("{}", "generic".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| -> i64 { __p__gen__int(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64>)))) as Box<dyn Any>)))) == example_p::at(Rc::new(RefCell::new(Some(Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<String>>>| -> Rc<RefCell<Option<String>>> { __p__gen__string(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>>>)))) as Box<dyn Any>))))));
    println!("{} {} {}", format!("{}", "different".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let __recv = t.clone(); Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| { let __recv_ptr: *mut example_p::r#mod::T = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_p::r#mod::T }; unsafe { &mut *__recv_ptr }.set(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> ()> })))) as Box<dyn Any>; __arg_value }))))), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some(Rc::new(move |__arg0: Rc<RefCell<Option<example_p::r#mod::T>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.borrow().as_ref().unwrap()).get(); __result } }) as Rc<dyn Fn(Rc<RefCell<Option<example_p::r#mod::T>>>) -> i64>)))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> })))) as Box<dyn Any>; __arg_value }))))));
    let (mut h, mut k) = (Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> }))), Rc::new(RefCell::new(Some({ let mut __recv = (*t.borrow().as_ref().unwrap()).clone(); Rc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Rc<dyn Fn() -> i64> }))));
    println!("{} {}", format!("{}", "two values".to_string()), format!("{}", example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new({ let __func_value = (*h.borrow()).clone(); __func_value }))) as Box<dyn Any>; __arg_value })))) == example_p::at(Rc::new(RefCell::new(Some({ let __arg_value = Box::new(Rc::new(RefCell::new({ let __func_value = (*k.borrow()).clone(); __func_value }))) as Box<dyn Any>; __arg_value }))))));
}

pub fn __p__gen__int(e: Rc<RefCell<Option<i64>>>) -> i64 {
    (*e.borrow().as_ref().unwrap())
}

pub fn __p__gen__string(e: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    { let __owned = e.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

impl GoValueClone for bag {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
