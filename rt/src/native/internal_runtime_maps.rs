use crate::abi::AbiType;
use crate::types::Uintptr;
use crate::mem::{Ptr, UPtr};

pub fn fatal(s: crate::string::GoString) {
    super::fatal(&s)
}

pub fn rand() -> u64 {
    super::rand64()
}

pub fn typedmemmove<T>(typ: Ptr<T>, dst: UPtr, src: UPtr) {
    super::reflect::typedmemmove(typ, dst, src)
}

pub fn typedmemclr<T>(typ: Ptr<T>, ptr: UPtr) {
    super::reflect::typedmemclr(typ, ptr)
}

pub fn newarray<T>(typ: Ptr<T>, n: isize) -> UPtr {
    super::runtime::newarray(typ, n)
}

pub fn newobject<T>(typ: Ptr<T>) -> UPtr {
    newarray(typ, 1)
}

pub fn bootstrapRand() -> u64 {
    super::rand64()
}

pub fn typeString<T>(typ: Ptr<T>) -> crate::string::GoString {
    crate::string::GoString::from_str(&super::reflect::type_string(unsafe { &*(typ.raw() as *const AbiType) }))
}

pub fn checkMasksAndShiftsAlignment() -> bool {
    true
}

pub fn memHashAES(_p: UPtr, _h: Uintptr, _s: Uintptr) -> Uintptr {
    no_aes()
}

pub fn memHash32AES(_k: u32, _h: Uintptr) -> Uintptr {
    no_aes()
}

pub fn memHash64AES(_k: u64, _h: Uintptr) -> Uintptr {
    no_aes()
}

fn no_aes() -> ! {
    super::fatal(&crate::string::GoString::lit("go2rust: a map's hash used AES instructions"))
}

pub fn errNilAssign() -> crate::go::error {
    super::runtime::assignment_to_a_nil_map()
}
