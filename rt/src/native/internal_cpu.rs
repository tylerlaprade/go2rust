//! internal/cpu's assembly: no processor feature is reported, so every
//! package takes its portable path.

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
