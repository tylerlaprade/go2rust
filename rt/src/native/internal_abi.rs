//! internal/abi's functions declared without a body: the compiler's
//! intrinsics. The rest of the package is translated from its source.

use crate::iface::Iface;

/// A function's entry: here its code word, which stands for its code
/// (crate::func). reflect asks for its two stubs' (makeFuncStub,
/// methodValueCall) to start the function objects it makes; the runtime
/// notes which words those are, by the stubs' names, so that it knows
/// such an object when a call meets one (crate::func::REFLECT_STUBS).
pub fn FuncPCABI0(f: Iface) -> usize {
    let code = code_of(&f);
    if let Some(name) = crate::func::code_name(code) {
        let stub = if name.ends_with("::makeFuncStub") {
            Some(0)
        } else if name.ends_with("::methodValueCall") {
            Some(1)
        } else {
            None
        };
        if let (Some(i), true) = (stub, name.starts_with("go_reflect::")) {
            crate::func::REFLECT_STUBS[i].store(code, std::sync::atomic::Ordering::Relaxed);
        }
    }
    code
}

pub fn FuncPCABIInternal(f: Iface) -> usize {
    code_of(&f)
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
