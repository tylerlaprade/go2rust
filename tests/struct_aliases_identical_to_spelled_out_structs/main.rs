#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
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

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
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
pub struct pos {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
}

impl pos {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for pos {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pos {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.x.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.x.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.y.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.y.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{x:{} y:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pos {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.y.lock().unwrap().as_ref().cloned() }; let __right = { other.y.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pos {}

impl PartialOrd for pos {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pos {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.x.lock().unwrap().as_ref().cloned() };
            let __right = { other.x.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.y.lock().unwrap().as_ref().cloned() };
            let __right = { other.y.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Grid {
    pub cells: Arc<GoCell<Option<BTreeMap<pos, Arc<GoCell<Option<i32>>>>>>>,
    pub start: Arc<GoCell<Option<pos>>>,
}

impl Grid {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.cells.clone();
        let __go_clone_1_0 = { let __guard = self.start.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            cells: __go_clone_0_0,
            start: __go_clone_1_0,
        }
    }
}


impl Default for Grid {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(pos::default())));
        Self {
            cells: __go_default_0_0,
            start: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = go_format_plus(__go_plus, || format!("{}", format_map(&self.cells)));
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.start.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.start.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{cells:{} start:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub fn neighbors(p: Arc<GoCell<Option<pos>>>) -> Arc<GoCell<Option<Vec<pos>>>> {
    Arc::new(GoCell::new(Some(vec![pos { x: Arc::new(GoCell::new(Some({ let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }))), y: Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).y.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ..Default::default() }, pos { x: Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).x.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), y: Arc::new(GoCell::new(Some({ let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }))), ..Default::default() }])))
}

pub fn far(ps: Arc<GoCell<Option<Vec<pos>>>>) -> Arc<GoCell<Option<pos>>> {
    let mut ps = Arc::new(GoCell::new((*ps.lock().unwrap()).clone()));
    let mut best: Arc<GoCell<Option<pos>>> = Arc::new(GoCell::new(Some(Default::default())));

    { let __range_holder = ps.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for p in __range_values.iter() {
        let p = &p.__go_value_clone();
        if {
            let __tmp_x = { let __tmp_x = (*p.x.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*p.y.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
            let __tmp_y = { let __tmp_x = (*{ let __field = (*best.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*best.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
            __tmp_x > __tmp_y
        } {
        { let new_val = (*p).__go_value_clone(); *best.lock().unwrap() = Some(new_val); };
    }
    } }
    best.clone()
}

pub fn describe(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<pos>()).is_some() {
        let t = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<pos>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return Arc::new(GoCell::new(Some(format!("pos({},{})", format!("{}", (*{ let __field = (*t.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*t.lock().unwrap().as_ref().unwrap()).y.clone(); __field }.lock().unwrap().as_ref().unwrap()))))));;
    }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
}

fn main() {
    go_install_panic_exit();
    ::math_bits::__go_init_all();
    ::sort::__go_init_all();

    let mut a: Arc<GoCell<Option<pos>>> = Arc::new(GoCell::new(Some(pos { x: Arc::new(GoCell::new(Some(3))), y: Arc::new(GoCell::new(Some(4))), ..Default::default() })));
    println!("{} {}", format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap())), go_format_plus(false, || format!("{}", format_slice(&neighbors(a.clone())))));
    let mut g = Arc::new(GoCell::new(Some(Grid { cells: Arc::new(GoCell::new(Some(BTreeMap::<pos, Arc<GoCell<Option<i32>>>>::from([])))), start: Arc::new(GoCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), ..Default::default() })));
    { let __range_holder = neighbors(Arc::new(GoCell::new(Some({ let __selector_holder = (*g.lock().unwrap().as_ref().unwrap()).start.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for n in __range_values.iter() {
        let n = &n.__go_value_clone();
        { let __map_key = (*n).__go_value_clone(); let __map_value = Arc::new(GoCell::new(Some(('#' as i32)))); (*(*g.lock().unwrap().as_ref().unwrap()).cells.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } }
    { let __map_key = pos { x: Arc::new(GoCell::new(Some(0))), y: Arc::new(GoCell::new(Some(0))) }; let __map_value = Arc::new(GoCell::new(Some(('.' as i32)))); (*(*g.lock().unwrap().as_ref().unwrap()).cells.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    let mut keys: Arc<GoCell<Option<Vec<pos>>>> = Arc::new(GoCell::new(Some({ let mut v: Vec<pos> = (0..(({ let __len = ({ let __len_target = { let __field = (*g.lock().unwrap().as_ref().unwrap()).cells.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })) as usize).map(|_| Default::default()).collect(); v.truncate((0) as usize); v })));
    for (__range_key, _) in { let __range_holder = (*g.lock().unwrap().as_ref().unwrap()).cells.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let k = __range_key.__go_value_clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = keys.clone(); let __append_value = k.clone(); let mut __appended: Vec<pos> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *keys.lock().unwrap() = __slice_header; };
    }
    let keys_closure_clone = keys.clone(); { let __sort_target = keys_closure_clone.clone(); let __sort_less = Arc::new(GoCell::new(Some({ let keys_closure_clone_closure_clone = keys_closure_clone.clone(); Arc::new(move |i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>| -> bool {
        return {
            let __go_cond_0 = {
                let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
                let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
                __tmp_x < __tmp_y
            };
            if __go_cond_0 {
                true
            } else {
                let __go_cond_1 = {
                    let __go_cond_2 = {
                        let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
                        let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.x.lock().unwrap().as_ref().unwrap());
                        __tmp_x == __tmp_y
                    };
                    if __go_cond_2 {
                        let __go_cond_3 = {
                            let __tmp_x = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.y.lock().unwrap().as_ref().unwrap());
                            let __tmp_y = (*{ let __seq = { let __seq_holder = keys_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.y.lock().unwrap().as_ref().unwrap());
                            __tmp_x < __tmp_y
                        };
                        __go_cond_3
                    } else {
                        false
                    }
                };
                __go_cond_1
            }
        };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync> }))); let __sort_len = { let __sort_guard = __sort_target.lock().unwrap(); __sort_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }; let __sort_swap_target = __sort_target.clone(); let __sort_swap = Arc::new(GoCell::new(Some(Arc::new(move |__sort_i: Arc<GoCell<Option<i64>>>, __sort_j: Arc<GoCell<Option<i64>>>| { let __sort_i = (*__sort_i.lock().unwrap().as_ref().unwrap()) as usize; let __sort_j = (*__sort_j.lock().unwrap().as_ref().unwrap()) as usize; let mut __sort_guard = __sort_swap_target.lock().unwrap(); if let Some(__sort_values) = __sort_guard.as_mut() { __sort_values.swap(__sort_i, __sort_j); } }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __sort_data = Arc::new(GoCell::new(Some(::sort::lessSwap { less: __sort_less, swap: __sort_swap }))); ::sort::pdqsort_func(__sort_data, Arc::new(GoCell::new(Some(0))), Arc::new(GoCell::new(Some(__sort_len as i64))), Arc::new(GoCell::new(Some((usize::BITS - __sort_len.leading_zeros()) as i64)))); };
    println!("{} {}", go_format_plus(false, || format!("{}", format_slice(&keys))), format!("{}", (*Arc::new(GoCell::new(Some({ let __code = ({ let __map = { let __map_holder = (*g.lock().unwrap().as_ref().unwrap()).cells.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&pos { x: Arc::new(GoCell::new(Some(4))), y: Arc::new(GoCell::new(Some(4))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", go_format_plus(false, || format!("{}", (*far(keys.clone()).lock().unwrap().as_ref().unwrap()))), format!("{}", { let __tmp_x = (*far(neighbors(Arc::new(GoCell::new(Some(pos { ..Default::default() }))))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = pos { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(0))) }; __tmp_x == __tmp_y } || true));
    let mut b = Arc::new(GoCell::new(Some(pos { x: Arc::new(GoCell::new(Some(3))), y: Arc::new(GoCell::new(Some(4))) })));
    println!("{} {} {} {}", format!("{}", { let __tmp_x = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __tmp_x == __tmp_y }), format!("{}", (*describe(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = b.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*describe(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn Any + Send + Sync>; __arg_value })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*describe(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())));
    let (mut v, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(Box::new((*a.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<pos>() {
                (Arc::new(GoCell::new(Some(typed_val.__go_value_clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
    println!("{} {}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })), format!("{}", ok));
    let mut ps = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<pos>>>>::from([("o".to_string(), Arc::new(GoCell::new(Some(pos { ..Default::default() }))))]))));
    let mut q = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = ps.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"o".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) })));
    { let new_val = 9; *(*q.lock().unwrap().as_ref().unwrap()).y.lock().unwrap() = Some(new_val); };
    { let __map_key = "o".to_string(); let __map_value = { let __owned = q.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) }; (*ps.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    let mut w: Arc<GoCell<Option<pos>>> = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = ps.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&"o".to_string())).map(|__v| __v.lock().unwrap().as_ref().unwrap().__go_value_clone()).unwrap_or_else(|| Default::default()) })));
    print!("{} {}\n", format!("{}", go_format_plus(false, || format_map(&ps))), format!("{:#}", go_format_plus(true, || format!("{:#}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }))));
}

impl GoValueClone for Grid {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
