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

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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

struct WaitGroup {
    count: std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>,
}

impl WaitGroup {
    fn new() -> Self {
        WaitGroup {
            count: std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new())),
        }
    }

    fn add(&self, n: i64) {
        let (lock, _) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count += n;
    }

    fn done(&self) {
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count -= 1;
        if *count <= 0 {
            cvar.notify_all();
        }
    }

    fn wait(&self) {
        go_cell_check_none_held("a sync.WaitGroup");
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        while *count > 0 {
            count = cvar.wait(count).unwrap();
        }
    }
}

impl Clone for WaitGroup {
    fn clone(&self) -> Self {
        WaitGroup {
            count: self.count.clone(),
        }
    }
}

impl Default for WaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WaitGroup")
    }
}

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub(crate) const WAITING: i64 = 20000;
pub(crate) const MOST_MEMORY_K_B: i64 = 4 << 20;
pub(crate) const MOST_TIME: i64 = time::MINUTE;


pub fn deep(n: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut pad: Arc<GoCell<Option<[i64; 64]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 64, _>(|_| 0))));
    { let __idx = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 64; __tmp_x % __tmp_y }) as usize; let __rhs = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*pad.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    return {
        let __tmp_x = deep(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))));
        let __tmp_y = { let __seq = { let __seq_holder = pad.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = ({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }); let __tmp_y = 64; __tmp_x % __tmp_y }) as usize].clone() };
        __tmp_x + __tmp_y
    };
}

pub fn crash() {
    let mut started = WaitGroup::new();
    for _ in 0..((20000) as i64) {
        started.add(1);
        let started_thread = started.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        started_thread.done();;
        {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    started.wait();
    println!("{} {}", format!("{}", WAITING), format!("{}", "goroutines wait".to_string()));
    std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        deep(Arc::new(GoCell::new(Some(0))));
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    {
    loop {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    unreachable!();
    }
}

pub fn memory_k_b(pid: Arc<GoCell<Option<i64>>>) -> i64 {
    if false {
        let (mut status, _) = os::read_file({
            let mut __s = String::new();
            __s.push_str(&format!("{}", "/proc/".to_string()));
            __s.push_str(&format!("{}", (*strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_holder = pid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap())));
            __s.push_str(&format!("{}", "/status".to_string()));
            __s
        });
        let mut status = { let __slice_header = GoSliceHeader::go_slice_header(&status); Arc::new(GoCell::new(__slice_header)) };
        let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        let mut __rf_result_1_0: Arc<GoCell<Option<[i64; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_done_1_closure_clone = __rf_done_1.clone(); let __rf_result_1_0_closure_clone = __rf_result_1_0.clone(); { let __f_holder = strings::lines(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((status.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut __rf_done_1_closure_clone = __rf_done_1_closure_clone.clone();
        let mut line = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        {
        let (mut kb, mut found) = strings::cut_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("VmRSS:".to_string()))));;
        if found {
            let (mut n, _) = strconv::atoi(Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = strings::fields(Arc::new(GoCell::new(Some({ let __arg_holder = kb.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }))));;
            {
    { let __idx = (0) as usize; let __rhs = n; (*__rf_result_1_0_closure_clone.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let new_val = true; *__rf_done_1_closure_clone.lock().unwrap() = Some(new_val); };
    return false;
};
        }
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))) };
        if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return { let __seq = { let __seq_holder = __rf_result_1_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
    }
        return 0;
    }
    let (mut out, _) = {
        let __recv = exec::command("ps".to_string(), ("-o".to_string(), "rss=".to_string(), "-p".to_string(), strconv::itoa(Arc::new(GoCell::new(Some({ let __arg_holder = pid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).output();
        __result
    };
    let mut out = { let __slice_header = GoSliceHeader::go_slice_header(&out); Arc::new(GoCell::new(__slice_header)) };
    let (mut n, _) = strconv::atoi(strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((out.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))));
    n
}

pub fn watch(pid: Arc<GoCell<Option<i64>>>, ended: GoChannel<AnonymousStruct1>) -> Arc<GoCell<Option<String>>> {
    let mut start = time::now();
    loop {
        {
    let __go_select_channel_0 = ended.clone();
    let __go_select_channel_1 = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((50 as i64 * time::MILLISECOND) as i64)))))))).clone();
    loop {
        if let Some(_) = __go_select_channel_0.try_recv_select() {
            return Arc::new(GoCell::new(Some("".to_string())));
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
        {
        let mut kb = memory_k_b(Arc::new(GoCell::new(Some({ let __arg_holder = pid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
        if { let __tmp_x = kb; let __tmp_y = 4194304; __tmp_x > __tmp_y } {
            syscall::kill({ let __arg_holder = pid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, syscall::S_I_G_K_I_L_L);;
            return Arc::new(GoCell::new(Some("stopped for using too much memory".to_string())));;
        }
    }
        if {
            let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
            let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(MOST_TIME as i64))));
            __tmp_x > __tmp_y
        } {
        syscall::kill({ let __arg_holder = pid.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, syscall::S_I_G_K_I_L_L);
        return Arc::new(GoCell::new(Some("stopped for taking too long".to_string())));
    }
    }
}

pub fn system() -> Arc<GoCell<Option<String>>> {
    let (mut release, _) = {
        let __recv = exec::command("uname".to_string(), ("-sr".to_string(),));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).output();
        __result
    };
    let mut release = { let __slice_header = GoSliceHeader::go_slice_header(&release); Arc::new(GoCell::new(__slice_header)) };
    let (mut limit, _) = os::read_file("/proc/sys/vm/max_map_count".to_string());
    let mut limit = { let __slice_header = GoSliceHeader::go_slice_header(&limit); Arc::new(GoCell::new(__slice_header)) };
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((release.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", ", vm.max_map_count ".to_string()));
        __s.push_str(&format!("{}", (*strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((limit.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value })))).lock().unwrap().as_ref().unwrap())));
        __s
    })));
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    if { let __tmp_x = (*os::getenv("CI".to_string()).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "".to_string(); __tmp_x == __tmp_y } {
        println!("{} {} {}", format!("{}", "This starts".to_string()), format!("{}", WAITING), format!("{}", "goroutines, so it runs only on GitHub, where CI is set.".to_string()));
        os::exit(1);
    }
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        crash();
    }
    let mut out: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));let mut errs: Arc<GoCell<Option<bytes::buffer::Buffer>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut cmd = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, ("crash".to_string(),));
    {
        let __tmp_0 = out.clone();
        let __tmp_1 = errs.clone();
        *(*cmd.lock().unwrap().as_ref().unwrap()).stdout.lock().unwrap() = __tmp_0.lock().unwrap().take();
        *(*cmd.lock().unwrap().as_ref().unwrap()).stderr.lock().unwrap() = __tmp_1.lock().unwrap().take();
    };
    {
        let mut err = { let __recv = cmd.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.start(); __result };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });;
        }
    }
    let (mut ended, mut said) = (GoChannel::<AnonymousStruct1>::new(), GoChannel::<String>::new());
    let cmd_thread = cmd.clone(); let ended_thread = ended.clone(); let said_thread = said.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &said_thread; let __send_value = (*watch(Arc::new(GoCell::new(Some({ let __selector_holder = (*{ let __base = (*cmd_thread.lock().unwrap().as_ref().unwrap()).process.clone(); __base }.lock().unwrap().as_ref().unwrap()).pid.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ended_thread.clone()).lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut err = { let __recv = cmd.clone(); let __recv_ptr: *mut exec_Cmd = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_Cmd }; let __result = unsafe { &mut *__recv_ptr }.wait(); __result };
    ended.close();
    print!("{}", format!("{}", (*{ let __recv = out.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())));
    {
        let mut stopped = Arc::new(GoCell::new(Some(said.recv().unwrap_or_default())));;
        if { let __tmp_x = ({ let __v = (*stopped.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "".to_string(); __tmp_x != __tmp_y } {
            println!("{}", format!("{}", { let __v = (*stopped.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
        }
    }
    let mut report = { let __recv = errs.clone(); let __recv_ptr: *const bytes::buffer::Buffer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const bytes::buffer::Buffer }; let __result = unsafe { &*__recv_ptr }.string(); __result };
    {
        let (mut exit, mut ok) = errors::as_type::<exec_ExitError>({ let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });;
        if !ok || { let __tmp_x = { let __recv = exit.clone(); let __recv_ptr: *mut exec_ExitError = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut exec_ExitError }; let __result = unsafe { &mut *__recv_ptr }.exit_code(); __result }; let __tmp_y = 2; __tmp_x != __tmp_y } || !strings::contains(Arc::new(GoCell::new(Some({ let __arg_holder = report.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("fatal error: stack overflow".to_string())))) {
            println!("{} {}", format!("{}", "no stack overflow reported on".to_string()), format!("{}", (*system().lock().unwrap().as_ref().unwrap())));;
        }
    }
    println!("{}", format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut __rf_done_2: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    { let __f_holder = strings::lines(Arc::new(GoCell::new(Some({ let __arg_holder = report.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_2_0: Arc<GoCell<Option<String>>>| -> bool {
        let mut line = { let __owned = __rf_param_2_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        if strings::has_prefix(Arc::new(GoCell::new(Some({ let __arg_holder = line.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), Arc::new(GoCell::new(Some("fatal error:".to_string())))) {
        print!("{}", format!("{}", { let __v = (*line.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> bool + Send + Sync>)))) };
    if { let __v = (*__rf_done_2.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
