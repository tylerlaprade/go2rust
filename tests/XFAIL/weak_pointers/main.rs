#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;


/// A panic the runtime raised: recover gives it as an error value, as Go
/// gives its runtime.Error, rather than as its text.
#[derive(Clone, Debug)]
struct GoRuntimeError(pub String);

impl std::fmt::Display for GoRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GoRuntimeError {}

fn go_runtime_error_payload(__text: String) -> Box<dyn Any + Send + Sync> {
    // The text of a runtime error: Go's starts with "runtime error: ", but
    // for a failed type assertion's *runtime.TypeAssertionError and the few
    // its runtime raises as plain errors.
    if __text.starts_with("runtime error: ") || __text.starts_with("interface conversion: ") || matches!(__text.as_str(), "assignment to entry in nil map" | "close of closed channel" | "send on closed channel" | "close of nil channel" | "makechan: size out of range") {
        Box::new(GoRuntimeError(__text))
    } else {
        Box::new(__text)
    }
}

thread_local! {
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send + Sync>>> = RefCell::new(None);
}

fn go_recover() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    // A runtime error is recovered as an error value, as Go's runtime.Error.
    __GO_RECOVER_PAYLOAD.with(|slot| Arc::new(GoCell::new(slot.borrow_mut().take().map(|__payload| match __payload.downcast::<GoRuntimeError>() {
        Ok(__err) => Box::new(Arc::new(GoCell::new(Some(Arc::new(*__err) as Arc<dyn std::error::Error + Send + Sync>)))) as Box<dyn Any + Send + Sync>,
        Err(__payload) => __payload,
    }))))
}

fn go_store_panic_payload(payload: Box<dyn Any + Send>) {
    let payload = match payload.downcast::<Box<dyn Any + Send + Sync>>() {
        Ok(boxed) => {
            let mut payload = *boxed;
            loop {
                match payload.downcast::<Box<dyn Any + Send + Sync>>() {
                    Ok(boxed) => {
                        payload = *boxed;
                    }
                    Err(payload) => {
                        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(payload));
                        return;
                    }
                }
            }
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text_of_string(*value))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<&'static str>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text(value.to_string()))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i32>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i64>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let _payload = match payload.downcast::<bool>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(_payload) => _payload,
    };
    panic!("recover: unsupported Rust panic payload; emit panic_any with a Go any payload instead")
}

thread_local! {
    static __GO_PANIC_HOOK_SILENCE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

fn go_silence_panic_hook() -> usize {
    static __GO_PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_HOOK.call_once(|| {
        let __previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |__info| {
            if __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.get()) == 0 {
                __previous(__info);
            }
        }));
    });
    __GO_PANIC_HOOK_SILENCE.with(|__depth| {
        let __previous = __depth.get();
        __depth.set(__previous + 1);
        __previous
    })
}

fn go_restore_panic_hook(__previous: usize) {
    __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.set(__previous));
}

fn go_take_panic_payload() -> Option<Box<dyn Any + Send + Sync>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send + Sync>>) {
    if let Some(payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match payload.downcast::<GoRuntimeError>() {
            Ok(__err) => std::panic::panic_any(__err.0),
            Err(payload) => std::panic::panic_any(payload),
        }
    }
    // This function's panic was recovered. The panic its caller was
    // handling when it ran, if any, is still being handled.
    if __outer.is_some() {
        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = __outer);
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

#[derive(Debug, Clone)]
pub struct node {
    pub next: Arc<GoCell<Option<node>>>,
    pub value: Arc<GoCell<Option<i64>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.next.clone();
        let __go_clone_1_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            next: __go_clone_0_0,
            value: __go_clone_1_0,
        }
    }
}


impl Default for node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            next: __go_default_0_0,
            value: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub fn compare() {
    let mut zero: Arc<GoCell<Option<weak_Pointer<node>>>> = Arc::new(GoCell::new(Some(Default::default())));
    println!("{} {} {}", format!("{}", "zero:".to_string()), format!("{}", { let __nil_result = (*(*zero.lock().unwrap().as_ref().unwrap()).value().lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __tmp_x = ({ let __v = (*zero.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make::<node>(Arc::new(GoCell::new(None))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
    let (mut a, mut b) = (Arc::new(GoCell::new(Some(node { value: Arc::new(GoCell::new(Some(1))), ..Default::default() }))), Arc::new(GoCell::new(Some(node { value: Arc::new(GoCell::new(Some(2))), ..Default::default() }))));
    let (mut wa, mut wb) = (weak::make(a.clone()), weak::make(b.clone()));
    println!("{} {} {}", format!("{}", "same object:".to_string()), format!("{}", { let __tmp_x = ({ let __v = (*wa.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make(a.clone()).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*wa.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make((*wa.lock().unwrap().as_ref().unwrap()).value()).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
    println!("{} {}", format!("{}", "other object:".to_string()), format!("{}", { let __tmp_x = ({ let __v = (*wa.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*wb.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }));
    let mut field = weak::make({ let __field_address = (*a.lock().unwrap().as_ref().unwrap()).value.clone(); __field_address });
    println!("{} {} {} {}", format!("{}", "field:".to_string()), format!("{}", { let __tmp_x = ({ let __v = (*field.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make({ let __field_address = (*a.lock().unwrap().as_ref().unwrap()).value.clone(); __field_address }).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*field.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make({ let __field_address = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field_address }).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", { let __v = (*(*field.lock().unwrap().as_ref().unwrap()).value().lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut byObject = Arc::new(GoCell::new(Some(BTreeMap::<weak_Pointer<node>, Arc<GoCell<Option<String>>>>::from([(({ let __v = (*wa.lock().unwrap().as_ref().unwrap()).clone(); __v }), Arc::new(GoCell::new(Some("a".to_string())))), (({ let __v = (*wb.lock().unwrap().as_ref().unwrap()).clone(); __v }), Arc::new(GoCell::new(Some("b".to_string()))))]))));
    runtime::g_c();
    println!("{} {} {} {} {}", format!("{}", "after a collection:".to_string()), format!("{}", {
        let __left = (*wa.lock().unwrap().as_ref().unwrap()).value();
        let __right = a.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.next) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }), format!("{}", { let __tmp_x = ({ let __v = (*wa.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*weak::make(a.clone()).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", { let __map = { let __map_holder = byObject.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = weak::make(a.clone()); let __guard = __v.lock().unwrap(); let __owned = (*__guard.as_ref().unwrap()).clone(); __owned })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", { let __map = { let __map_holder = byObject.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = weak::make(b.clone()); let __guard = __v.lock().unwrap(); let __owned = (*__guard.as_ref().unwrap()).clone(); __owned })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }));
    { let new_val = 5; let __deref_target = (*field.lock().unwrap().as_ref().unwrap()).value().clone(); *__deref_target.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", "through the field:".to_string()), format!("{}", (*{ let __field = (*a.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    runtime::keep_alive(a.clone());
    runtime::keep_alive(b.clone());
}

pub fn drop(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<weak_Pointer<node>>>>> {
    let mut dropped: Arc<GoCell<Option<Vec<weak_Pointer<node>>>>> = Arc::new(GoCell::new(Some(vec![Default::default(); ({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize])));
    for __range_index in 0..(({ let __range_holder = dropped.clone(); let __range_guard = __range_holder.lock().unwrap(); __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) })) {
        let i = __range_index as i64;
        { let __idx = (i) as usize; let __rhs = (*weak::make(Arc::new(GoCell::new(Some(node { value: Arc::new(GoCell::new(Some(i))), ..Default::default() })))).lock().unwrap().as_ref().unwrap()).clone(); (*dropped.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    return dropped.clone();
}

pub fn collected() {
    let mut dropped = drop(Arc::new(GoCell::new(Some(200))));
    let mut dropped = { let __slice_header = GoSliceHeader::go_slice_header(&dropped); Arc::new(GoCell::new(__slice_header)) };
    let mut gone = Arc::new(GoCell::new(Some(0i64)));
    let mut deadline = {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
            Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::SECOND) as i64))))))),
        );
        __result
    };
    while { let __tmp_x = { let __v = (*gone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 150; __tmp_x < __tmp_y } && {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).before(
            Arc::new(GoCell::new(Some({ let __arg_holder = deadline.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
        );
        __result
    } {
        runtime::g_c();
        { let new_val = 0; *gone.lock().unwrap() = Some(new_val); };
        { let __range_holder = dropped.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter() {
        if { let __nil_result = (*w.value().lock().unwrap()).is_none(); __nil_result } {
        { let mut guard = gone.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
    }
    println!("{} {}", format!("{}", "most were collected:".to_string()), format!("{}", { let __tmp_x = { let __v = (*gone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 150; __tmp_x >= __tmp_y }));
    let mut distinct = Arc::new(GoCell::new(Some(BTreeMap::<weak_Pointer<node>, Arc<GoCell<Option<bool>>>>::from([]))));
    { let __range_holder = dropped.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter() {
        { let __map_key = (*w).clone(); let __map_value = Arc::new(GoCell::new(Some(true))); (*distinct.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } }
    { let __range_holder = drop(Arc::new(GoCell::new(Some(200)))).clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for w in __range_values.iter() {
        { let __map_key = (*w).clone(); let __map_value = Arc::new(GoCell::new(Some(true))); (*distinct.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    } }
    println!("{} {}", format!("{}", "a new object never equals a collected one:".to_string()), format!("{}", { let __tmp_x = (({ let __len = (*distinct.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); let __tmp_y = 400; __tmp_x == __tmp_y }));
}

pub fn before_finalizer() {
    let mut nilFirst = GoChannel::<bool>::new_buffered(100 as usize);
    let nilFirst_closure_clone = nilFirst.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        for i in 0..((100) as i64) {
        let mut n = Arc::new(GoCell::new(Some(node { value: Arc::new(GoCell::new(Some(i))), ..Default::default() })));
        let mut w = weak::make(n.clone());
        let nilFirst_closure_clone_closure_clone = nilFirst_closure_clone.clone(); let w_closure_clone = w.clone(); runtime::set_finalizer(n.clone(), Arc::new(GoCell::new(Some(Arc::new(move |_: Arc<GoCell<Option<node>>>| {
        { let __send_chan = &nilFirst_closure_clone_closure_clone; let __send_value = { let __nil_result = (*(*w_closure_clone.lock().unwrap().as_ref().unwrap()).value().lock().unwrap()).is_none(); __nil_result }; __send_chan.send(__send_value); }
    }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> () + Send + Sync>))));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    let (mut all, mut seen) = (Arc::new(GoCell::new(Some(true))), Arc::new(GoCell::new(Some(0i64))));
    let mut deadline = {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
            Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((10 as i64 * time::SECOND) as i64))))))),
        );
        __result
    };
    while { let __tmp_x = { let __v = (*seen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x < __tmp_y } && {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).before(
            Arc::new(GoCell::new(Some({ let __arg_holder = deadline.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
        );
        __result
    } {
        runtime::g_c();
        {
    let __go_select_channel_0 = nilFirst.clone();
    let __go_select_channel_1 = time::after(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((20 as i64 * time::MILLISECOND) as i64)))))))).clone();
    loop {
        if let Some(__select_recv) = __go_select_channel_0.try_recv_select() {
            let __select_ok = __select_recv.is_some();
            let ok = match __select_recv { Some(__v) => __v, None => Default::default() };
            let mut ok = Arc::new(GoCell::new(Some(ok)));
            { let new_val = { let __v = (*all.lock().unwrap().as_ref().unwrap()).clone(); __v } && { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }; *all.lock().unwrap() = Some(new_val); };
            { let mut guard = seen.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
            break;
        }
        if let Some(_) = __go_select_channel_1.try_recv_select() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
    }
    println!("{} {} {}", format!("{}", "nil before the finalizer ran:".to_string()), format!("{}", { let __tmp_x = { let __v = (*seen.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 50; __tmp_x >= __tmp_y }), format!("{}", { let __v = (*all.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn strong_while_collecting() {
    let mut stop = {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
            Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((500 as i64 * time::MILLISECOND) as i64))))))),
        );
        __result
    };
    let mut wg = WaitGroup::new();
    wg.add(1);
    let stop_thread = stop.clone(); let wg_thread = wg.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
        while {
            let __recv = time::now();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).before(
                Arc::new(GoCell::new(Some({ let __arg_holder = stop_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
            );
            __result
        } {
        runtime::g_c();
    };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    let mut broken = GoChannel::<i64>::new_buffered(4 as usize);
    for id in 0..((4) as i64) {
        wg.add(1);
        let broken_thread = broken.clone(); let id_thread = id.clone(); let stop_thread = stop.clone(); let wg_thread = wg.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
        let mut bad = Arc::new(GoCell::new(Some(0i64)));;
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while {
        let __recv = time::now();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).before(
            Arc::new(GoCell::new(Some({ let __arg_holder = stop_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))),
        );
        __result
    } {
        let mut w = weak::make(Arc::new(GoCell::new(Some({ let __arg_value = node { value: Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }; __arg_value }))));
        {
        let mut n = (*w.lock().unwrap().as_ref().unwrap()).value();;
        if { let __nil_result = (*n.lock().unwrap()).is_some(); __nil_result } {
            { let new_val = Arc::new(GoCell::new(Some(node { value: Arc::new(GoCell::new(Some(id_thread))), ..Default::default() }))).clone(); (*n.lock().unwrap().as_mut().unwrap()).next = new_val; };;
            runtime::gosched();;
            if { let __tmp_x = (*{ let __field = (*n.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x != __tmp_y } || { let __tmp_x = (*(*{ let __base = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap()); let __tmp_y = id_thread; __tmp_x != __tmp_y } {
        { let mut guard = bad.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    };
        }
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    };
        { let __send_chan = &broken_thread; let __send_value = (*bad.lock().unwrap().as_ref().unwrap()); __send_chan.send(__send_value); };
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }
    wg.wait();
    let mut bad = Arc::new(GoCell::new(Some(0i64)));
    for _ in 0..((4) as i64) {
        { let __rhs = broken.recv().unwrap_or_default(); let mut guard = bad.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    println!("{} {}", format!("{}", "objects broken while collecting:".to_string()), format!("{}", { let __v = (*bad.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

fn main() {
    go_install_panic_exit();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    compare();
    collected();
    before_finalizer();
    strong_while_collecting();
}

impl GoValueClone for node {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
