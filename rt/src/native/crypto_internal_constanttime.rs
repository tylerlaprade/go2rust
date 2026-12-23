#[inline]
pub fn boolToUint8(b: bool) -> u8 {
    std::hint::black_box(b) as u8
}
