#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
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

#[derive(Debug, Clone)]
pub struct Path {
    pub dir: Arc<GoCell<Option<String>>>,
    pub file: Arc<GoCell<Option<String>>>,
}

impl Path {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.dir.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.file.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            dir: __go_clone_0_0,
            file: __go_clone_0_1,
        }
    }
}


impl Default for Path {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            dir: __go_default_0_0,
            file: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.dir.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.file.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl Path {
    pub fn ext(&self) -> Arc<GoCell<Option<String>>> {
        let mut full = Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", (*self.dir.clone().lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", "/".to_string()));
            __s.push_str(&format!("{}", (*self.file.clone().lock().unwrap().as_ref().unwrap())));
            __s
        })));
        {
        let mut i = strings::last_index_byte(Arc::new(GoCell::new(Some({ let __arg_holder = full.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some(('.' as u8) as u8))));;
        if { let __tmp_x = i; let __tmp_y = 0; __tmp_x >= __tmp_y } {
            return Arc::new(GoCell::new(Some({ let __s = &(({
                let mut __s = String::new();
                __s.push_str(&format!("{}", (*self.dir.clone().lock().unwrap().as_ref().unwrap())));
                __s.push_str(&format!("{}", "/".to_string()));
                __s.push_str(&format!("{}", (*self.file.clone().lock().unwrap().as_ref().unwrap())));
                __s
            })); let __low = (i) as usize; __s[__low..].to_string() })));;
        }
    }
        Arc::new(GoCell::new(Some("".to_string())))
    }
}

pub fn checksum(parts: Arc<GoCell<Option<Vec<String>>>>) -> i64 {
    let mut parts = Arc::new(GoCell::new((*parts.lock().unwrap()).clone()));
    let mut sum = Arc::new(GoCell::new(Some(0i64)));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*strings::join(parts.clone(), Arc::new(GoCell::new(Some("".to_string())))).lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); __tmp_x < __tmp_y } {
        { let __rhs = (*Arc::new(GoCell::new(Some({ let __s = &(({ let __go_rhs_1 = strings::join(Arc::new(GoCell::new(Some({
            let __seq_holder = parts.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = (1) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))), Arc::new(GoCell::new(Some("".to_string())))); let __go_binary_value = format!("{}{}", { let __seq = { let __seq_holder = parts.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }); __go_binary_value })); __s.as_bytes()[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize] } as i64))).lock().unwrap().as_ref().unwrap()); let mut guard = sum.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return { let __v = (*sum.lock().unwrap().as_ref().unwrap()).clone(); __v };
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

    let (mut a, mut b) = (Arc::new(GoCell::new(Some("ab".to_string()))), Arc::new(GoCell::new(Some("cd".to_string()))));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v })).len(); __len }) as i64); __tmp_x < __tmp_y } {
        print!("{}{}", format!("{}", { let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }))); __s.as_bytes()[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize] }), format!("{}", " ".to_string()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    println!();
    println!("{} {} {} {} {}", format!("{}", ({ let __len = (format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v })).len(); __len })), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }))); let __low = (1) as usize; let __high = (3) as usize; __s[__low..__high].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, "!".to_string()))); __s.as_bytes()[(2) as usize] }), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((format!("{}{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }))); let __high = (1) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &(({
        let mut __s = String::new();
        __s.push_str(&format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s.push_str(&format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s.push_str(&format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __s
    })); let __low = (3) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())));
    let mut s = Arc::new(GoCell::new(Some(format!("{}{}", (*Arc::new(GoCell::new(Some({ let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }))); let __high = (2) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap()), (*Arc::new(GoCell::new(Some({ let __s = &((format!("{}{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }))); let __low = (2) as usize; __s[__low..].to_string() }))).lock().unwrap().as_ref().unwrap())))));
    println!("{} {} {}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*Arc::new(GoCell::new(Some(({ let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }))); __s.as_bytes()[(3) as usize] } as char).to_string()))).lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __tmp_x = { let __s = &((format!("{}{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }))); __s.as_bytes()[(0) as usize] };
        let __tmp_y = ('a' as u8) as u8;
        __tmp_x == __tmp_y
    }));
    let mut p = Arc::new(GoCell::new(Some(Path { dir: Arc::new(GoCell::new(Some("src".to_string()))), file: Arc::new(GoCell::new(Some("main.go".to_string()))), ..Default::default() })));
    println!("{} {}", format!("{}", (*{ let __recv = p.clone(); let __recv_ptr: *const Path = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Path }; let __result = unsafe { &*__recv_ptr }.ext(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = (*{
        let __recv = Path { dir: Arc::new(GoCell::new(Some("x".to_string()))), file: Arc::new(GoCell::new(Some("README".to_string()))), ..Default::default() };
        let __result = __recv.ext();
        __result
    }.lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "".to_string(); __tmp_x == __tmp_y }));
    println!("{}", format!("{}", checksum(Arc::new(GoCell::new(Some(vec!["go".to_string(), "to".to_string(), "rust".to_string()]))))));
    let mut words = Arc::new(GoCell::new(Some(vec!["alpha".to_string(), "beta".to_string()])));
    let mut initials = Arc::new(GoCell::new(Some("".to_string())));
    { let __range_holder = words.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter() {
        { let __rhs = ({ let __s = Arc::new(GoCell::new(Some(({ let __s = &((format!("{}{}", w, "?".to_string()))); __s.as_bytes()[(0) as usize] } as char).to_string()))); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }).to_string(); (*initials.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    } }
    println!("{} {}", format!("{}", { let __v = (*initials.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((format!("{}{}", { let __seq = { let __seq_holder = words.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, { let __seq = { let __seq_holder = words.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }))); let __low = (4) as usize; let __high = (6) as usize; __s[__low..__high].to_string() }))).lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for Path {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
