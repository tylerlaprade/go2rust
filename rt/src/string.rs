//! Go strings: immutable byte sequences, UTF-8 or not.

use crate::slice::{Bound, Index};
use crate::mem::Zero;

/// A Go string: the address of its bytes and their number, laid out as
/// Go lays them out. Literals point at static bytes; other strings at
/// bytes on the collector's heap, which a substring shares.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GoString {
    p: *const u8,
    len: usize,
}

unsafe impl Send for GoString {}
unsafe impl Sync for GoString {}

/// The empty string, as a box that interface values holding an empty
/// string share (crate::iface::shared_box).
pub(crate) static EMPTY: GoString = GoString { p: std::ptr::NonNull::dangling().as_ptr(), len: 0 };

impl Zero for GoString {
    #[inline]
    fn zero() -> Self {
        GoString { p: std::ptr::NonNull::dangling().as_ptr(), len: 0 }
    }
}

impl Default for GoString {
    fn default() -> Self {
        Self::zero()
    }
}

impl GoString {
    /// A string literal.
    #[inline]
    pub const fn lit(s: &'static str) -> GoString {
        GoString { p: s.as_ptr(), len: s.len() }
    }

    /// A string literal that is not UTF-8.
    #[inline]
    pub const fn lit_bytes(b: &'static [u8]) -> GoString {
        GoString { p: b.as_ptr(), len: b.len() }
    }

    /// A new string holding a copy of `b`.
    pub fn from_bytes(b: &[u8]) -> GoString {
        if b.is_empty() {
            return GoString::zero();
        }
        let p = crate::gc::alloc_atomic(b.len());
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len()) };
        GoString { p, len: b.len() }
    }

    pub fn from_vec(v: Vec<u8>) -> GoString {
        if v.is_empty() {
            return GoString::zero();
        }
        GoString::from_bytes(&v)
    }

    pub fn from_str(s: &str) -> GoString {
        GoString::from_bytes(s.as_bytes())
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        if self.len == 0 {
            // A zero value in memory reflect zeroed has a null address.
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.p, self.len) }
    }

    #[inline]
    pub fn len(&self) -> isize {
        self.len as isize
    }

    /// `s[i]`.
    #[inline]
    pub fn byte_at(&self, i: impl Index) -> u8 {
        if i.at() < 0 || i.at() as usize >= self.len {
            crate::panic::index_out_of_range(i, self.len as isize)
        }
        unsafe { *self.p.add(i.at() as usize) }
    }

    /// `s[lo:hi]`, sharing the bytes.
    #[inline]
    pub fn part(&self, ends: impl crate::slice::Ends) -> GoString {
        let (lo, hi) = ends.ends();
        self.substr(lo, hi)
    }

    pub fn substr(&self, lo: impl Bound, hi: impl Bound) -> GoString {
        let len = self.len as isize;
        let (lo, hi, _) = crate::slice::slice_bounds(lo.at(), hi.at(), None, crate::slice::unsigned(lo, hi, None), len, len, true);
        // An empty result keeps the base address, as gc's slicing does.
        GoString { p: crate::slice::advance(self.p as *mut u8, lo, hi - lo), len: hi - lo }
    }

    /// `a + b`.
    pub fn concat(&self, o: &GoString) -> GoString {
        if self.len == 0 {
            return o.clone();
        }
        if o.len == 0 {
            return self.clone();
        }
        let len = self.len + o.len;
        let p = crate::gc::alloc_atomic(len);
        unsafe {
            std::ptr::copy_nonoverlapping(self.p, p, self.len);
            std::ptr::copy_nonoverlapping(o.p, p.add(self.len), o.len);
        }
        GoString { p, len }
    }

    /// The text for Rust's formatting machinery, invalid UTF-8 replaced.
    pub fn to_rust_lossy(&self) -> String {
        String::from_utf8_lossy(self.as_bytes()).into_owned()
    }

    /// The address of the bytes, for unsafe.StringData.
    pub fn data_ptr(&self) -> *const u8 {
        self.p
    }
}

impl PartialEq for GoString {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.len == o.len && (self.p == o.p || self.as_bytes() == o.as_bytes())
    }
}

impl Eq for GoString {}

impl From<&'static str> for GoString {
    #[inline(always)]
    fn from(text: &'static str) -> Self {
        Self::lit(text)
    }
}

impl PartialEq<&'static str> for GoString {
    #[inline]
    fn eq(&self, o: &&'static str) -> bool {
        *self == Self::lit(o)
    }
}

impl PartialEq<GoString> for &'static str {
    #[inline]
    fn eq(&self, o: &GoString) -> bool {
        GoString::lit(self) == *o
    }
}

impl PartialOrd<&'static str> for GoString {
    #[inline]
    fn partial_cmp(&self, o: &&'static str) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&Self::lit(o))
    }
}

impl PartialOrd<GoString> for &'static str {
    #[inline]
    fn partial_cmp(&self, o: &GoString) -> Option<std::cmp::Ordering> {
        GoString::lit(self).partial_cmp(o)
    }
}

impl PartialOrd for GoString {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.as_bytes().cmp(o.as_bytes()))
    }
}

impl Ord for GoString {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.as_bytes().cmp(o.as_bytes())
    }
}

impl std::hash::Hash for GoString {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.as_bytes().hash(h)
    }
}

impl std::fmt::Debug for GoString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.to_rust_lossy())
    }
}

#[cfg(any(windows, test))]
pub(crate) fn take_finished_characters(text: &mut Vec<u8>) -> Vec<u16> {
    let mut taken = 0;
    let mut finished = Vec::new();
    for chunk in text.utf8_chunks() {
        finished.extend(chunk.valid().encode_utf16());
        taken += chunk.valid().len();
        let unfinished = std::str::from_utf8(chunk.invalid()).is_err_and(|e| e.error_len().is_none());
        if unfinished && taken + chunk.invalid().len() == text.len() {
            break;
        }
        finished.extend(std::iter::repeat_n(char::REPLACEMENT_CHARACTER as u16, chunk.invalid().len()));
        taken += chunk.invalid().len();
    }
    text.drain(..taken);
    finished
}

/// Decodes the rune at the start of `b`, as `for range` over a string
/// does: an invalid encoding is U+FFFD of width one.
pub fn decode_rune(b: &[u8]) -> (i32, usize) {
    let n = b.len();
    if n == 0 {
        return (0xFFFD, 0);
    }
    let c0 = b[0];
    if c0 < 0x80 {
        return (c0 as i32, 1);
    }
    let bad = (0xFFFD, 1);
    let cont = |i: usize| -> Option<u32> {
        if i < n && b[i] & 0xC0 == 0x80 {
            Some((b[i] & 0x3F) as u32)
        } else {
            None
        }
    };
    if c0 & 0xE0 == 0xC0 {
        let Some(c1) = cont(1) else { return bad };
        let r = ((c0 & 0x1F) as u32) << 6 | c1;
        if r < 0x80 {
            return bad;
        }
        return (r as i32, 2);
    }
    if c0 & 0xF0 == 0xE0 {
        let (Some(c1), Some(c2)) = (cont(1), cont(2)) else { return bad };
        let r = ((c0 & 0x0F) as u32) << 12 | c1 << 6 | c2;
        if r < 0x800 || (0xD800..=0xDFFF).contains(&r) {
            return bad;
        }
        return (r as i32, 3);
    }
    if c0 & 0xF8 == 0xF0 {
        let (Some(c1), Some(c2), Some(c3)) = (cont(1), cont(2), cont(3)) else { return bad };
        let r = ((c0 & 0x07) as u32) << 18 | c1 << 12 | c2 << 6 | c3;
        if !(0x10000..=0x10FFFF).contains(&r) {
            return bad;
        }
        return (r as i32, 4);
    }
    bad
}

/// Appends the UTF-8 encoding of `r`, U+FFFD for an invalid one.
pub fn encode_rune(v: &mut Vec<u8>, r: i32) {
    let c = if r < 0 || r > 0x10FFFF || (0xD800..=0xDFFF).contains(&r) { 0xFFFD } else { r as u32 };
    let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
    let mut buf = [0u8; 4];
    v.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
}

/// `string(r)` of an integer.
pub fn from_rune(r: i64) -> GoString {
    let r = if r < i32::MIN as i64 || r > i32::MAX as i64 { 0xFFFD } else { r as i32 };
    let mut v = Vec::with_capacity(4);
    encode_rune(&mut v, r);
    GoString::from_vec(v)
}

/// `string(rs)` of a []rune.
pub fn from_runes(rs: &crate::slice::Slice<i32>) -> GoString {
    let mut v = Vec::new();
    for &r in rs.as_slice() {
        encode_rune(&mut v, r);
    }
    GoString::from_vec(v)
}

/// `[]rune(s)`.
pub fn to_runes(s: &GoString) -> crate::slice::Slice<i32> {
    let mut out = Vec::new();
    let mut b = s.as_bytes();
    while !b.is_empty() {
        let (r, n) = decode_rune(b);
        out.push(r);
        b = &b[n..];
    }
    crate::slice::Slice::from_vec(out)
}

/// unsafe.String: the `n` bytes at `p`.
pub fn from_raw(p: *mut u8, n: isize) -> GoString {
    // runtime.unsafestring's checks: n not negative, and the n bytes
    // within the address space.
    if n < 0 {
        crate::panic::runtime_error("unsafe.String: len out of range")
    }
    if n as usize > (p as usize).wrapping_neg() {
        if p.is_null() {
            crate::panic::runtime_error("unsafe.String: ptr is nil and len is not zero")
        }
        crate::panic::runtime_error("unsafe.String: len out of range")
    }
    if n == 0 {
        return GoString::zero();
    }
    // The string shares the bytes, as Go's does.
    GoString { p, len: n as usize }
}

/// unsafe.StringData: the address of the bytes.
pub fn data(s: &GoString) -> crate::mem::Ptr<u8> {
    if s.len() == 0 {
        return crate::mem::Ptr::zero();
    }
    crate::mem::Ptr::from_raw(s.data_ptr() as *mut u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_character_waits_for_its_last_byte() {
        let mut text = "a日".as_bytes()[..3].to_vec();
        assert_eq!(take_finished_characters(&mut text), [u16::from(b'a')]);
        assert_eq!(text, [0xe6, 0x97]);
        text.extend([0xa5, b'b']);
        assert_eq!(String::from_utf16(&take_finished_characters(&mut text)).unwrap(), "日b");
        assert!(text.is_empty());
    }

    #[test]
    fn a_byte_that_starts_no_character_is_one_replacement() {
        let mut text = vec![0xff, b'a', 0xe6, b'b', 0xe6, 0x97, b'c'];
        assert_eq!(String::from_utf16(&take_finished_characters(&mut text)).unwrap(), "\u{fffd}a\u{fffd}b\u{fffd}\u{fffd}c");
        assert!(text.is_empty());
    }
}
