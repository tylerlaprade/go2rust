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

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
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

#[derive(Clone)]
pub struct Shift {
    pub worker: Arc<GoCell<Option<String>>>,
    pub start: Arc<GoCell<Option<time::r#mod::Time>>>,
    pub length: Arc<GoCell<Option<time::r#mod::Duration_>>>,
}

impl Shift {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.worker.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.start.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = { let __guard = self.length.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            worker: __go_clone_0_0,
            start: __go_clone_1_0,
            length: __go_clone_2_0,
        }
    }
}


impl Default for Shift {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0)))))));
        Self {
            worker: __go_default_0_0,
            start: __go_default_1_0,
            length: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for Shift {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.worker.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.start.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.length.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


impl Shift {
    pub fn end(&self) -> Arc<GoCell<Option<time::r#mod::Time>>> {
        { let __recv = self.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some({ let __selector_holder = self.length.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))); __result }
    }

    pub fn overlaps(&self, o: Arc<GoCell<Option<Shift>>>) -> bool {
        {
            let __go_cond_0 = { let __recv = self.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.before({ let __recv = o.clone(); let __recv_ptr: *const Shift = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Shift }; let __result = unsafe { &*__recv_ptr }.end(); __result }); __result };
            if __go_cond_0 {
                let __go_cond_1 = { let __method_args = (self.end(),); { let __recv = (*o.lock().unwrap().as_ref().unwrap()).start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.before(__method_args.0); __result } };
                __go_cond_1
            } else {
                false
            }
        }
    }
}

fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut base = time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::FEBRUARY as i64))))))), Arc::new(GoCell::new(Some(27))), Arc::new(GoCell::new(Some(9))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr });
    let mut shifts = Arc::new(GoCell::new(Some(vec![
        Shift { worker: Arc::new(GoCell::new(Some("ana".to_string()))), start: Arc::new(GoCell::new(Some({ let __arg_holder = base.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), length: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((8 as i64 * time::HOUR) as i64))))))), ..Default::default() },
        Shift {
            worker: Arc::new(GoCell::new(Some("bo".to_string()))),
            start: { let __recv = base.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((6 as i64 * time::HOUR) as i64)))))))); __result },
            length: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((90 as i64 * time::MINUTE) as i64))))))),
            ..Default::default()
        },
        Shift {
            worker: Arc::new(GoCell::new(Some("cy".to_string()))),
            start: {
                let __recv = { let __recv = base.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add_date(Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(2)))); __result };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
                    Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((-3 as i64 * time::HOUR) as i64))))))),
                );
                __result
            },
            length: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(((10 as i64 * time::HOUR) as i64 + (30 as i64 * time::MINUTE) as i64) as i64))))))),
            ..Default::default()
        },
        Shift {
            worker: Arc::new(GoCell::new(Some("ana".to_string()))),
            start: { let __recv = base.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.add_date(Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(3)))); __result },
            length: Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((((4 as i64 * time::HOUR) as i64 + (15 as i64 * time::MINUTE) as i64) as i64 + (30 as i64 * time::SECOND) as i64) as i64))))))),
            ..Default::default()
        },
    ])));
    let shifts_closure_clone = shifts.clone(); { let __sort_target = shifts_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let shifts_closure_clone_closure_clone = shifts_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return { let __recv = { let __seq = { let __seq_holder = shifts_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.before(Arc::new(GoCell::new(Some({ let __selector_holder = { let __seq = { let __seq_holder = shifts_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.start.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })))); __result };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    let mut total = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<time::r#mod::Duration_>>>>::from([]))));
    { let __range_holder = shifts.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for s in __range_values.iter() {
        let s = &s.__go_value_clone();
        { let __map_holder = total.clone(); let __key = { let __selector_holder = s.worker.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __rhs = (*s.length.lock().unwrap().as_ref().unwrap()).clone(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(0)))))))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
        print!("{} {} -> {} ({}, {})\n", format!("{:<4}", (*s.worker.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __recv = s.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("Mon Jan 2 15:04".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
    let __recv = s.end();
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).format(
        Arc::new(GoCell::new(Some("3:04PM".to_string()))),
    );
    __result
}.lock().unwrap().as_ref().unwrap())), format!("{}", (*s.length.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __recv = s.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.weekday(); __result }.lock().unwrap().as_ref().unwrap())));
    } }
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*shifts.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*shifts.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        if {
    let __recv = {
        let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
        __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone()
    };
    let __result = __recv.overlaps(
        Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.__go_value_clone()))),
    );
    __result
} {
        { let __go_print_arg_1 = { let __recv = { let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.start.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.sub(Arc::new(GoCell::new(Some({ let __selector_holder = { let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.start.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })))); __result }; let __go_print_value = println!("{} {} {} {}", format!("{}", "overlap:".to_string()), format!("{}", (*{ let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.worker.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __seq = { let __seq_holder = shifts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.worker.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let mut names = Arc::new(GoCell::new(Some({ let mut v: Vec<String> = (0..(({ let __len = (*total.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })) as usize).map(|_| "".to_string()).collect(); v.truncate((0) as usize); v })));
    for (n, _) in { let __range_holder = total.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = names.clone(); let __append_value = n.clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *names.lock().unwrap() = __slice_header; };
    }
    sort::strings(names.clone());
    { let __range_holder = names.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for n in __range_values.iter() {
        let mut d = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some({ let __named_value = (*{ let __map = { let __map_holder = total.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(n)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| time::r#mod::Duration_(Arc::new(GoCell::new(Some(0))))) }.0.lock().unwrap().as_ref().unwrap()); __named_value })))))));
        print!("{}: {} = {}h = {}m\n", format!("{}", n), format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{:.2}", time::r#mod::Duration_::hours(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value })), format!("{}", (*Arc::new(GoCell::new(Some(time::r#mod::Duration_::minutes(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }) as i64))).lock().unwrap().as_ref().unwrap())));
    } }
    let mut leap = {
        let __recv = time::date(Arc::new(GoCell::new(Some(2024))), Arc::new(GoCell::new(Some(time::r#mod::Month(Arc::new(GoCell::new(Some(time::FEBRUARY as i64))))))), Arc::new(GoCell::new(Some(28))), Arc::new(GoCell::new(Some(23))), Arc::new(GoCell::new(Some(30))), Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(0))), { let __global_ptr = (*time::UTC.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr });
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
            Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64))))))),
        );
        __result
    };
    println!("{} {} {} {}", format!("{}", (*{ let __recv = leap.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.format(Arc::new(GoCell::new(Some("2006-01-02 15:04:05".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = leap.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.year_day(); __result }), format!("{}", (*{ let __recv = leap.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.month(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = leap.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.day(); __result }));
    let (mut d, mut err) = time::parse_duration(Arc::new(GoCell::new(Some("1h15m30.5s".to_string()))));
    println!("{} {} {} {} {}", format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*time::r#mod::Duration_::round(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MINUTE as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*time::r#mod::Duration_::truncate(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64)))))))).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string((time::r#mod::Duration_::seconds(&{ let __recv_value = (*d.lock().unwrap().as_ref().unwrap()).clone(); __recv_value })) as f64, false); __text });
    { let (__tmp_0, __tmp_1) = time::parse_duration(Arc::new(GoCell::new(Some("abc".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let (mut t, __tmp_1) = time::parse(Arc::new(GoCell::new(Some("2006-01-02".to_string()))), Arc::new(GoCell::new(Some("2024-03-01".to_string())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
    println!("{} {} {} {}", format!("{}", (*time::r#mod::Duration_::round(&{ let __recv_value = (*{ let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.sub(Arc::new(GoCell::new(Some({ let __arg_holder = base.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }, Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.equal(Arc::new(GoCell::new(Some({ let __arg_holder = base.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }), format!("{}", { let __recv = t.clone(); let __recv_ptr: *const time::r#mod::Time = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const time::r#mod::Time }; let __result = unsafe { &*__recv_ptr }.after(Arc::new(GoCell::new(Some({ let __arg_holder = base.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); __result }));
    let mut sb: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut wd = Arc::new(GoCell::new(Some(time::r#mod::Weekday(Arc::new(GoCell::new(Some(time::SUNDAY as i64)))))));
    while {
        let __tmp_x = ({ let __v = (*wd.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = time::r#mod::Weekday(Arc::new(GoCell::new(Some(time::SATURDAY as i64))));
        __tmp_x <= __tmp_y
    } {
        { let __method_args = (Arc::new(GoCell::new(Some({ let __s = &((*time::r#mod::Weekday::string(&{ let __recv_value = (*wd.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }).lock().unwrap().as_ref().unwrap()).clone()); let __high = (2) as usize; __s[..__high].to_string() }))),); { let __recv = sb.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_string(__method_args.0); __result } };
        { let mut guard = wd.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + 1 as i64); }
    }
    println!("{} {} {} {}", format!("{}", (*{ let __recv = sb.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(((1500 as i64) * time::MILLISECOND) as i64))))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(0 as i64))))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some((-2 as i64 * time::SECOND) as i64))))));
}

impl GoValueClone for Shift {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
