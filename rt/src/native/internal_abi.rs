//! internal/abi's functions declared without a body: the compiler's
//! intrinsics. The rest of the package is translated from its source.

use std::cell::Cell;

use crate::func::Func;
use crate::iface::Iface;
use crate::types::Uintptr;

this_thread! {
    static TRAMPOLINE_TO: Cell<usize> = const { Cell::new(0) };
}

pub fn trampoline(f: *const u8) {
    TRAMPOLINE_TO.set(f as usize);
}

pub fn float_from_c(Uintptr(function): Uintptr, Uintptr(first): Uintptr, Uintptr(second): Uintptr) -> f64 {
    unsafe { std::mem::transmute::<usize, unsafe extern "C-unwind" fn(usize, usize) -> f64>(function)(first, second) }
}

/// A function's entry: here its code word, which stands for its code
/// (crate::func). reflect asks for its two stubs' (makeFuncStub,
/// methodValueCall) to start the function objects it makes; the runtime
/// notes which words those are, by the stubs' names, so that it knows
/// such an object when a call meets one (crate::func::REFLECT_STUBS).
pub fn FuncPCABI0(f: Iface) -> Uintptr {
    let code = code_of(&f);
    if let Some(name) = crate::func::code_name(code) {
        if name.ends_with("_trampoline") {
            return Uintptr(trampoline_to(&f));
        }
    }
    note_reflect_stub(code);
    Uintptr(code)
}

fn note_reflect_stub(code: usize) {
    let Some(name) = crate::func::code_name(code).and_then(|n| n.strip_prefix("go_reflect::")) else { return };
    let stubs = ["makeFuncStub", "methodValueCall", "embeddedIfaceMethStub"];
    if let Some(i) = stubs.iter().position(|s| name.rsplit("::").next() == Some(s)) {
        crate::func::REFLECT_STUBS[i].store(code, std::sync::atomic::Ordering::Relaxed);
    }
}

fn trampoline_to(f: &Iface) -> usize {
    f.assert_ok::<Func<dyn Fn() + Send + Sync>>().0.get()();
    TRAMPOLINE_TO.get()
}

pub fn FuncPCABIInternal(f: Iface) -> Uintptr {
    let code = code_of(&f);
    note_reflect_stub(code);
    Uintptr(code)
}

/// The code word of the function value an interface holds.
fn code_of(f: &Iface) -> usize {
    let t = f.ty().filter(|t| t.kind == crate::iface::Kind::Func).unwrap_or_else(|| crate::panic::go_panic(Iface::new(crate::string::GoString::lit("go2rust: abi.FuncPCABI0 of a value that is not a function"))));
    let _ = t;
    // A function type is direct: the data word is the value, the object's
    // address, whose first word is the code.
    let obj = f.w as *const usize;
    if obj.is_null() {
        return 0;
    }
    // SAFETY: a function value's object.
    let code = unsafe { *obj };
    crate::func::note_code(code);
    code
}
