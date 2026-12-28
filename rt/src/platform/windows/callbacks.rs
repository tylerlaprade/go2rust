pub(crate) const MOST: usize = 2000;

#[cfg(target_arch = "x86_64")]
const ENTRY: usize = 16;
#[cfg(target_arch = "aarch64")]
const ENTRY: usize = 8;

extern "C" {
    fn gort_callback_entries();
}

#[cfg(target_arch = "x86_64")]
std::arch::global_asm!(
    ".balign {entry}",
    ".globl gort_callback_entries",
    "gort_callback_entries:",
    ".rept {most}",
    ".balign {entry}",
    "lea r11, [rip]",
    "jmp {called}",
    ".endr",
    entry = const ENTRY,
    most = const MOST,
    called = sym called_from_an_entry,
);

#[cfg(target_arch = "aarch64")]
std::arch::global_asm!(
    ".balign {entry}",
    ".globl gort_callback_entries",
    "gort_callback_entries:",
    ".rept {most}",
    "adr x9, .",
    "b {called}",
    ".endr",
    entry = const ENTRY,
    most = const MOST,
    called = sym called_from_an_entry,
);

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "system-unwind" fn called_from_an_entry() {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "mov [rsp + 8], rcx",
        "mov [rsp + 16], rdx",
        "mov [rsp + 24], r8",
        "mov [rsp + 32], r9",
        "sub rsp, 40",
        ".seh_stackalloc 40",
        ".seh_endprologue",
        "mov rcx, r11",
        "lea rdx, [rsp + 48]",
        "call {called_at}",
        "add rsp, 40",
        "ret",
        ".seh_endproc",
        this = sym called_from_an_entry,
        called_at = sym called_at,
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "system-unwind" fn called_from_an_entry() {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "stp x29, x30, [sp, #-80]!",
        ".seh_save_fplr_x 80",
        "mov x29, sp",
        ".seh_set_fp",
        ".seh_endprologue",
        "stp x0, x1, [sp, #16]",
        "stp x2, x3, [sp, #32]",
        "stp x4, x5, [sp, #48]",
        "stp x6, x7, [sp, #64]",
        "mov x0, x9",
        "add x1, sp, #16",
        "bl {called_at}",
        ".seh_startepilogue",
        "ldp x29, x30, [sp], #80",
        ".seh_save_fplr_x 80",
        ".seh_endepilogue",
        "ret",
        ".seh_endproc",
        this = sym called_from_an_entry,
        called_at = sym called_at,
    )
}

unsafe extern "system-unwind" fn called_at(at: usize, words: *const usize) -> usize {
    let entry = (at - gort_callback_entries as *const () as usize) / ENTRY;
    unsafe { crate::native::called_back(entry, words) }
}

pub(crate) fn entry(i: usize) -> usize {
    assert!(i < MOST);
    gort_callback_entries as *const () as usize + i * ENTRY
}
