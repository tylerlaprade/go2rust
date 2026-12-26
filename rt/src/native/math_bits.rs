//! math/bits' functions that Go's compiler turns into instructions, and its errors.

use crate::go::error;

pub fn divideError() -> error {
    crate::panic::runtime_error_value("integer divide by zero").to()
}

pub fn overflowError() -> error {
    crate::panic::runtime_error_value("integer overflow").to()
}

#[inline]
pub fn TrailingZeros(x: usize) -> isize {
    x.trailing_zeros() as isize
}

#[inline]
pub fn Len(x: usize) -> isize {
    (usize::BITS - x.leading_zeros()) as isize
}

#[inline]
pub fn OnesCount(x: usize) -> isize {
    ones(x as u64)
}

#[inline]
pub fn TrailingZeros8(x: u8) -> isize {
    x.trailing_zeros() as isize
}

#[inline]
pub fn Len8(x: u8) -> isize {
    (u8::BITS - x.leading_zeros()) as isize
}

#[inline]
pub fn OnesCount8(x: u8) -> isize {
    ones(x as u64)
}

#[inline]
pub fn TrailingZeros16(x: u16) -> isize {
    x.trailing_zeros() as isize
}

#[inline]
pub fn Len16(x: u16) -> isize {
    (u16::BITS - x.leading_zeros()) as isize
}

#[inline]
pub fn OnesCount16(x: u16) -> isize {
    ones(x as u64)
}

#[inline]
pub fn TrailingZeros32(x: u32) -> isize {
    x.trailing_zeros() as isize
}

#[inline]
pub fn Len32(x: u32) -> isize {
    (u32::BITS - x.leading_zeros()) as isize
}

#[inline]
pub fn OnesCount32(x: u32) -> isize {
    ones(x as u64)
}

#[inline]
pub fn TrailingZeros64(x: u64) -> isize {
    x.trailing_zeros() as isize
}

#[inline]
pub fn Len64(x: u64) -> isize {
    (u64::BITS - x.leading_zeros()) as isize
}

#[inline]
pub fn OnesCount64(x: u64) -> isize {
    ones(x as u64)
}

#[cfg(not(target_arch = "x86_64"))]
#[inline]
fn ones(x: u64) -> isize {
    x.count_ones() as isize
}

#[cfg(target_arch = "x86_64")]
#[inline]
fn ones(x: u64) -> isize {
    if !std::arch::is_x86_feature_detected!("popcnt") {
        return x.count_ones() as isize;
    }
    let count: u64;
    unsafe {
        std::arch::asm!("popcnt {0}, {0}", inout(reg) x => count, options(pure, nomem, nostack));
    }
    count as isize
}

#[inline]
pub fn Mul64(x: u64, y: u64) -> (u64, u64) {
    let product = x as u128 * y as u128;
    ((product >> 64) as u64, product as u64)
}

#[inline]
pub fn Add64(x: u64, y: u64, carry: u64) -> (u64, u64) {
    let (sum, first) = x.overflowing_add(y);
    let (sum, second) = sum.overflowing_add((carry != 0) as u64);
    (sum, (first | second) as u64)
}

#[inline]
pub fn Sub64(x: u64, y: u64, borrow: u64) -> (u64, u64) {
    let (difference, first) = x.overflowing_sub(y);
    let (difference, second) = difference.overflowing_sub((borrow != 0) as u64);
    (difference, (first | second) as u64)
}
