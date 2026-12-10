//! internal/bytealg: the functions Go writes in assembly.

use crate::slice::Slice;
use crate::string::GoString;

fn index_byte(b: &[u8], c: u8) -> i64 {
    b.iter().position(|&x| x == c).map(|i| i as i64).unwrap_or(-1)
}

fn index(a: &[u8], b: &[u8]) -> i64 {
    if b.is_empty() {
        return 0;
    }
    a.windows(b.len()).position(|w| w == b).map(|i| i as i64).unwrap_or(-1)
}

fn compare(a: &[u8], b: &[u8]) -> i64 {
    match a.cmp(b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

pub fn IndexByte(b: Slice<u8>, c: u8) -> i64 {
    index_byte(b.as_slice(), c)
}
pub fn IndexByteString(s: GoString, c: u8) -> i64 {
    index_byte(s.as_bytes(), c)
}
pub fn Count(b: Slice<u8>, c: u8) -> i64 {
    b.as_slice().iter().filter(|&&x| x == c).count() as i64
}
pub fn CountString(s: GoString, c: u8) -> i64 {
    s.as_bytes().iter().filter(|&&x| x == c).count() as i64
}
pub fn Compare(a: Slice<u8>, b: Slice<u8>) -> i64 {
    compare(a.as_slice(), b.as_slice())
}
pub fn Equal(a: Slice<u8>, b: Slice<u8>) -> bool {
    a.as_slice() == b.as_slice()
}
pub fn Index(a: Slice<u8>, b: Slice<u8>) -> i64 {
    index(a.as_slice(), b.as_slice())
}
pub fn IndexString(a: GoString, b: GoString) -> i64 {
    index(a.as_bytes(), b.as_bytes())
}

/// A byte slice of length and capacity n, its contents unspecified (here
/// zero).
pub fn MakeNoZero(n: i64) -> Slice<u8> {
    Slice::make(n, n)
}

pub fn abigen_runtime_cmpstring(a: GoString, b: GoString) -> i64 {
    compare(a.as_bytes(), b.as_bytes())
}

pub fn abigen_runtime_memequal(a: crate::mem::UPtr, b: crate::mem::UPtr, size: u64) -> bool {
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
