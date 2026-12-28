#[cfg(target_arch = "x86_64")]
pub fn cpuid(eax: u32, ecx: u32) -> (u32, u32, u32, u32) {
    let said = std::arch::x86_64::__cpuid_count(eax, ecx);
    (said.eax, said.ebx, said.ecx, said.edx)
}

#[cfg(target_arch = "x86_64")]
pub fn xgetbv() -> (u32, u32) {
    let (eax, edx): (u32, u32);
    unsafe { std::arch::asm!("xgetbv", in("ecx") 0, out("eax") eax, out("edx") edx, options(nomem, nostack, preserves_flags)) };
    (eax, edx)
}

#[cfg(target_arch = "aarch64")]
macro_rules! system_registers {
    ($(pub fn $function:ident = $register:literal;)*) => {
        $(pub fn $function() -> u64 {
            let held: u64;
            unsafe { std::arch::asm!(concat!("mrs {}, ", $register), out(reg) held, options(nomem, nostack, preserves_flags)) };
            held
        })*
    };
}

#[cfg(target_arch = "aarch64")]
system_registers! {
    pub fn getisar0 = "ID_AA64ISAR0_EL1";
    pub fn getisar1 = "ID_AA64ISAR1_EL1";
    pub fn getpfr0 = "ID_AA64PFR0_EL1";
    pub fn getzfr0 = "S3_0_C0_C4_4";
}
