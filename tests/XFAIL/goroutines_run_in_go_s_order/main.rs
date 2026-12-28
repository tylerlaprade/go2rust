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
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;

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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
    } else if let Some(v) = value.downcast_ref::<String>() {
        v.clone()
    } else if let Some(v) = value.downcast_ref::<&str>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<bool>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<isize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<usize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
        if __text == GO_UNPRINTABLE_PANIC_VALUE {
            return format_any(&**__inner);
        }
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

struct GoMutex {
    inner: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
    is_nil: bool,
}

struct GoMutexGuard {
    mutex: GoMutex,
    active: bool,
}

impl GoMutex {
    fn new() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    fn nil() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: true,
        }
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn lock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        go_cell_check_none_held("a sync.Mutex");
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        while *locked {
            locked = ready.wait(locked).unwrap();
        }
        *locked = true;
    }

    fn unlock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        if !*locked {
            panic!("sync.Mutex: unlock of unlocked mutex");
        }
        *locked = false;
        ready.notify_one();
    }

    fn guard(&self) -> GoMutexGuard {
        self.lock();
        GoMutexGuard {
            mutex: self.clone(),
            active: true,
        }
    }
}

impl Drop for GoMutexGuard {
    fn drop(&mut self) {
        if self.active {
            self.mutex.unlock();
            self.active = false;
        }
    }
}

impl Default for GoMutex {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for GoMutex {
    fn clone(&self) -> Self {
        GoMutex {
            inner: self.inner.clone(),
            is_nil: self.is_nil,
        }
    }
}

impl std::fmt::Debug for GoMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Mutex")
    }
}

// A readers-writer lock: any number of readers, or one writer. A clone is
// the same lock, as a *sync.RWMutex is. As in Go, a writer waiting for the
// lock holds off readers that come after it, and the readers that were
// waiting when a writer unlocks are admitted before the next writer.
#[derive(Clone, Debug, Default)]
pub struct GoRWMutex {
    inner: std::sync::Arc<(std::sync::Mutex<GoRWMutexState>, std::sync::Condvar)>,
}

#[derive(Debug, Default)]
pub struct GoRWMutexState {
    writer: bool,
    readers: usize,
    waiting_writers: usize,
    // A reader that has to wait takes a ticket. A writer's unlock admits
    // every ticket issued so far, and the next writer waits until the
    // admitted readers have taken the lock.
    waiting_readers: usize,
    next_ticket: u64,
    admit_below: u64,
    admitted_waiting: usize,
}

impl GoRWMutex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        held.waiting_writers += 1;
        while held.writer || held.readers > 0 || held.admitted_waiting > 0 {
            held = ready.wait(held).unwrap();
        }
        held.waiting_writers -= 1;
        held.writer = true;
    }

    pub fn unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer {
            panic!("sync: Unlock of unlocked RWMutex");
        }
        held.writer = false;
        held.admit_below = held.next_ticket;
        held.admitted_waiting = held.waiting_readers;
        ready.notify_all();
    }

    pub fn r_lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer && held.waiting_writers == 0 {
            held.readers += 1;
            return;
        }
        let ticket = held.next_ticket;
        held.next_ticket += 1;
        held.waiting_readers += 1;
        while held.writer || (held.waiting_writers > 0 && ticket >= held.admit_below) {
            held = ready.wait(held).unwrap();
        }
        held.waiting_readers -= 1;
        if ticket < held.admit_below {
            held.admitted_waiting -= 1;
        }
        held.readers += 1;
    }

    pub fn r_unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if held.readers == 0 {
            panic!("sync: RUnlock of unlocked RWMutex");
        }
        held.readers -= 1;
        if held.readers == 0 {
            ready.notify_all();
        }
    }
}

impl std::fmt::Display for GoRWMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RWMutex")
    }
}

// A Locker a sync.Cond waits with.
trait GoCondLocker: Send + Sync {
    fn go_lock(&self);
    fn go_unlock(&self);
}

#[derive(Clone)]
struct GoCondLockerHandle(std::sync::Arc<dyn GoCondLocker>);

impl GoCondLockerHandle {
    fn lock(&self) {
        self.0.go_lock();
    }

    fn unlock(&self) {
        self.0.go_unlock();
    }
}

#[derive(Clone)]
struct GoCond {
    pub l: GoCondLockerHandle,
    // Tickets issued and tickets admitted.
    inner: std::sync::Arc<(std::sync::Mutex<(u64, u64)>, std::sync::Condvar)>,
    is_nil: bool,
}

impl GoCond {
    // A zero sync.Cond, which has no Locker yet.
    fn new() -> Self {
        GoCond::with_locker(GoCondNoLocker)
    }

    fn with_locker<L: GoCondLocker + 'static>(__locker: L) -> Self {
        GoCond {
            l: GoCondLockerHandle(std::sync::Arc::new(__locker)),
            inner: std::sync::Arc::new((std::sync::Mutex::new((0, 0)), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    // A nil *sync.Cond.
    fn nil() -> Self {
        GoCond { is_nil: true, ..GoCond::new() }
    }

    fn go_is_nil(&self) -> bool {
        self.is_nil
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn go_ptr_key(&self) -> usize {
        if self.is_nil { 0 } else { std::sync::Arc::as_ptr(&self.inner) as *const () as usize }
    }

    fn check_nil(&self) {
        if self.is_nil {
            panic!("runtime error: invalid memory address or nil pointer dereference");
        }
    }

    fn wait(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let __ticket = {
            let mut __tickets = __state.lock().unwrap();
            __tickets.0 += 1;
            __tickets.0 - 1
        };
        self.l.unlock();
        go_cell_check_none_held("a sync.Cond");
        {
            let mut __tickets = __state.lock().unwrap();
            while __tickets.1 <= __ticket {
                __tickets = __ready.wait(__tickets).unwrap();
            }
        }
        self.l.lock();
    }

    fn signal(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        if __tickets.1 < __tickets.0 {
            __tickets.1 += 1;
        }
        __ready.notify_all();
    }

    fn broadcast(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        __tickets.1 = __tickets.0;
        __ready.notify_all();
    }
}

// A zero sync.Cond has no Locker: Wait on it panics, as on Go's nil L.
struct GoCondNoLocker;

impl GoCondLocker for GoCondNoLocker {
    fn go_lock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }

    fn go_unlock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }
}

impl Default for GoCond {
    fn default() -> Self {
        GoCond::new()
    }
}

impl std::fmt::Debug for GoCond {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Cond")
    }
}

impl GoCondLocker for GoMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
}

impl GoCondLocker for GoRWMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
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

static __GO_OS_ARGS: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(Some(std::env::args().collect::<Vec<String>>()))));

fn go_os_args() -> std::sync::Arc<GoCell<Option<Vec<String>>>> {
    __GO_OS_ARGS.clone()
}

pub(crate) const MOST_RUNS: i64 = 60;
pub(crate) const STARVED_RUNS: i64 = 5;


pub(crate) static out_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static cases: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<AnonymousStruct1>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *out_1.lock().unwrap() = Some(Vec::nil());
    *cases.lock().unwrap() = Some(Vec::nil());
    {
        let mut __go_slice = Vec::<AnonymousStruct1>::with_capacity(11);
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("start".to_string()))),
            usual: Arc::new(GoCell::new(Some("4 0-3".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((5) as i64) {
        let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("start-1000".to_string()))),
            usual: Arc::new(GoCell::new(Some("999 773-832 0 833-892 1 893-900 902-953 2 954-998 3-17 130 18-77 131 78-127 256 128 129 132-138 260 139-198 261 199-255 385 257 258 262 259 263-321 391 322-381 392 382-384 514 386-390 393-443 521 444-503 522 504-513 643 515-520 523-565 651 566-625 652 626-642 772 644-650 653-771 901".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((1000) as i64) {
        let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("start-slowly".to_string()))),
            usual: Arc::new(GoCell::new(Some("3 0-2".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((4) as i64) {
        let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
        let mut start = time::now();
    while {
        let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(((3 as i64 * time::MILLISECOND) as i64 / 2 as i64) as i64))));
        __tmp_x < __tmp_y
    } {
    }
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("yield-and-start".to_string()))),
            usual: Arc::new(GoCell::new(Some("a2 c2 1 a0 c0 1 a1 c1 1 c2 0 c0 0 c1 0 main b2 b0 b1".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((3) as i64) {
        let i_closure_clone = i.clone(); let w_closure_clone = w.clone(); w_closure_clone.go(
            Arc::new(GoCell::new(Some({ let w_closure_clone_closure_clone = w_closure_clone.clone(); Arc::new(move || {
        say(Arc::new(GoCell::new(Some(vec![Box::new("a".to_string()) as Box<dyn Any + Send + Sync>, Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
        for j in 0..((2) as i64) {
        let i_closure_clone_closure_clone = i_closure_clone.clone(); let j_closure_clone = j.clone(); w_closure_clone_closure_clone.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        say(Arc::new(GoCell::new(Some(vec![Box::new("c".to_string()) as Box<dyn Any + Send + Sync>, Box::new(i_closure_clone_closure_clone) as Box<dyn Any + Send + Sync>, Box::new(j_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        runtime::gosched();
        say(Arc::new(GoCell::new(Some(vec![Box::new("b".to_string()) as Box<dyn Any + Send + Sync>, Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
        );
    }
        runtime::gosched();
        say(Arc::new(GoCell::new(Some(vec![Box::new("main".to_string()) as Box<dyn Any + Send + Sync>]))));
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("yield-200".to_string()))),
            usual: Arc::new(GoCell::new(Some("19.0 0.0 1.0 2.0 3.0 4.0 5.0 6.0 7.0 8.0 9.0 10.0 11.0 12.0 13.0 14.0 15.0 16.0 17.0 18.0 19.1 0.1 1.1 2.1 3.1 4.1 5.1 6.1 7.1 8.1 9.1 10.1 11.1 12.1 13.1 14.1 15.1 16.1 17.1 18.1 19.2 0.2 1.2 2.2 3.2 4.2 5.2 6.2 7.2 8.2 9.2 10.2 11.2 12.2 13.2 14.2 15.2 16.2 17.2 18.2 19.3 19.4 0.3 1.3 2.3 3.3 4.3 5.3 6.3 7.3 8.3 9.3 10.3 11.3 12.3 13.3 14.3 15.3 16.3 17.3 18.3 19.5 0.4 1.4 2.4 3.4 4.4 5.4 6.4 7.4 8.4 9.4 10.4 11.4 12.4 13.4 14.4 15.4 16.4 17.4 18.4 19.6 0.5 1.5 2.5 3.5 4.5 5.5 6.5 7.5 8.5 9.5 10.5 11.5 12.5 13.5 14.5 15.5 16.5 17.5 18.5 19.7 19.8 0.6 1.6 2.6 3.6 4.6 5.6 6.6 7.6 8.6 9.6 10.6 11.6 12.6 13.6 14.6 15.6 16.6 17.6 18.6 19.9 0.7 1.7 2.7 3.7 4.7 5.7 6.7 7.7 8.7 9.7 10.7 11.7 12.7 13.7 14.7 15.7 16.7 17.7 18.7 0.8 1.8 2.8 3.8 4.8 5.8 6.8 7.8 8.8 9.8 10.8 11.8 12.8 13.8 14.8 15.8 16.8 17.8 18.8 0.9 1.9 2.9 3.9 4.9 5.9 6.9 7.9 8.9 9.9 10.9 11.9 12.9 13.9 14.9 15.9 16.9 17.9 18.9".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((20) as i64) {
        let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for j in 0..((10) as i64) {
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>, Box::new(".".to_string()) as Box<dyn Any + Send + Sync>, Box::new(j) as Box<dyn Any + Send + Sync>]))));
        runtime::gosched();
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("close".to_string()))),
            usual: Arc::new(GoCell::new(Some("4 3 2 1 0".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        let mut c = GoChannel::<i64>::new();
        for i in 0..((5) as i64) {
        let c_closure_clone = c.clone(); let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        c_closure_clone.recv().unwrap_or_default();
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        runtime::gosched();
        c.close();
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("broadcast".to_string()))),
            usual: Arc::new(GoCell::new(Some("3 4 0-2".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        let mut m = GoMutex::new();
        let mut c = GoCond::with_locker(m.clone());
        let mut waiting = Arc::new(GoCell::new(Some(0i64)));
        for i in 0..((5) as i64) {
        let c_closure_clone = c.clone(); let i_closure_clone = i.clone(); let m_closure_clone = m.clone(); let mut waiting_closure_clone = waiting.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut waiting_closure_clone = waiting_closure_clone.clone();
        let __mutex_guard_source_5175798 = m_closure_clone.clone(); let __mutex_guard_5175798 = __mutex_guard_source_5175798.guard();
        { let mut guard = waiting_closure_clone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        c_closure_clone.wait();
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
        std::mem::drop(__mutex_guard_5175798);
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        runtime::gosched();
        let __mutex_guard_source_5175877 = m.clone(); let __mutex_guard_5175877 = __mutex_guard_source_5175877.guard();
        while { let __tmp_x = { let __v = (*waiting.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x < __tmp_y } {
        std::mem::drop(__mutex_guard_5175877);
        runtime::gosched();
        { let __mutex = m.clone(); __mutex.lock(); }
    }
        c.broadcast();
        m.unlock();
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("rwmutex".to_string()))),
            usual: Arc::new(GoCell::new(Some("r5 r1 r2 r4 w0 w3".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        let mut m = GoRWMutex::new();
        m.lock();
        for i in 0..((6) as i64) {
        let i_closure_clone = i.clone(); let m_closure_clone = m.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        if { let __tmp_x = { let __tmp_x = i_closure_clone; let __tmp_y = 3; __tmp_x % __tmp_y }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        m_closure_clone.lock();
        say(Arc::new(GoCell::new(Some(vec![Box::new("w".to_string()) as Box<dyn Any + Send + Sync>, Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
        m_closure_clone.unlock();
    } else {
        m_closure_clone.r_lock();
        say(Arc::new(GoCell::new(Some(vec![Box::new("r".to_string()) as Box<dyn Any + Send + Sync>, Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
        m_closure_clone.r_unlock();
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        runtime::gosched();
        m.unlock();
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("channels".to_string()))),
            usual: Arc::new(GoCell::new(Some("0-2 10-12 20-22 30-32".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        let mut c = GoChannel::<i64>::new();
        for i in 0..((4) as i64) {
        let c_closure_clone = c.clone(); let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for j in 0..((3) as i64) {
        { let __send_chan = &c_closure_clone; let __send_value = { let __tmp_x = { let __tmp_x = i_closure_clone; let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = j; __tmp_x + __tmp_y }; __send_chan.send(__send_value); }
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        let c_closure_clone = c.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for _ in 0..((12) as i64) {
        say(Arc::new(GoCell::new(Some(vec![Box::new(c_closure_clone.recv().unwrap_or_default()) as Box<dyn Any + Send + Sync>]))));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("buffered".to_string()))),
            usual: Arc::new(GoCell::new(Some("s20 s21 s22 s23 20-24 s24 s0 s1 s2 s3 0-4 s4 s10 s11 s12 s13 10-14 s14".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        let mut c = GoChannel::<i64>::new_buffered(3 as usize);
        for i in 0..((3) as i64) {
        let c_closure_clone = c.clone(); let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        for j in 0..((5) as i64) {
        { let __send_chan = &c_closure_clone; let __send_value = { let __tmp_x = { let __tmp_x = i_closure_clone; let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = j; __tmp_x + __tmp_y }; __send_chan.send(__send_value); }
        say(Arc::new(GoCell::new(Some(vec![Box::new("s".to_string()) as Box<dyn Any + Send + Sync>, Box::new({ let __tmp_x = { let __tmp_x = i_closure_clone; let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = j; __tmp_x + __tmp_y }) as Box<dyn Any + Send + Sync>]))));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        for _ in 0..((15) as i64) {
        say(Arc::new(GoCell::new(Some(vec![Box::new(c.recv().unwrap_or_default()) as Box<dyn Any + Send + Sync>]))));
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        __go_slice.push(AnonymousStruct1 {
            name: Arc::new(GoCell::new(Some("timers".to_string()))),
            usual: Arc::new(GoCell::new(Some("3 0-2".to_string()))),
            run: Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        for i in 0..((4) as i64) {
        let i_closure_clone = i.clone(); w.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        time::sleep(Arc::new(GoCell::new(Some({ let __tmp_x = time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::MILLISECOND) as i64)))); let __tmp_y = { let __tmp_x = { let __tmp_x = time::r#mod::Duration_(Arc::new(GoCell::new(Some(i_closure_clone as i64)))); let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(100 as i64)))); __tmp_x * __tmp_y }; let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::MICROSECOND as i64)))); __tmp_x * __tmp_y }; __tmp_x + __tmp_y }))));
        say(Arc::new(GoCell::new(Some(vec![Box::new(i_closure_clone) as Box<dyn Any + Send + Sync>]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
        runtime::gosched();
        let mut start = time::now();
    while {
        let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some((4 as i64 * time::MILLISECOND) as i64))));
        __tmp_x < __tmp_y
    } {
    }
        w.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            ..Default::default()
        });
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *cases.lock().unwrap() = Some(__go_slice);
    }
}


pub fn say(a: Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) {
    let mut a = Arc::new(GoCell::new((*a.lock().unwrap()).clone()));
    { let new_val = { let __collection_holder = { let __append_target = out_1.clone(); let __append_value = (*Arc::new(GoCell::new(Some({ let __sprint_values = a.clone(); let __sprint_guard = __sprint_values.lock().unwrap(); let mut __sprint_text = String::new(); let mut __sprint_after_string = true; for (__sprint_index, __sprint_value) in __sprint_guard.iter().flatten().enumerate() { let __sprint_is_string = __sprint_value.is::<String>(); if __sprint_index > 0 && !__sprint_is_string && !__sprint_after_string { __sprint_text.push(' '); } __sprint_text.push_str(&format_any(__sprint_value.as_ref())); __sprint_after_string = __sprint_is_string; } __sprint_text }))).lock().unwrap().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *out_1.lock().unwrap() = new_val; };
}

pub fn in_runs(order: Arc<GoCell<Option<Vec<String>>>>) -> Arc<GoCell<Option<String>>> {
    let mut order = Arc::new(GoCell::new((*order.lock().unwrap()).clone()));
    let mut runs: Arc<GoCell<Option<Vec<String>>>> = Arc::new(GoCell::new(None));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = (({ let __len = (*order.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y } {
        let (mut first, mut err) = strconv::atoi(Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = order.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))));
        let mut n = Arc::new(GoCell::new(Some(1i64)));
        while {
            let __go_cond_0 = {
                let __go_cond_1 = { let __nil_result = (*err.lock().unwrap()).is_none(); __nil_result };
                if __go_cond_1 {
                    let __go_cond_2 = { let __tmp_x = ({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y } as i64); let __tmp_y = (({ let __len = (*order.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x < __tmp_y };
                    __go_cond_2
                } else {
                    false
                }
            };
            if __go_cond_0 {
                let __go_cond_3 = { let __go_rhs_1 = strconv::itoa(Arc::new(GoCell::new(Some({ let __tmp_x = first; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y })))); let __go_binary_value = {
                    let __tmp_x = { let __seq = { let __seq_holder = order.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize].clone() };
                    let __tmp_y = ({ let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v });
                    __tmp_x == __tmp_y
                }; __go_binary_value };
                __go_cond_3
            } else {
                false
            }
        } {
        { let mut guard = n.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
        if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x > __tmp_y } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = runs.clone(); let __append_value = {
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __seq = { let __seq_holder = order.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }));
            __s.push_str(&format!("{}", "-".to_string()));
            __s.push_str(&format!("{}", { let __seq = { let __seq_holder = order.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize].clone() }));
            __s
        }; let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *runs.lock().unwrap() = __slice_header; };
    } else {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = runs.clone(); let __append_values: Vec<_> = { let __slice_holder = Arc::new(GoCell::new(Some({
            let __seq_holder = order.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = ({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *runs.lock().unwrap() = __slice_header; };
    }
        { let __rhs = (*n.lock().unwrap().as_ref().unwrap()); let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    return strings::join(runs.clone(), Arc::new(GoCell::new(Some(" ".to_string()))));
}

pub fn starved() -> bool {
    let (mut a, mut b, mut ran) = (GoChannel::<i64>::new(), GoChannel::<i64>::new(), Arc::new(GoCell::new(Some(false))));
    let a_thread = a.clone(); let b_thread = b.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        for x in a_thread.clone() {
        { let __send_chan = &b_thread; let __send_value = x; __send_chan.send(__send_value); }
    };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut ran_thread = ran.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let new_val = true; *ran_thread.lock().unwrap() = Some(new_val); };;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut start = time::now();
    while {
        let __go_cond_0 = !{ let __v = (*ran.lock().unwrap().as_ref().unwrap()).clone(); __v };
        if __go_cond_0 {
            let __go_cond_1 = {
                let __tmp_x = (*time::since(Arc::new(GoCell::new(Some({ let __arg_holder = start.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).lock().unwrap().as_ref().unwrap()).clone();
                let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some((5 as i64 * time::SECOND) as i64))));
                __tmp_x < __tmp_y
            };
            __go_cond_1
        } else {
            false
        }
    } {
        { let __send_chan = &a; let __send_value = 1; __send_chan.send(__send_value); }
        b.recv().unwrap_or_default();
    }
    a.close();
    return !{ let __v = (*ran.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn child(name: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    let (mut order, mut err) = {
        let __recv = exec::command({ let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, (name.clone(),));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).output();
        __result
    };
    let mut order = { let __slice_header = GoSliceHeader::go_slice_header(&order); Arc::new(GoCell::new(__slice_header)) };
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
    return strings::trim_space(Arc::new(GoCell::new(Some({ let __arg_value = String::from_utf8(std::vec::Vec::from((order.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap(); __arg_value }))));
}

fn main() {
    go_install_panic_exit();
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

    __go_init_all();
    if { let __tmp_x = (({ let __len = ({ let __len_target = { let __field = go_os_args().clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64); let __tmp_y = 1; __tmp_x > __tmp_y } {
        runtime::g_o_m_a_x_p_r_o_c_s(1);
        if {
            let __tmp_x = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            let __tmp_y = "starved".to_string();
            __tmp_x == __tmp_y
        } {
        println!("{}", format!("{}", starved()));
        return;
    }
        { let __range_holder = cases.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        if {
            let __tmp_x = { let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = { let __seq = { let __seq_holder = go_os_args().clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() };
            __tmp_x == __tmp_y
        } {
        { let __f_holder = c.run.clone(); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        println!("{}", format!("{}", (*in_runs(out_1.clone()).lock().unwrap().as_ref().unwrap())));
    }
    } }
        return;
    }
    { let __range_holder = cases.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter() {
        let c = &c.__go_value_clone();
        let mut others = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<bool>>>>::from([]))));
        for _ in 0..((60) as i64) {
        let mut order = child(Arc::new(GoCell::new(Some({ let __selector_holder = c.name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))));
        if { let __tmp_x = ({ let __v = (*order.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = { let __selector_holder = c.usual.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x == __tmp_y } {
        { let new_val = Arc::new(GoCell::new(None)); others = new_val; };
        break
    }
        { let __map_key = ({ let __v = (*order.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some(true))); (*others.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        if { let __nil_result = (*others.lock().unwrap()).is_none(); __nil_result } {
        println!("{} {}", format!("{}", (*c.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", "gives the order Go usually gives".to_string()));
    } else {
        println!("{} {} {}", format!("{}", (*c.name.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", "never gives the order Go usually gives, but".to_string()), format!("{}", format_map(&others)));
    }
    } }
    for _ in 0..((5) as i64) {
        println!("{} {}", format!("{}", "starved:".to_string()), format!("{}", (*child(Arc::new(GoCell::new(Some("starved".to_string())))).lock().unwrap().as_ref().unwrap())));
    }
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub name: Arc<GoCell<Option<String>>>,
    pub usual: Arc<GoCell<Option<String>>>,
    pub run: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.usual.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.run.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            usual: __go_clone_1_0,
            run: __go_clone_2_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            name: __go_default_0_0,
            usual: __go_default_1_0,
            run: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.usual.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", "<func>");
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
