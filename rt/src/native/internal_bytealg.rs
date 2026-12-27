//! internal/bytealg: the functions Go writes in assembly.

use crate::slice::Slice;
use crate::string::GoString;

fn index_byte(b: &[u8], c: u8) -> isize {
    b.iter().position(|&x| x == c).map(|i| i as isize).unwrap_or(-1)
}

fn last_index_byte(b: &[u8], c: u8) -> isize {
    b.iter().rposition(|&x| x == c).map(|i| i as isize).unwrap_or(-1)
}

fn index(a: &[u8], b: &[u8]) -> isize {
    if b.is_empty() {
        return 0;
    }
    a.windows(b.len()).position(|w| w == b).map(|i| i as isize).unwrap_or(-1)
}

fn compare(a: &[u8], b: &[u8]) -> isize {
    match a.cmp(b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

pub fn IndexByte(b: Slice<u8>, c: u8) -> isize {
    index_byte(b.as_slice(), c)
}
pub fn IndexByteString(s: GoString, c: u8) -> isize {
    index_byte(s.as_bytes(), c)
}
pub fn LastIndexByte(b: Slice<u8>, c: u8) -> isize {
    last_index_byte(b.as_slice(), c)
}
pub fn LastIndexByteString(s: GoString, c: u8) -> isize {
    last_index_byte(s.as_bytes(), c)
}
pub fn Count(b: Slice<u8>, c: u8) -> isize {
    b.as_slice().iter().filter(|&&x| x == c).count() as isize
}
pub fn CountString(s: GoString, c: u8) -> isize {
    s.as_bytes().iter().filter(|&&x| x == c).count() as isize
}
pub fn Compare(a: Slice<u8>, b: Slice<u8>) -> isize {
    compare(a.as_slice(), b.as_slice())
}
pub fn Equal(a: Slice<u8>, b: Slice<u8>) -> bool {
    a.as_slice() == b.as_slice()
}
pub fn Index(a: Slice<u8>, b: Slice<u8>) -> isize {
    index(a.as_slice(), b.as_slice())
}
pub fn IndexString(a: GoString, b: GoString) -> isize {
    index(a.as_bytes(), b.as_bytes())
}

/// A byte slice of length and capacity n, its contents unspecified (here
/// zero).
pub fn MakeNoZero(n: isize) -> Slice<u8> {
    Slice::make(n, n)
}

pub fn abigen_runtime_cmpstring(a: GoString, b: GoString) -> isize {
    compare(a.as_bytes(), b.as_bytes())
}

pub fn abigen_runtime_memequal(a: crate::mem::UPtr, b: crate::mem::UPtr, crate::Uintptr(size): crate::Uintptr) -> bool {
    if size == 0 {
        return true;
    }
    unsafe { std::slice::from_raw_parts(a.p, size as usize) == std::slice::from_raw_parts(b.p, size as usize) }
}

pub fn abigen_runtime_memequal_varlen(_a: crate::mem::UPtr, _b: crate::mem::UPtr) -> bool {
    // A closure's context holds the size, which the Rust here has no
    // record of.
    crate::panic::go_panic(crate::iface::Iface::new(GoString::lit("go2rust: memequal_varlen is not supported")))
}
