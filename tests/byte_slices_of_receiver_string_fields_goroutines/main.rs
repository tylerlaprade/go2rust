#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;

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
pub struct config {
    pub tag: Arc<GoCell<Option<String>>>,
}

impl config {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.tag.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            tag: __go_clone_0_0,
        }
    }
}


impl Default for config {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            tag: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for config {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.tag.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct prefixWriter {
    pub writer: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>,
    pub prefix: Arc<GoCell<Option<String>>>,
    pub cfg: Arc<GoCell<Option<config>>>,
    pub lines: Arc<GoCell<Option<i64>>>,
}

impl prefixWriter {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.writer.clone();
        let __go_clone_1_0 = { let __guard = self.prefix.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.cfg.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_3_0 = { let __guard = self.lines.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            writer: __go_clone_0_0,
            prefix: __go_clone_1_0,
            cfg: __go_clone_2_0,
            lines: __go_clone_3_0,
        }
    }
}


impl Default for prefixWriter {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(config::default())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            writer: __go_default_0_0,
            prefix: __go_default_1_0,
            cfg: __go_default_2_0,
            lines: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for prefixWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.writer.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.prefix.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.cfg.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.lines.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


impl prefixWriter {
    pub fn write(&mut self, b: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let mut b = Arc::new(GoCell::new((*b.lock().unwrap()).clone()));
        { let __target = self.lines.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let mut __recv = (*self.writer.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.write({ let __append_target = Arc::new(GoCell::new(Some({ let __selector_holder = self.prefix.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.as_bytes().to_go_slice()))).clone(); let __append_values: Vec<_> = { let __slice_holder = b.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) }); __result };
    }

    pub fn widths(&self) -> (i64, i64, i64) {
        (
            { let __arg_value = ({ let __len = (*Arc::new(GoCell::new(Some({ let __selector_holder = self.prefix.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.as_bytes().to_go_slice()))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value },
            { let __arg_value = ({ let __len = (*Arc::new(GoCell::new(Some({ let __selector_holder = self.prefix.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.chars().map(|c| c as i32).collect::<Vec<_>>()))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value },
            { let __arg_value = ({ let __len = (*Arc::new(GoCell::new(Some({ let __selector_holder = (*self.cfg.lock().unwrap().as_ref().unwrap()).tag.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.as_bytes().to_go_slice()))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64; __arg_value }
        )
    }

    pub fn tagged(&self) -> Arc<GoCell<Option<String>>> {
        let mut b = Arc::new(GoCell::new(Some({ let __selector_holder = (*self.cfg.lock().unwrap().as_ref().unwrap()).tag.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.as_bytes().to_go_slice())));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = b.clone(); let __append_value = (':' as u8) as u8; let mut __appended: Vec<u8> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *b.lock().unwrap() = __slice_header; };
        let mut r = Arc::new(GoCell::new(Some({ let __selector_holder = self.prefix.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }.chars().map(|c| c as i32).collect::<Vec<_>>())));
        return Arc::new(GoCell::new(Some(format!("{}{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((b.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap()), (*Arc::new(GoCell::new(Some({ let __code = ({ let __seq = { let __seq_holder = r.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }) as i64; u32::try_from(__code).ok().and_then(char::from_u32).unwrap_or('\u{fffd}').to_string() }))).lock().unwrap().as_ref().unwrap())))));
    }
}

#[derive(Clone)]
pub struct prefixWriterPtr(pub Arc<GoCell<Option<prefixWriter>>>);

impl std::fmt::Display for prefixWriterPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl io::r#mod::Writer for prefixWriterPtr {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let __recv_ptr: *mut prefixWriter = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut prefixWriter };
        let __recv = unsafe { &mut *__recv_ptr };
        prefixWriter::write(__recv, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<prefixWriterPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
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

    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    let mut sb: Arc<GoCell<Option<strings::builder::Builder>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut pw = {
        let __owner = Arc::new(GoCell::new(Some(prefixWriter { writer: Arc::new(GoCell::new(Some(Box::new(strings::builder::BuilderPtr(sb.clone().clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))), prefix: Arc::new(GoCell::new(Some("\u{bb} ".to_string()))), cfg: Arc::new(GoCell::new(Some(config { tag: Arc::new(GoCell::new(Some("log".to_string()))), ..Default::default() }))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().writer.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __s = format!("{}\n", format!("{}", "hello".to_string())); let __recv = pw.clone(); let __recv_ptr: *mut prefixWriter = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut prefixWriter }; unsafe { &mut *__recv_ptr }.write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    { let __s = format!("n={}\n", 3); let __recv = pw.clone(); let __recv_ptr: *mut prefixWriter = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut prefixWriter }; unsafe { &mut *__recv_ptr }.write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    io::write_string(Arc::new(GoCell::new(Some(Box::new(prefixWriterPtr(pw.clone())) as Box<dyn io::r#mod::Writer + Send + Sync>))), Arc::new(GoCell::new(Some("raw\n".to_string()))));
    print!("{}", format!("{}", (*{ let __recv = sb.clone(); let __recv_ptr: *const strings::builder::Builder = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const strings::builder::Builder }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*{ let __field = (*pw.lock().unwrap().as_ref().unwrap()).lines.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let (mut __go_mv_1_0, mut __go_mv_1_1, mut __go_mv_1_2) = { let __recv = pw.clone(); let __recv_ptr: *const prefixWriter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const prefixWriter }; let __result = unsafe { &*__recv_ptr }.widths(); __result };
    println!("{} {} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1), format!("{}", __go_mv_1_2));
    println!("{}", format!("{}", (*{ let __recv = pw.clone(); let __recv_ptr: *const prefixWriter = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const prefixWriter }; let __result = unsafe { &*__recv_ptr }.tagged(); __result }.lock().unwrap().as_ref().unwrap())));
}

impl GoValueClone for config {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for prefixWriter {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
