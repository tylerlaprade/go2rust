//! internal/cpu's assembly: no processor feature is reported, so every
//! package takes its portable path. The processor's name is.

#[cfg(target_arch = "x86_64")]
pub fn cpuid(eax: u32, ecx: u32) -> (u32, u32, u32, u32) {
    const LAST_BASIC: u32 = 0;
    const LAST_EXTENDED: u32 = 0x8000_0000;
    match eax {
        LAST_BASIC => (1, 0, 0, 0),
        LAST_EXTENDED | 0x8000_0002..=0x8000_0004 => {
            let r = std::arch::x86_64::__cpuid_count(eax, ecx);
            (r.eax, r.ebx, r.ecx, r.edx)
        }
        _ => (0, 0, 0, 0),
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub fn cpuid(_eax: u32, _ecx: u32) -> (u32, u32, u32, u32) {
    (0, 0, 0, 0)
}

pub fn xgetbv() -> (u32, u32) {
    (0, 0)
}

pub fn getGOAMD64level() -> i32 {
    1
}

pub fn getisar0() -> u64 {
    0
}

pub fn getisar1() -> u64 {
    0
}

pub fn getpfr0() -> u64 {
    0
}

pub fn getMIDR() -> u64 {
    0
}

pub fn getsysctlbyname(_name: crate::slice::Slice<u8>) -> (i32, i32) {
    (0, 0)
}

pub fn sysctlbynameInt32(_name: crate::slice::Slice<u8>) -> (i32, i32) {
    (0, 0)
}

pub fn sysctlbynameBytes(_name: crate::slice::Slice<u8>, _out: crate::slice::Slice<u8>) -> i32 {
    0
}

#[cfg(windows)]
pub fn isProcessorFeaturePresent(feature: u32) -> bool {
    unsafe { windows_sys::Win32::System::Threading::IsProcessorFeaturePresent(feature) != 0 }
}
