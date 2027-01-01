#[cfg(target_arch = "x86_64")]
pub fn cpuid(leaf: u32, part: u32) -> (u32, u32, u32, u32) {
    let r = std::arch::x86_64::__cpuid_count(leaf, part);
    (r.eax, r.ebx, r.ecx, r.edx)
}

#[cfg(target_arch = "x86_64")]
pub fn xgetbv() -> (u32, u32) {
    let (low, high);
    unsafe { std::arch::asm!("xgetbv", in("ecx") 0, out("eax") low, out("edx") high, options(nomem, nostack, preserves_flags)) };
    (low, high)
}

#[cfg(target_arch = "aarch64")]
macro_rules! register {
    ($name:ident, $register:literal) => {
        pub fn $name() -> u64 {
            let value;
            unsafe { std::arch::asm!(concat!("mrs {}, ", $register), out(reg) value, options(nomem, nostack, preserves_flags)) };
            value
        }
    };
}

#[cfg(target_arch = "aarch64")]
register!(getisar0, "S3_0_C0_C6_0");
#[cfg(target_arch = "aarch64")]
register!(getisar1, "S3_0_C0_C6_1");
#[cfg(target_arch = "aarch64")]
register!(getpfr0, "S3_0_C0_C4_0");
#[cfg(target_arch = "aarch64")]
register!(getzfr0, "S3_0_C0_C4_4");

pub fn runtime_getAuxv() -> crate::Slice<crate::Uintptr> {
    #[cfg(target_os = "linux")]
    if let Ok(bytes) = std::fs::read("/proc/self/auxv") {
        let words: Vec<usize> = bytes.chunks_exact(size_of::<usize>()).map(|word| usize::from_ne_bytes(word.try_into().unwrap())).collect();
        let pairs = words.chunks_exact(2).take_while(|pair| pair[0] != 0);
        return crate::Slice::from_vec(pairs.flatten().map(|&word| crate::Uintptr(word)).collect());
    }
    crate::mem::Zero::zero()
}
