#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
use std::sync::{Arc};
use std::thread;


/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::crypto::__go_init_all();
    ::crypto_internal_boring::__go_init_all();
    ::crypto_internal_boring_sig::__go_init_all();
    ::crypto_internal_fips140::__go_init_all();
    ::crypto_internal_fips140_sha256::__go_init_all();
    ::crypto_internal_fips140deps_byteorder::__go_init_all();
    ::crypto_internal_fips140deps_godebug::__go_init_all();
    ::crypto_internal_fips140only::__go_init_all();
    ::crypto_internal_rand::__go_init_all();
    ::crypto_internal_randutil::__go_init_all();
    ::crypto_rand::__go_init_all();
    ::crypto_sha256::__go_init_all();
    ::encoding_base64::__go_init_all();
    ::encoding_binary::__go_init_all();
    ::encoding_hex::__go_init_all();
    ::hash::__go_init_all();
    ::internal_bisect::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::internal_filepathlite::__go_init_all();
    ::internal_godebug::__go_init_all();
    ::internal_godebugs::__go_init_all();
    ::internal_strconv::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_big::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand::__go_init_all();
    ::math_rand_v2::__go_init_all();
    ::path_filepath::__go_init_all();
    ::strconv::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut pc, mut err) = net::listen_packet("udp".to_string(), "127.0.0.1:0".to_string());
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
        let (mut c, _) = net::dial("udp".to_string(), {
            let __recv = (*pc.lock().unwrap().as_ref().unwrap()).local_addr();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string();
            __result
        });
        (*c.lock().unwrap().as_ref().unwrap()).write(Arc::new(GoCell::new(Some(("ping".to_string()).as_bytes().to_go_slice()))));
        let mut buf = Arc::new(GoCell::new(Some(vec![0u8; (16) as usize])));
        (*pc.lock().unwrap().as_ref().unwrap()).set_read_deadline({
            let __recv = time::now();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).add(
                Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64))))))),
            );
            __result
        });
        let (mut n, mut from, __tmp_2) = (*pc.lock().unwrap().as_ref().unwrap()).read_from(buf.clone()); let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_2;;
        println!("{} {} {}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some({
            let __seq_holder = buf.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (n) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __nil_result = (*from.lock().unwrap()).is_some(); __nil_result }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        (*c.lock().unwrap().as_ref().unwrap()).close();
        (*pc.lock().unwrap().as_ref().unwrap()).close();
        let (mut dir, _) = os::mkdir_temp("".to_string(), "u".to_string());
        let dir_defer_captured = Arc::new(GoCell::new((*dir.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        os::remove_all({ let __arg_holder = dir_defer_captured.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
    }));
        let mut sock = path_filepath::join(Arc::new(GoCell::new(Some(vec![{ let __arg_value = ({ let __v = (*dir.lock().unwrap().as_ref().unwrap()).clone(); __v }); __arg_value }, "s".to_string()]))));
        let (mut ul, __tmp_1) = net::listen("unix".to_string(), { let __arg_holder = sock.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
        let ul_thread = ul.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let (mut conn, _) = (*ul_thread.lock().unwrap().as_ref().unwrap()).accept();;
        (*conn.lock().unwrap().as_ref().unwrap()).write(Arc::new(GoCell::new(Some(("over unix".to_string()).as_bytes().to_go_slice()))));;
        (*conn.lock().unwrap().as_ref().unwrap()).close();;;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        let (mut uc, _) = net::dial("unix".to_string(), { let __arg_holder = sock.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
        let (mut m, _) = (*uc.lock().unwrap().as_ref().unwrap()).read(buf.clone());
        println!("{}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some({
            let __seq_holder = buf.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (m) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())));
        (*uc.lock().unwrap().as_ref().unwrap()).close();
        (*ul.lock().unwrap().as_ref().unwrap()).close();
        let mut mac = hmac::new(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Box<dyn hash::r#mod::Hash_ + Send + Sync>>>> { crypto_sha256::new() }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn hash::r#mod::Hash_ + Send + Sync>>>> + Send + Sync>))), Arc::new(GoCell::new(Some(("key".to_string()).as_bytes().to_go_slice()))));
        { let __method_args = (Arc::new(GoCell::new(Some(("msg".to_string()).as_bytes().to_go_slice()))),); { let __recv = mac.clone(); let __recv_ptr: *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut Box<dyn hash::r#mod::Hash_ + Send + Sync> }; let __result = unsafe { &mut *__recv_ptr }.write(__method_args.0); __result } };
        println!("{}", format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*encoding_hex::encode_to_string({ let __recv = (*mac.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.sum(Arc::new(GoCell::new(None))); __result }).lock().unwrap().as_ref().unwrap()).clone()); let __high = (16) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap())));
        let (mut block, _) = aes::new_cipher(bytes::repeat(Arc::new(GoCell::new(Some(vec![1 as u8]))), Arc::new(GoCell::new(Some(32)))));
        let (mut gcm, _) = cipher::new_g_c_m(block.clone());
        let mut nonce = Arc::new(GoCell::new(Some(vec![0u8; ((*gcm.lock().unwrap().as_ref().unwrap()).nonce_size()) as usize])));
        let mut sealed = (*gcm.lock().unwrap().as_ref().unwrap()).seal(
            (),
            nonce.clone(),
            Arc::new(GoCell::new(Some(("secret".to_string()).as_bytes().to_go_slice()))),
            (),
        );
        let mut sealed = { let __slice_header = GoSliceHeader::go_slice_header(&sealed); Arc::new(GoCell::new(__slice_header)) };
        let (mut opened, __tmp_1) = (*gcm.lock().unwrap().as_ref().unwrap()).open((), nonce.clone(), sealed.clone(), ()); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
        let mut opened = { let __slice_header = GoSliceHeader::go_slice_header(&opened); Arc::new(GoCell::new(__slice_header)) };
        println!("{} {} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let __s = &((*{ let __recv_holder = encoding_base64::StdEncoding.lock().unwrap().as_ref().unwrap().clone(); let __recv_value = (*__recv_holder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.encode_to_string(sealed.clone()); __result }.lock().unwrap().as_ref().unwrap()).clone()); let __high = (8) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((opened.lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
        let (mut key, _) = ecdsa::generate_key(elliptic::p256(), { let __go_arg = { let __selector_holder = crypto_rand::Reader.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg });
        let mut h = crypto_sha256::sum256(Arc::new(GoCell::new(Some(("doc".to_string()).as_bytes().to_go_slice()))));
        let (mut sig, _) = ecdsa::sign_a_s_n1({ let __go_arg = { let __selector_holder = crypto_rand::Reader.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg }, key.clone(), Arc::new(GoCell::new(Some({ let __array_cell = h.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))));
        let mut sig = { let __slice_header = GoSliceHeader::go_slice_header(&sig); Arc::new(GoCell::new(__slice_header)) };
        println!("{}", format!("{}", ecdsa::verify_a_s_n1({ let __field_address = (*key.lock().unwrap().as_ref().unwrap()).public_key.clone(); __field_address }, Arc::new(GoCell::new(Some({ let __array_cell = h.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 32, 32) }))), sig.clone())));
        let mut b = Arc::new(GoCell::new(Some(vec![0u8; (8) as usize])));
        { let mut __recv_value = (*encoding_binary::BigEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.put_uint32(b.clone(), Arc::new(GoCell::new(Some(0xdeadbeef as u32)))); __result };
        println!("{} {}", format!("{}", (*encoding_hex::encode_to_string(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let mut __recv_value = (*encoding_binary::LittleEndian.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv_value.uint16(b.clone()); __result }));

        // Execute deferred functions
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
}