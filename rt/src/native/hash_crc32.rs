//! hash/crc32's assembly. internal/cpu reports none of the instructions
//! it uses, so crc32 takes its portable tables and never calls these.

use crate::slice::Slice;

fn unreachable_asm(what: &str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::from_str(&format!(
        "go2rust: hash/crc32.{what} is assembly, which runs only when internal/cpu reports the instructions it uses"
    ))))
}

pub fn castagnoliSSE42(_crc: u32, _p: Slice<u8>) -> u32 {
    unreachable_asm("castagnoliSSE42")
}

pub fn castagnoliSSE42Triple(_crc_a: u32, _crc_b: u32, _crc_c: u32, _a: Slice<u8>, _b: Slice<u8>, _c: Slice<u8>, _rounds: u32) -> (u32, u32, u32) {
    unreachable_asm("castagnoliSSE42Triple")
}

pub fn ieeeCLMUL(_crc: u32, _p: Slice<u8>) -> u32 {
    unreachable_asm("ieeeCLMUL")
}

pub fn castagnoliUpdate(_crc: u32, _p: Slice<u8>) -> u32 {
    unreachable_asm("castagnoliUpdate")
}

pub fn ieeeUpdate(_crc: u32, _p: Slice<u8>) -> u32 {
    unreachable_asm("ieeeUpdate")
}
