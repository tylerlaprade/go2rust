use crate::abi::AbiType;
use crate::mem::{Ptr, UPtr, Zero};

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
    let t = unsafe { &*(typ.raw() as *const AbiType) };
    let size = t.size_.checked_mul(n.max(0) as usize).unwrap_or_else(|| crate::panic::plain_runtime_error("go2rust: an allocation too large"));
    if size > 0 && t.ptr_bytes == 0 {
        return UPtr { p: crate::gc::alloc_no_pointers::<u8>(size) };
    }
    super::reflect::unsafe_NewArray(typ, n)
}

pub fn newobject<T>(typ: Ptr<T>) -> UPtr {
    newarray(typ, 1)
}

pub fn mapKeyError<T>(typ: Ptr<T>, key: UPtr) -> crate::go::error {
    let t = unsafe { &*(typ.raw() as *const crate::abi::MapType) };
    if t.flags & crate::abi::MAP_HASH_MIGHT_PANIC != 0 {
        (t.hasher.get())(key, 0);
    }
    Zero::zero()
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

pub fn memHashAES(_p: UPtr, _h: usize, _s: usize) -> usize {
    no_aes()
}

pub fn memHash32AES(_k: u32, _h: usize) -> usize {
    no_aes()
}

pub fn memHash64AES(_k: u64, _h: usize) -> usize {
    no_aes()
}

fn no_aes() -> ! {
    super::fatal(&crate::string::GoString::lit("go2rust: a map's hash used AES instructions"))
}
