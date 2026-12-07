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

fn format_slice<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.borrow();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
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

#[derive(Debug, Clone)]
pub struct Task {
    pub name: Rc<RefCell<Option<String>>>,
    pub done: Rc<RefCell<Option<bool>>>,
}

impl Task {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.done.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            done: __go_clone_1_0,
        }
    }
}


impl Default for Task {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(false)));
        Self {
            name: __go_default_0_0,
            done: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.done.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


fn main() {
    go_install_panic_exit();
    ::example_com_genericfuncspkg_util::__go_init_all();

    let mut names = Rc::new(RefCell::new(Some(vec!["ann".to_string(), "bob".to_string(), "cy".to_string()])));
    println!("{} {} {}", format!("{}", __util__index__string(names.clone(), Rc::new(RefCell::new(Some("bob".to_string()))))), format!("{}", __util__index__string(names.clone(), Rc::new(RefCell::new(Some("zed".to_string()))))), format!("{}", __util__index__int(Rc::new(RefCell::new(Some(vec![3i64, 1i64, 4i64]))), Rc::new(RefCell::new(Some(4))))));
    let (mut last, mut ok) = __util__last__string(names.clone());
    let (_, mut okEmpty) = __util__last__float64(Rc::new(RefCell::new(Some(Vec::<f64>::new()))));
    println!("{} {} {}", format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ok), format!("{}", okEmpty));
    let mut tasks = Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(Task { name: Rc::new(RefCell::new(Some("a".to_string()))), done: Rc::new(RefCell::new(Some(true))), ..Default::default() }))), Rc::new(RefCell::new(Some(Task { name: Rc::new(RefCell::new(Some("b".to_string()))), done: Rc::new(RefCell::new(Some(false))), ..Default::default() }))), Rc::new(RefCell::new(Some(Task { name: Rc::new(RefCell::new(Some("c".to_string()))), done: Rc::new(RefCell::new(Some(true))), ..Default::default() })))])));
    println!("{}", format!("{}", __util__count__ptr__task(tasks.clone(), Rc::new(RefCell::new(Some(Rc::new(move |t: Rc<RefCell<Option<Task>>>| -> bool {
        return (*(*t.borrow().as_ref().unwrap()).done.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn(Rc<RefCell<Option<Task>>>) -> bool>))))));
    __util__reverse__ptr__task(tasks.clone());
    __util__reverse__string(names.clone());
    println!("{} {}", format!("{}", (*(*(*tasks.borrow().as_ref().unwrap())[(0) as usize].clone().borrow().as_ref().unwrap()).name.borrow().as_ref().unwrap()).clone()), format!("{}", format_slice(&names)));
    println!("{} {} {}", format!("{}", (*example_com_genericfuncspkg_util::seen::<String>(Rc::new(RefCell::new(Some("x".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*example_com_genericfuncspkg_util::seen::<i64>(Rc::new(RefCell::new(Some(2)))).borrow().as_ref().unwrap())), format!("{}", example_com_genericfuncspkg_util::seen_count()));
    println!("{}", format!("{}", __slices__contains__slice_string__string(names.clone(), Rc::new(RefCell::new(Some("cy".to_string()))))));
}

pub fn __util__index__string(xs: Rc<RefCell<Option<Vec<String>>>>, x: Rc<RefCell<Option<String>>>) -> i64 {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, v) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        if (*v).clone() == (*x.borrow().as_ref().unwrap()) {
        return i;
    }
    } }
    -(1)
}

pub fn __util__index__int(xs: Rc<RefCell<Option<Vec<i64>>>>, x: Rc<RefCell<Option<i64>>>) -> i64 {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, v) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        if v == (*x.borrow().as_ref().unwrap()) {
        return i;
    }
    } }
    -(1)
}

pub fn __util__last__string(xs: Rc<RefCell<Option<Vec<String>>>>) -> (Rc<RefCell<Option<String>>>, bool) {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    let mut zero: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(Some(String::new())));
    if (({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) == (0 as i64) {
        return ({ let __owned = zero.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }, false);
    }
    return ({ let __arg_value = Rc::new(RefCell::new(Some((*xs.borrow().as_ref().unwrap())[((({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) - (1 as i64)) as usize].clone()))); __arg_value }, true);
}

pub fn __util__last__float64(xs: Rc<RefCell<Option<Vec<f64>>>>) -> (f64, bool) {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    let mut zero: Rc<RefCell<Option<f64>>> = Rc::new(RefCell::new(Some(0.0)));
    if (({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) == (0 as i64) {
        return ({ let __arg_value = (*zero.borrow().as_ref().unwrap()); __arg_value }, false);
    }
    return ({ let __arg_value = (*xs.borrow().as_ref().unwrap())[((({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) - (1 as i64)) as usize].clone(); __arg_value }, true);
}

pub fn __util__count__ptr__task(xs: Rc<RefCell<Option<Vec<Rc<RefCell<Option<Task>>>>>>>, keep: Rc<RefCell<Option<Rc<dyn Fn(Rc<RefCell<Option<Task>>>) -> bool>>>>) -> i64 {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    let mut n = Rc::new(RefCell::new(Some(0i64)));
    { let __range_holder = xs.clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for x in __range_values.iter() {
        if { let __f: Rc<dyn Fn(Rc<RefCell<Option<Task>>>) -> bool> = keep.borrow().as_ref().unwrap().clone(); (__f)(x.clone()) } {
        { let new_val = __util_add(Rc::new(RefCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1)))); *n.borrow_mut() = Some(new_val); };
    }
    } }
    return (*n.borrow().as_ref().unwrap());
}

pub fn __util__reverse__ptr__task(xs: Rc<RefCell<Option<Vec<Rc<RefCell<Option<Task>>>>>>>) {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    let (mut i, mut j) = (Rc::new(RefCell::new(Some(0i64))), Rc::new(RefCell::new(Some((({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) - (1 as i64)))));
    while (*i.borrow().as_ref().unwrap()) < (*j.borrow().as_ref().unwrap()) {
        {
            let __go_lhs_sequence_0 = xs.clone();
            let __go_lhs_index_0 = ((*i.borrow().as_ref().unwrap())) as usize;
            let __go_lhs_sequence_1 = xs.clone();
            let __go_lhs_index_1 = ((*j.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = (*xs.borrow().as_ref().unwrap())[((*j.borrow().as_ref().unwrap())) as usize].clone();
            let __tmp_1 = (*xs.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        {
            let __tmp_0 = (*i.borrow().as_ref().unwrap()) + 1;
            let __tmp_1 = (*j.borrow().as_ref().unwrap()) - 1;
            *i.borrow_mut() = Some(__tmp_0);
            *j.borrow_mut() = Some(__tmp_1);
        };
    }
}

pub fn __util__reverse__string(xs: Rc<RefCell<Option<Vec<String>>>>) {
    let mut xs = Rc::new(RefCell::new((*xs.borrow()).clone()));
    let (mut i, mut j) = (Rc::new(RefCell::new(Some(0i64))), Rc::new(RefCell::new(Some((({ let __len = (*xs.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) - (1 as i64)))));
    while (*i.borrow().as_ref().unwrap()) < (*j.borrow().as_ref().unwrap()) {
        {
            let __go_lhs_sequence_0 = xs.clone();
            let __go_lhs_index_0 = ((*i.borrow().as_ref().unwrap())) as usize;
            let __go_lhs_sequence_1 = xs.clone();
            let __go_lhs_index_1 = ((*j.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = (*xs.borrow().as_ref().unwrap())[((*j.borrow().as_ref().unwrap())) as usize].clone();
            let __tmp_1 = (*xs.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        {
            let __tmp_0 = (*i.borrow().as_ref().unwrap()) + 1;
            let __tmp_1 = (*j.borrow().as_ref().unwrap()) - 1;
            *i.borrow_mut() = Some(__tmp_0);
            *j.borrow_mut() = Some(__tmp_1);
        };
    }
}

pub fn __slices__contains__slice_string__string(s: Rc<RefCell<Option<Vec<String>>>>, v: Rc<RefCell<Option<String>>>) -> bool {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return __slices__index__slice_string__string(s.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))) >= 0;
}

pub fn __util_add(a: Rc<RefCell<Option<i64>>>, b: Rc<RefCell<Option<i64>>>) -> i64 {
    (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())
}

pub fn __slices__index__slice_string__string(s: Rc<RefCell<Option<Vec<String>>>>, v: Rc<RefCell<Option<String>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    for __range_index in 0..(({ let __range_holder = s.clone(); let __range_guard = __range_holder.borrow(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        if (*v.borrow().as_ref().unwrap()) == (*s.borrow().as_ref().unwrap())[(i) as usize].clone() {
        return i;
    }
    }
    -(1)
}

impl GoValueClone for Task {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
