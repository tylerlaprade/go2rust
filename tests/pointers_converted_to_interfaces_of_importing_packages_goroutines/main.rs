#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::sync::{Arc};
use std::thread;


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

fn main() {
    go_install_panic_exit();
    ::example_com_importerifacesgo_api::__go_init_all();
    ::example_com_importerifacesgo_store::__go_init_all();

    let mut db = example_com_importerifacesgo_store::open(Arc::new(GoCell::new(Some("main".to_string()))));
    { let __recv = db.clone(); let __recv_ptr: *mut example_com_importerifacesgo_store::r#mod::DB = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_importerifacesgo_store::r#mod::DB }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some("greeting".to_string()))), Arc::new(GoCell::new(Some("hi there".to_string())))); __result };
    { let __recv = db.clone(); let __recv_ptr: *mut example_com_importerifacesgo_store::r#mod::DB = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut example_com_importerifacesgo_store::r#mod::DB }; let __result = unsafe { &mut *__recv_ptr }.put(Arc::new(GoCell::new(Some("color".to_string()))), Arc::new(GoCell::new(Some("blue".to_string())))); __result };
    let mut svc = example_com_importerifacesgo_api::new_service(Arc::new(GoCell::new(Some(Box::new(example_com_importerifacesgo_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync>))));
    let mut results = GoChannel::<String>::new();
    let results_thread = results.clone(); let svc_thread = svc.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        for key in &vec!["greeting".to_string(), "color".to_string(), "size".to_string()] {
        { let __send_chan = &results_thread; let __send_value = (*{ let __recv = svc_thread.clone(); let __recv_ptr: *const example_com_importerifacesgo_api::r#mod::Service = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_importerifacesgo_api::r#mod::Service }; let __result = unsafe { &*__recv_ptr }.lookup(Arc::new(GoCell::new(Some((*key).clone())))); __result }.lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); }
    };
        results_thread.close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    for r in results.clone() {
        println!("{}", format!("{}", r));
    }
    let mut described = GoChannel::<String>::new();
    let db_thread = db.clone(); let described_thread = described.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &described_thread; let __send_value = (*example_com_importerifacesgo_api::describe(Arc::new(GoCell::new(Some(Box::new(example_com_importerifacesgo_store::r#mod::DBPtr(db_thread.clone())) as Box<dyn example_com_importerifacesgo_api::r#mod::Source + Send + Sync>)))).lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", described.recv().unwrap_or_default()));
    let described_thread = described.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &described_thread; let __send_value = (*{
            let __recv = example_com_importerifacesgo_api::default();
            let __recv_ptr: *const example_com_importerifacesgo_api::r#mod::Service = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_importerifacesgo_api::r#mod::Service };
            let __result = unsafe { &*__recv_ptr }.lookup(
                Arc::new(GoCell::new(Some("greeting".to_string()))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).clone(); __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    println!("{}", format!("{}", described.recv().unwrap_or_default()));
    let mut g: Arc<GoCell<Option<Box<dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(example_com_importerifacesgo_store::r#mod::DBPtr(db.clone())) as Box<dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync>)));
    let mut done = GoChannel::<bool>::new();
    let db_thread = db.clone(); let done_thread = done.clone(); let g_thread = g.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let (mut v, mut ok) = { let __recv = g_thread.clone(); let __recv_ptr: *mut Box<dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.get(Arc::new(GoCell::new(Some("color".to_string())))); __result };;
        println!("{} {} {}", format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok), format!("{}", { let __recv = db_thread.clone(); let __recv_ptr: *const example_com_importerifacesgo_store::r#mod::DB = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const example_com_importerifacesgo_store::r#mod::DB }; let __result = unsafe { &*__recv_ptr }.hits(); __result }));;
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    {
        let (mut same, mut ok) = ({
        let val = g.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn example_com_importerifacesgo_api::r#mod::Getter + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<example_com_importerifacesgo_store::r#mod::DBPtr>() {
                (typed_val.0.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<example_com_importerifacesgo_store::r#mod::DB>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<example_com_importerifacesgo_store::r#mod::DB>)), false)
        }
    });;
        if ok {
            println!("{} {}", format!("{}", "same pointer:".to_string()), format!("{}", { let __left = same.clone(); let __right = db.clone(); let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none(); let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.name) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }));;
        }
    }
}