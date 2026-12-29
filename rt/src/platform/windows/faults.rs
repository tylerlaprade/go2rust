use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_ILLEGAL_INSTRUCTION, EXCEPTION_IN_PAGE_ERROR, EXCEPTION_STACK_OVERFLOW};
use windows_sys::Win32::System::Diagnostics::Debug::{AddVectoredContinueHandler, AddVectoredExceptionHandler, CONTEXT, SetUnhandledExceptionFilter, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, EXCEPTION_RECORD, IMAGE_NT_HEADERS64};
use windows_sys::Win32::System::SystemServices::IMAGE_DOS_HEADER;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadStackLimits, TerminateProcess};

pub(crate) fn watch_for_faults() {
    static WATCHING: std::sync::Once = std::sync::Once::new();
    WATCHING.call_once(|| unsafe {
        assert!(!AddVectoredExceptionHandler(1, Some(faulted)).is_null(), "go2rust: cannot watch for faults");
        assert!(!AddVectoredContinueHandler(0, Some(unhandled_on_a_stack_of_the_pool)).is_null(), "go2rust: cannot watch for unhandled exceptions");
        SetUnhandledExceptionFilter(Some(unhandled));
    });
}

#[derive(Clone, Copy)]
pub(crate) struct Fault {
    pub(crate) address: usize,
}

impl Fault {
    pub(crate) fn is_of_a_nil_pointer(&self) -> bool {
        self.address < 0x1000
    }
}

unsafe extern "system" fn faulted(info: *mut EXCEPTION_POINTERS) -> i32 {
    let (record, interrupted) = unsafe { (&*(*info).ExceptionRecord, &mut *(*info).ContextRecord) };
    match record.ExceptionCode {
        EXCEPTION_STACK_OVERFLOW => overflowed(),
        EXCEPTION_ACCESS_VIOLATION | EXCEPTION_IN_PAGE_ERROR if crate::sched::runs_a_goroutine() && !crate::gc::this_thread_is_marking() && is_of_this_program(record.ExceptionAddress as usize) => {
            go_on_in_the_fault_handler(record, interrupted);
            EXCEPTION_CONTINUE_EXECUTION
        }
        _ => EXCEPTION_CONTINUE_SEARCH,
    }
}

unsafe extern "system" fn unhandled(info: *const EXCEPTION_POINTERS) -> i32 {
    let record = unsafe { &*(*info).ExceptionRecord };
    if is_a_library_s_question_about_the_processor(record) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    crate::panic::exception_outside_the_program(record.ExceptionCode)
}

unsafe extern "system" fn unhandled_on_a_stack_of_the_pool(info: *mut EXCEPTION_POINTERS) -> i32 {
    if !goes_on_in_the_fault_handler(unsafe { &*(*info).ContextRecord }) {
        unsafe { unhandled(info) };
    }
    EXCEPTION_CONTINUE_SEARCH
}

fn is_a_library_s_question_about_the_processor(record: &EXCEPTION_RECORD) -> bool {
    cfg!(target_arch = "aarch64") && record.ExceptionCode == EXCEPTION_ILLEGAL_INSTRUCTION && !is_of_this_program(record.ExceptionAddress as usize)
}

fn overflowed() -> ! {
    let (mut low, mut high) = (0, 0);
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
    let limit = unsafe { super::stack::stack_limit(super::stack::thread_block()) } as usize;
    if limit - low > super::stack::MOST_LEFT_BY_AN_OVERFLOW {
        super::end_without_memory();
    }
    crate::panic::stack_overflow()
}

pub(crate) fn exit_at_once(code: i32) -> ! {
    unsafe { TerminateProcess(GetCurrentProcess(), code as u32) };
    unreachable!("go2rust: a process that ended itself")
}

fn is_of_this_program(pc: usize) -> bool {
    unsafe extern "C" {
        static __ImageBase: IMAGE_DOS_HEADER;
    }
    let base = (&raw const __ImageBase) as usize;
    let headers = unsafe { &*((base + __ImageBase.e_lfanew as usize) as *const IMAGE_NT_HEADERS64) };
    (base..base + headers.OptionalHeader.SizeOfImage as usize).contains(&pc)
}

#[cfg(target_arch = "x86_64")]
fn go_on_in_the_fault_handler(record: &EXCEPTION_RECORD, interrupted: &mut CONTEXT) {
    interrupted.Rcx = record.ExceptionInformation[1] as u64;
    interrupted.R8 = interrupted.Rip + 1;
    interrupted.R9 = interrupted.Rsp;
    interrupted.Rax = after_a_fault as *const () as u64;
    interrupted.Rsp &= !15;
    interrupted.Rip = gort_after_a_fault as *const () as u64;
}

#[cfg(target_arch = "x86_64")]
fn goes_on_in_the_fault_handler(context: &CONTEXT) -> bool {
    context.Rip == gort_after_a_fault as *const () as u64
}

#[cfg(target_arch = "aarch64")]
fn goes_on_in_the_fault_handler(context: &CONTEXT) -> bool {
    context.Pc == gort_after_a_fault as *const () as u64
}

#[cfg(target_arch = "aarch64")]
fn go_on_in_the_fault_handler(record: &EXCEPTION_RECORD, interrupted: &mut CONTEXT) {
    let registers = unsafe { &mut interrupted.Anonymous.X };
    registers[0] = record.ExceptionInformation[1] as u64;
    registers[2] = interrupted.Pc + 1;
    registers[3] = interrupted.Sp;
    registers[5] = after_a_fault as *const () as u64;
    interrupted.Pc = gort_after_a_fault as *const () as u64;
}

extern "C-unwind" fn after_a_fault(address: usize) -> ! {
    crate::panic::end_if_in_a_lookup();
    crate::panic::faulted(Fault { address })
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
pub(super) unsafe extern "C-unwind" fn gort_after_a_fault() -> ! {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "push 0",
        "push r9",
        "push 0",
        "push 0",
        "push r8",
        ".seh_pushframe",
        "sub rsp, 40",
        ".seh_stackalloc 40",
        ".seh_endprologue",
        "call rax",
        "ud2",
        ".seh_endproc",
        this = sym gort_after_a_fault,
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
pub(super) unsafe extern "C-unwind" fn gort_after_a_fault() -> ! {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "stp x3, x2, [sp, #-16]!",
        ".seh_pushframe",
        "str x30, [sp, #-16]!",
        ".seh_save_reg_x x30, 16",
        ".seh_endprologue",
        "blr x5",
        "brk #1",
        ".seh_endproc",
        this = sym gort_after_a_fault,
    )
}
