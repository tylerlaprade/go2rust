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
