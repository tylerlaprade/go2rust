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
pub struct Heading {
    pub level: Arc<GoCell<Option<i64>>>,
    pub text: Arc<GoCell<Option<String>>>,
    pub anchor: Arc<GoCell<Option<String>>>,
    pub line: Arc<GoCell<Option<i64>>>,
}

impl Heading {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.level.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.text.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.anchor.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.line.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            level: __go_clone_0_0,
            text: __go_clone_1_0,
            anchor: __go_clone_2_0,
            line: __go_clone_3_0,
        }
    }
}


impl Default for Heading {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            level: __go_default_0_0,
            text: __go_default_1_0,
            anchor: __go_default_2_0,
            line: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for Heading {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.level.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.text.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.anchor.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.line.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}
impl PartialEq for Heading {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.level.lock().unwrap().as_ref().cloned() }; let __right = { other.level.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.text.lock().unwrap().as_ref().cloned() }; let __right = { other.text.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.anchor.lock().unwrap().as_ref().cloned() }; let __right = { other.anchor.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.line.lock().unwrap().as_ref().cloned() }; let __right = { other.line.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct Doc {
    pub headings: Arc<GoCell<Option<Vec<Heading>>>>,
    pub links: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<Vec<i64>>>>>>>>,
    pub words: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
    pub code: Arc<GoCell<Option<i64>>>,
    pub lines: Arc<GoCell<Option<i64>>>,
}

impl Doc {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.headings.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.links.clone();
        let __go_clone_2_0 = self.words.clone();
        let __go_clone_3_0 = { let __guard = self.code.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = { let __guard = self.lines.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            headings: __go_clone_0_0,
            links: __go_clone_1_0,
            words: __go_clone_2_0,
            code: __go_clone_3_0,
            lines: __go_clone_4_0,
        }
    }
}


impl Default for Doc {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_4_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            headings: __go_default_0_0,
            links: __go_default_1_0,
            words: __go_default_2_0,
            code: __go_default_3_0,
            lines: __go_default_4_0,
        }
    }
}

impl std::fmt::Display for Doc {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.headings));
        let __go_fmt_1 = format!("{}", format_map_nil(&self.links, "[]"));
        let __go_fmt_2 = format!("{}", format_map(&self.words));
        let __go_fmt_3 = format!("{}", (*self.code.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_4 = format!("{}", (*self.lines.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4)
    }
}


pub(crate) static linkRE: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<regexp::r#mod::Regexp>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *linkRE.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *linkRE.lock().unwrap() = Some(regexp::must_compile(Arc::new(GoCell::new(Some("\\[([^\\]]+)\\]\\(([^)]+)\\)".to_string())))));
}


pub fn slug(s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let mut b: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut dash = Arc::new(GoCell::new(Some(false)));
    for (_, __range_r) in { let __range_string = (*strings::to_lower(Arc::new(GoCell::new(Some({ let __arg_holder = s.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap()).clone(); __range_string }.char_indices() {
        let r = __range_r as i32;
        if unicode::is_letter(Arc::new(GoCell::new(Some(r)))) || unicode::is_digit(Arc::new(GoCell::new(Some(r)))) {
            { let __recv = b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_rune(Arc::new(GoCell::new(Some(r)))); __result };
            { let new_val = false; *dash.lock().unwrap() = Some(new_val); };
        } else if !{ let __v = (*dash.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __tmp_x = { let __recv = b.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __tmp_y = 0; __tmp_x > __tmp_y } {
            { let __recv = b.clone(); let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('-' as u8) as u8)))); __result };
            { let new_val = true; *dash.lock().unwrap() = Some(new_val); };
        }
    }
    return strings::trim_suffix({ let __recv = b.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }, Arc::new(GoCell::new(Some("-".to_string()))));
}

pub fn parse(sc: Arc<GoCell<Option<bufio::scan::Scanner>>>) -> Arc<GoCell<Option<Doc>>> {
    let mut d = Arc::new(GoCell::new(Some(Doc { links: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<i64>>>>>::from([])))), words: Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))), ..Default::default() })));
    let mut seen = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut inCode = Arc::new(GoCell::new(Some(false)));
    while { let __recv = sc.clone(); let __recv_ptr: *mut bufio::scan::Scanner = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut bufio::scan::Scanner }; let __result = unsafe { &mut *__recv_ptr }.scan(); __result } {
        { let __target = (*d.lock().unwrap().as_ref().unwrap()).lines.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        let mut line = { let __recv = sc.clone(); let __recv_ptr: *const bufio::scan::Scanner = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bufio::scan::Scanner }; let __result = unsafe { &*__recv_ptr }.text(); __result };
        if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("```".to_string())))) {
        { let new_val = !{ let __v = (*inCode.lock().unwrap().as_ref().unwrap()).clone(); __v }; *inCode.lock().unwrap() = Some(new_val); };
        if { let __v = (*inCode.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        { let __target = (*d.lock().unwrap().as_ref().unwrap()).code.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        continue
    }
        if { let __v = (*inCode.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        continue
    }
        {
        let mut level = Arc::new(GoCell::new(Some({ let __tmp_x = (({ let __len = (*line.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = (({ let __len = (*strings::trim_left(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("#".to_string())))).lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); __tmp_x - __tmp_y })));;
        if { let __tmp_x = { let __v = (*level.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } && { let __tmp_x = { let __v = (*level.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 6; __tmp_x <= __tmp_y } && strings::has_prefix(Arc::new(GoCell::new(Some({ let __s = &((*line.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __v = (*level.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; __s[__low..].to_string() }))), Arc::new(GoCell::new(Some(" ".to_string())))) {
            let mut text = strings::trim_space(Arc::new(GoCell::new(Some({ let __s = &((*line.lock().unwrap().as_ref().unwrap()).clone()); let __low = ({ let __v = (*level.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; __s[__low..].to_string() }))));;
            let mut anchor = slug(Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
            {
        let mut n = Arc::new(GoCell::new(Some({ let __map = { let __map_holder = seen.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*anchor.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) })));;
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
            { let __map_holder = seen.clone(); let __key = ({ let __v = (*anchor.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); };
            { let new_val = Arc::new(GoCell::new(Some(format!("{}-{}", format!("{}", { let __v = (*anchor.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))))); let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *anchor.lock().unwrap() = __moved_val; };;
        } else {
            { let __map_key = ({ let __v = (*anchor.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(1))); (*seen.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };;
        }
    };
            { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*d.lock().unwrap().as_ref().unwrap()).headings.clone(); let __append_value = Heading {
                level: Arc::new(GoCell::new(Some({ let __arg_holder = level.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                text: Arc::new(GoCell::new(Some({ let __arg_holder = text.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                anchor: Arc::new(GoCell::new(Some({ let __arg_holder = anchor.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                line: Arc::new(GoCell::new(Some({ let __selector_holder = (*d.lock().unwrap().as_ref().unwrap()).lines.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))),
                ..Default::default()
            }; let mut __appended: Vec<Heading> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *(*d.lock().unwrap().as_ref().unwrap()).headings.lock().unwrap() = __slice_header; };;
        }
    }
        { let __range_holder = { let __recv = { let __global_ptr = (*linkRE.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.find_all_string_submatch(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(-1)))); __result }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for m in __range_values.iter() {
        { let __map_key = m[(2) as usize].clone(); let __map_value = { let __slice = { let __map_holder = (*d.lock().unwrap().as_ref().unwrap()).links.clone(); let __lookup_key = &m[(2) as usize].clone(); let __map_guard = __map_holder.lock().unwrap(); __map_guard.as_ref().and_then(|__map| __map.get(__lookup_key).cloned()).unwrap_or_else(|| Arc::new(GoCell::new(None))) }; let __append_value = { let __selector_holder = (*d.lock().unwrap().as_ref().unwrap()).lines.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let mut __appended = (*__slice.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }; (*(*d.lock().unwrap().as_ref().unwrap()).links.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } }
        let mut words = strings::fields_func({ let __recv = { let __global_ptr = (*linkRE.lock().unwrap().as_ref().unwrap()).clone(); __global_ptr }; let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.replace_all_string(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("$1".to_string())))); __result }, Arc::new(GoCell::new(Some(Arc::new(move |r: Arc<GoCell<Option<i32>>>| -> bool {
        !unicode::is_letter(Arc::new(GoCell::new(Some({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))) && { let __tmp_x = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = ('\'' as i32); __tmp_x != __tmp_y }
    }) as Arc<dyn Fn(Arc<GoCell<Option<i32>>>) -> bool + Send + Sync>))));
        let mut words = { let __slice_header = GoSliceHeader::go_slice_header(&words); Arc::new(GoCell::new(__slice_header)) };
        { let __range_holder = words.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for mut w in __range_values.iter().cloned() {
        { let new_val = (*strings::to_lower(strings::trim(Arc::new(GoCell::new(Some(w.clone()))), Arc::new(GoCell::new(Some("'".to_string()))))).lock().unwrap().as_ref().unwrap()).clone(); w = new_val; };
        if { let __tmp_x = (w.len() as i64); let __tmp_y = 3; __tmp_x > __tmp_y } {
        { let __map_holder = (*d.lock().unwrap().as_ref().unwrap()).words.clone(); let __key = w.clone(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    }
    } }
    }
    return d.clone();
}

fn main() {
    go_install_panic_exit();
    ::bufio::__go_init_all();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::regexp::__go_init_all();
    ::regexp_syntax::__go_init_all();
    ::sort::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    let mut sc = bufio::new_scanner(Arc::new(GoCell::new(Some({ let __arg_value = Box::new((*os::Stdin().lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn io::r#mod::Reader + Send + Sync>; __arg_value }))));
    let mut d = parse(sc.clone());
    print!("{} lines, {} headings, {} code blocks\n", format!("{}", (*{ let __field = (*d.lock().unwrap().as_ref().unwrap()).lines.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", ({ let __len = ({ let __len_target = { let __field = (*d.lock().unwrap().as_ref().unwrap()).headings.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", (*{ let __field = (*d.lock().unwrap().as_ref().unwrap()).code.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut min = Arc::new(GoCell::new(Some(7i64)));
    { let __range_holder = (*d.lock().unwrap().as_ref().unwrap()).headings.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for h in __range_values.iter() {
        let h = &h.__go_value_clone();
        if { let __tmp_x = (*h.level.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*min.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x < __tmp_y } {
        { let new_val = { let __selector_holder = h.level.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *min.lock().unwrap() = Some(new_val); };
    }
    } }
    { let __range_holder = (*d.lock().unwrap().as_ref().unwrap()).headings.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for h in __range_values.iter() {
        let h = &h.__go_value_clone();
        print!("{}- [{}](#{}) (line {})\n", format!("{}", (*strings::repeat(Arc::new(GoCell::new(Some("  ".to_string()))), Arc::new(GoCell::new(Some({ let __tmp_x = (*h.level.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*min.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*h.text.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*h.anchor.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*h.line.lock().unwrap().as_ref().unwrap())));
    } }
    type kv = AnonymousStruct1;
    let mut links: Arc<GoCell<Option<Vec<kv>>>> = Arc::new(GoCell::new(None));
    for (k, __range_copy_v) in { let __range_holder = (*d.lock().unwrap().as_ref().unwrap()).links.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let mut v = Arc::new(GoCell::new(__range_copy_v.lock().unwrap().clone()));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = links.clone(); let __append_value = kv { k: Arc::new(GoCell::new(Some(k.clone()))), v: { let __slice_header = GoSliceHeader::go_slice_header(&v); Arc::new(GoCell::new(__slice_header)) }, ..Default::default() }; let mut __appended: Vec<kv> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *links.lock().unwrap() = __slice_header; };
    }
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*links.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        let mut j = { let __owned = i.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    while {
        let __go_cond_0 = { let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y };
        if __go_cond_0 {
            let __go_cond_1 = {
                let __tmp_x = { let __selector_holder = { let __seq = { let __seq_holder = links.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.k.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
                let __tmp_y = { let __selector_holder = { let __seq = { let __seq_holder = links.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }.k.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
                __tmp_x < __tmp_y
            };
            __go_cond_1
        } else {
            false
        }
    } {
        {
            let __go_lhs_sequence_0 = links.clone();
            let __go_lhs_index_0 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __go_lhs_sequence_1 = links.clone();
            let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = links.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }.__go_value_clone();
            let __tmp_1 = { let __seq = { let __seq_holder = links.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.__go_value_clone();
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() - 1); }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    { let __range_holder = links.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for l in __range_values.iter() {
        let l = &l.__go_value_clone();
        print!("link {} lines {}\n", format!("{:<28}", (*l.k.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", { let __slice_field = l.v.clone(); if __slice_field.lock().unwrap().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*l.v.lock().unwrap().as_ref().unwrap()).clone())) } }));
    } }
    type wc = AnonymousStruct2;
    let mut top: Arc<GoCell<Option<Vec<wc>>>> = Arc::new(GoCell::new(None));
    for (w, n) in { let __range_holder = (*d.lock().unwrap().as_ref().unwrap()).words.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_map = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); __range_map } {
        let n = Arc::new(GoCell::new(Some(n.lock().unwrap().as_ref().unwrap().clone())));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = top.clone(); let __append_value = wc { w: Arc::new(GoCell::new(Some(w.clone()))), n: Arc::new(GoCell::new(Some(n.lock().unwrap().as_ref().unwrap().clone()))), ..Default::default() }; let mut __appended: Vec<wc> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Arc::new(GoCell::new(Some(__appended))) })); *top.lock().unwrap() = __slice_header; };
    }
    let mut less = Arc::new(GoCell::new(Some(Arc::new(move |a: wc, b: wc| -> bool {
        if { let __tmp_x = (*a.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*b.n.lock().unwrap().as_ref().unwrap()); __tmp_x != __tmp_y } {
        return { let __tmp_x = (*a.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*b.n.lock().unwrap().as_ref().unwrap()); __tmp_x > __tmp_y };
    }
        return { let __tmp_x = { let __selector_holder = a.w.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = { let __selector_holder = b.w.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x < __tmp_y };
    }) as Arc<dyn Fn(wc, wc) -> bool + Send + Sync>)));
    for __range_index in 0..(({ let __range_holder = top.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        let mut j = Arc::new(GoCell::new(Some({ let __tmp_x = i; let __tmp_y = 1; __tmp_x + __tmp_y })));
    while { let __tmp_x = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*top.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        if {
            let __f: Arc<dyn Fn(wc, wc) -> bool + Send + Sync> = less.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                { let __seq = { let __seq_holder = top.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.__go_value_clone(),
                { let __seq = { let __seq_holder = top.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.__go_value_clone()
            )
        } {
        {
            let __go_lhs_sequence_0 = top.clone();
            let __go_lhs_index_0 = (i) as usize;
            let __go_lhs_sequence_1 = top.clone();
            let __go_lhs_index_1 = ({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __tmp_0 = { let __seq = { let __seq_holder = top.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.__go_value_clone();
            let __tmp_1 = { let __seq = { let __seq_holder = top.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(i) as usize].clone() }.__go_value_clone();
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }
        { let mut guard = j.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    }
    if { let __tmp_x = (({ let __len = (*top.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 5; __tmp_x > __tmp_y } {
        { let __slice_header = GoSliceHeader::go_slice_header(&(Arc::new(GoCell::new(Some({
            let __seq_holder = top.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (5) as usize;
            let __max = __source_cap;
            __seq.reslice3(__low, __high, __max)
        }))))); *top.lock().unwrap() = __slice_header; };
    }
    { let __range_holder = top.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, t) in __range_values.iter().enumerate() {
        let i = __range_index as i64;
        let t = &t.__go_value_clone();
        print!("{}. {} x{}\n", format!("{}", { let __tmp_x = i; let __tmp_y = 1; __tmp_x + __tmp_y }), format!("{}", (*t.w.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*t.n.lock().unwrap().as_ref().unwrap())));
    } }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub k: Arc<GoCell<Option<String>>>,
    pub v: Arc<GoCell<Option<Vec<i64>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.k.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            k: __go_clone_0_0,
            v: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            k: __go_default_0_0,
            v: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.k.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.v));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub w: Arc<GoCell<Option<String>>>,
    pub n: Arc<GoCell<Option<i64>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.w.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            w: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            w: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.w.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for Heading {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for Doc {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
