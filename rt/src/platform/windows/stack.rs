use crate::stack::{Sp, Stack};
use windows_sys::Win32::System::Memory::{VirtualAlloc, VirtualFree, MEM_COMMIT, MEM_DECOMMIT, PAGE_GUARD, PAGE_PROTECTION_FLAGS, PAGE_READWRITE};
use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};

pub const LEFT_FOR_AN_OVERFLOW: usize = 16 << 10;
pub(super) const MOST_LEFT_BY_AN_OVERFLOW: usize = 2 * LEFT_FOR_AN_OVERFLOW;

const STACK_BASE: usize = 0x8;
const STACK_LIMIT: usize = 0x10;
const LOWEST_ADDRESS: usize = 0x1478;
const GUARANTEED_BYTES: usize = 0x1748;

fn system() -> &'static SYSTEM_INFO {
    struct Info(SYSTEM_INFO);
    unsafe impl Send for Info {}
    unsafe impl Sync for Info {}
    static INFO: std::sync::OnceLock<Info> = std::sync::OnceLock::new();
    &INFO
        .get_or_init(|| {
            let mut info = SYSTEM_INFO::default();
            unsafe { GetSystemInfo(&mut info) };
            Info(info)
        })
        .0
}

pub(crate) fn page() -> usize {
    system().dwPageSize as usize
}

pub(crate) fn address_space() -> usize {
    1 << (usize::BITS - (system().lpMaximumApplicationAddress as usize).leading_zeros())
}

fn commit_as(base: *mut u8, len: usize, access: PAGE_PROTECTION_FLAGS) {
    if unsafe { VirtualAlloc(base.cast(), len, MEM_COMMIT, access) }.is_null() {
        super::end_without_memory();
    }
}

pub(crate) fn commit(base: *mut u8, len: usize) {
    commit_as(base, len, PAGE_READWRITE);
}

pub(crate) fn decommit(base: *mut u8, len: usize) {
    assert_ne!(unsafe { VirtualFree(base.cast(), len, MEM_DECOMMIT) }, 0, "go2rust: cannot give back a stack: {}", std::io::Error::last_os_error());
}

pub(crate) fn guard(_base: *mut u8, _len: usize) -> bool {
    true
}

fn guarded() -> usize {
    LEFT_FOR_AN_OVERFLOW + page()
}

pub(crate) fn open(top: *mut u8) -> *mut u8 {
    let limit = top.wrapping_sub(page());
    commit(limit, page());
    commit_as(limit.wrapping_sub(guarded()), guarded(), PAGE_READWRITE | PAGE_GUARD);
    limit
}

pub(crate) fn close(top: *mut u8, size: usize, limit: &mut *mut u8) {
    if !limit.is_null() {
        let low = limit.wrapping_sub(guarded()).max(top.wrapping_sub(size));
        decommit(low, top as usize - low as usize);
        *limit = std::ptr::null_mut();
    }
}

pub(crate) fn thread_block() -> *const u8 {
    let block;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        std::arch::asm!("mov {}, gs:[0x30]", out(reg) block, options(readonly, nostack, preserves_flags));
        #[cfg(target_arch = "aarch64")]
        std::arch::asm!("mov {}, x18", out(reg) block, options(nomem, nostack, preserves_flags));
    }
    block
}

pub(crate) unsafe fn stack_limit(thread_block: *const u8) -> *mut u8 {
    unsafe { thread_block.add(STACK_LIMIT).cast::<*mut u8>().read_volatile() }
}

#[cfg(target_arch = "x86_64")]
mod saved {
    pub const WORDS: usize = 36;
    pub const GUARANTEED_BYTES: usize = 0;
    pub const LOWEST_ADDRESS: usize = 1;
    pub const STACK_LIMIT: usize = 2;
    pub const STACK_BASE: usize = 3;
    pub const CONTROL: usize = 24;
    pub const ENTRY: usize = 27;
    pub const ARGUMENT: usize = 28;
    pub const RETURN: usize = 33;
    pub const DEFAULT_CONTROL: usize = 0x027F_0000_1F80;
}

#[cfg(target_arch = "aarch64")]
mod saved {
    pub const WORDS: usize = 26;
    pub const ARGUMENT: usize = 0;
    pub const ENTRY: usize = 1;
    pub const RETURN: usize = 11;
    pub const CONTROL: usize = 20;
    pub const STACK_BASE: usize = 21;
    pub const STACK_LIMIT: usize = 22;
    pub const LOWEST_ADDRESS: usize = 23;
    pub const GUARANTEED_BYTES: usize = 24;
    pub const DEFAULT_CONTROL: usize = 0;
}

pub(crate) fn prepare(stack: &Stack, entry: extern "C" fn(usize, usize) -> !, arg: usize) -> Sp {
    let mut frame = [0; saved::WORDS];
    frame[saved::STACK_BASE] = stack.top as usize;
    frame[saved::STACK_LIMIT] = stack.limit as usize;
    frame[saved::LOWEST_ADDRESS] = stack.top as usize - stack.size;
    frame[saved::GUARANTEED_BYTES] = LEFT_FOR_AN_OVERFLOW;
    frame[saved::CONTROL] = saved::DEFAULT_CONTROL;
    frame[saved::ENTRY] = entry as usize;
    frame[saved::ARGUMENT] = arg;
    frame[saved::RETURN] = gort_goroutine_start as *const () as usize;
    unsafe {
        let sp = stack.top.cast::<[usize; saved::WORDS]>().sub(1);
        sp.write(frame);
        sp.cast()
    }
}

pub(crate) unsafe fn deepest(_seen: Sp, left_at: Sp) -> Sp {
    unsafe { left_at.cast::<Sp>().add(saved::STACK_LIMIT).read() }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
pub(crate) unsafe extern "C" fn gort_switch(save: *mut Sp, to: Sp, msg: usize) -> usize {
    std::arch::naked_asm!(
        "push rbp",
        "push rbx",
        "push rdi",
        "push rsi",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "sub rsp, 168",
        "movaps [rsp], xmm6",
        "movaps [rsp + 16], xmm7",
        "movaps [rsp + 32], xmm8",
        "movaps [rsp + 48], xmm9",
        "movaps [rsp + 64], xmm10",
        "movaps [rsp + 80], xmm11",
        "movaps [rsp + 96], xmm12",
        "movaps [rsp + 112], xmm13",
        "movaps [rsp + 128], xmm14",
        "movaps [rsp + 144], xmm15",
        "stmxcsr [rsp + 160]",
        "fnstcw [rsp + 164]",
        "mov rax, gs:[0x30]",
        "push qword ptr [rax + {base}]",
        "push qword ptr [rax + {limit}]",
        "push qword ptr [rax + {lowest}]",
        "push qword ptr [rax + {guaranteed}]",
        "mov [rcx], rsp",
        "mov rsp, rdx",
        "pop qword ptr [rax + {guaranteed}]",
        "pop qword ptr [rax + {lowest}]",
        "pop qword ptr [rax + {limit}]",
        "pop qword ptr [rax + {base}]",
        "movaps xmm6, [rsp]",
        "movaps xmm7, [rsp + 16]",
        "movaps xmm8, [rsp + 32]",
        "movaps xmm9, [rsp + 48]",
        "movaps xmm10, [rsp + 64]",
        "movaps xmm11, [rsp + 80]",
        "movaps xmm12, [rsp + 96]",
        "movaps xmm13, [rsp + 112]",
        "movaps xmm14, [rsp + 128]",
        "movaps xmm15, [rsp + 144]",
        "ldmxcsr [rsp + 160]",
        "fldcw [rsp + 164]",
        "add rsp, 168",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rsi",
        "pop rdi",
        "pop rbx",
        "pop rbp",
        "mov rax, r8",
        "ret",
        base = const STACK_BASE,
        limit = const STACK_LIMIT,
        lowest = const LOWEST_ADDRESS,
        guaranteed = const GUARANTEED_BYTES,
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "sub rsp, 32",
        ".seh_stackalloc 32",
        ".seh_endprologue",
        "mov rcx, r12",
        "mov rdx, rax",
        "call r13",
        "ud2",
        ".seh_endproc",
        this = sym gort_goroutine_start,
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
pub(crate) unsafe extern "C" fn gort_switch(save: *mut Sp, to: Sp, msg: usize) -> usize {
    std::arch::naked_asm!(
        "sub sp, sp, #208",
        "stp x19, x20, [sp, #0]",
        "stp x21, x22, [sp, #16]",
        "stp x23, x24, [sp, #32]",
        "stp x25, x26, [sp, #48]",
        "stp x27, x28, [sp, #64]",
        "stp x29, x30, [sp, #80]",
        "stp d8, d9, [sp, #96]",
        "stp d10, d11, [sp, #112]",
        "stp d12, d13, [sp, #128]",
        "stp d14, d15, [sp, #144]",
        "mrs x9, fpcr",
        "ldr x10, [x18, #{base}]",
        "ldr x11, [x18, #{limit}]",
        "ldr x12, [x18, #{lowest}]",
        "ldr x13, [x18, #{guaranteed}]",
        "stp x9, x10, [sp, #160]",
        "stp x11, x12, [sp, #176]",
        "str x13, [sp, #192]",
        "mov x9, sp",
        "str x9, [x0]",
        "mov sp, x1",
        "ldp x9, x10, [sp, #160]",
        "ldp x11, x12, [sp, #176]",
        "ldr x13, [sp, #192]",
        "msr fpcr, x9",
        "str x10, [x18, #{base}]",
        "str x11, [x18, #{limit}]",
        "str x12, [x18, #{lowest}]",
        "str x13, [x18, #{guaranteed}]",
        "ldp x19, x20, [sp, #0]",
        "ldp x21, x22, [sp, #16]",
        "ldp x23, x24, [sp, #32]",
        "ldp x25, x26, [sp, #48]",
        "ldp x27, x28, [sp, #64]",
        "ldp x29, x30, [sp, #80]",
        "ldp d8, d9, [sp, #96]",
        "ldp d10, d11, [sp, #112]",
        "ldp d12, d13, [sp, #128]",
        "ldp d14, d15, [sp, #144]",
        "add sp, sp, #208",
        "mov x0, x2",
        "ret",
        base = const STACK_BASE,
        limit = const STACK_LIMIT,
        lowest = const LOWEST_ADDRESS,
        guaranteed = const GUARANTEED_BYTES,
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "mov x30, xzr",
        ".seh_nop",
        "stp x29, x30, [sp, #-16]!",
        ".seh_save_fplr_x 16",
        ".seh_endprologue",
        "mov x1, x0",
        "mov x0, x19",
        "blr x20",
        "brk #1",
        ".seh_endproc",
        this = sym gort_goroutine_start,
    )
}
