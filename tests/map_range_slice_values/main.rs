#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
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

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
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

/// Runs an append, __store, for elements whose Go copy is not their Clone,
/// such as a struct of cells. When the append moves the slice to a new
/// backing array, the elements it carried over are replaced with __copy of
/// them, so the old array and the new one share nothing.
trait GoSliceAppendCopying<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T);
}

impl<T: Clone> GoSliceAppendCopying<T> for GoSlice<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T) {
        let __before = self.clone();
        let __len = self.len();
        __store(self);
        if !self.shares_backing_with(&__before) {
            for __i in 0..__len.min(self.len()) {
                let __value = __copy(&self.as_slice()[__i]);
                self.as_mut_slice()[__i] = __value;
            }
        }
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
pub struct Group {
    pub name: Arc<GoCell<Option<String>>>,
    pub members: Arc<GoCell<Option<Vec<String>>>>,
}

impl Group {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.members.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            members: __go_clone_1_0,
        }
    }
}


impl Default for Group {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            members: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.members));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub fn count(s: Arc<GoCell<Option<Vec<String>>>>) -> i64 {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    return ({ let __len = (*s.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64;
}

pub fn grow(mut s: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<Vec<String>>>> {
    let mut s = Arc::new(GoCell::new((*s.lock().unwrap()).clone()));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = "extra".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *s.lock().unwrap() = __slice_header; };
    return s.clone();
}

fn main() {
    go_install_panic_exit();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut teams = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<String>>>>>::from([("red".to_string(), Arc::new(GoCell::new(Some(vec!["ann".to_string(), "bob".to_string()])))), ("blue".to_string(), Arc::new(GoCell::new(None)))]))));
    let mut groups: Arc<GoCell<Option<Vec<Group>>>> = Arc::new(GoCell::new(None));
    let mut total = Arc::new(GoCell::new(Some(0i64)));
    let mut lines: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    for (name, __range_copy_members) in { let __range_holder = teams.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut members = Arc::new(GoCell::new(__range_copy_members.lock().unwrap().clone()));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = groups.clone(); let __append_value = Group { name: Arc::new(GoCell::new(Some(name.clone()))), members: { let __slice_header = GoSliceHeader::go_slice_header(&members); Arc::new(GoCell::new(__slice_header)) }, ..Default::default() }; let mut __appended: Vec<Group> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *groups.lock().unwrap() = __slice_header; };
        { let __rhs = count(members.clone()); let mut guard = total.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        let mut copied = Arc::new(GoCell::new(members.lock().unwrap().clone()));
        let mut index = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<String>>>>>::from([(name.clone(), { let __slice_header = GoSliceHeader::go_slice_header(&members); Arc::new(GoCell::new(__slice_header)) })]))));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = lines.clone(); let __append_value = (*Arc::new(GoCell::new(Some(format!("{}{} {} {}", format!("{}", name), format!("{}", { let __nil_result = (*copied.lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", ({ let __len = (*{ let __map = { let __map_holder = index.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&name)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __nil_target = Group { members: { let __slice_header = GoSliceHeader::go_slice_header(&members); Arc::new(GoCell::new(__slice_header)) }, ..Default::default() }.members.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }))))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *lines.lock().unwrap() = __slice_header; };
    }
    sort::strings(lines.clone());
    let groups_closure_clone = groups.clone(); { let __sort_target = groups_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let groups_closure_clone_closure_clone = groups_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __tmp_x = { let __selector_holder = { let __seq = { let __seq_holder = groups_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __selector_holder = { let __seq = { let __seq_holder = groups_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            __tmp_x < __tmp_y
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    println!("{} {} {}", format!("{}", format_slice(&lines)), format!("{}", format_slice(&groups)), format!("{}", { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    for (name, __range_copy_members) in { let __range_holder = teams.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut members = Arc::new(GoCell::new(__range_copy_members.lock().unwrap().clone()));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = members.clone(); let __append_value = "zed".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *members.lock().unwrap() = __slice_header; };
        if { let __tmp_x = name.clone(); let __tmp_y = "blue".to_string(); __tmp_x == __tmp_y } {
        { let __slice_header = None; *members.lock().unwrap() = __slice_header; };
    }
        let _ = grow(members.clone());
    }
    println!("{} {} {}", format!("{}", format_slice(&{ let __map = { let __map_holder = teams.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"red".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) })), format!("{}", { let __nil_result = (*{ let __map = { let __map_holder = teams.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"blue".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.lock().unwrap()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }), format!("{}", ({ let __len = (*teams.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    for (_, __range_copy_members) in { let __range_holder = teams.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut members = Arc::new(GoCell::new(__range_copy_members.lock().unwrap().clone()));
        if { let __tmp_x = (({ let __len = (*members.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __idx = (0) as usize; let __rhs = "ANN".to_string(); (*members.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    }
    println!("{}", format!("{}", format_slice(&{ let __map = { let __map_holder = teams.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"red".to_string())).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) })));
    let mut funcs: Arc<GoCell<Option<Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>>>>> = Arc::new(GoCell::new(None));
    for (_, __range_copy_members) in { let __range_holder = teams.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut members = Arc::new(GoCell::new(__range_copy_members.lock().unwrap().clone()));
        let members_closure_clone = members.clone(); { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = funcs.clone(); let __append_value = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        return ({ let __len = (*members_closure_clone.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64;
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))); let mut __appended: Vec<Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *funcs.lock().unwrap() = __slice_header; };
    }
    let mut sum = Arc::new(GoCell::new(Some(0i64)));
    { let __range_holder = funcs.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for f in __range_values.iter().cloned() {
        { let __rhs = {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }; let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    } }
    println!("{}", format!("{}", { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

impl GoValueClone for Group {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
