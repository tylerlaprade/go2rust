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
