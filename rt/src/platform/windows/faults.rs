use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_ILLEGAL_INSTRUCTION, EXCEPTION_IN_PAGE_ERROR, EXCEPTION_STACK_OVERFLOW};
use windows_sys::Win32::System::Diagnostics::Debug::{AddVectoredContinueHandler, AddVectoredExceptionHandler, CONTEXT, RtlRestoreContext, SetUnhandledExceptionFilter, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, EXCEPTION_RECORD, IMAGE_NT_HEADERS64};
use windows_sys::Win32::System::SystemServices::IMAGE_DOS_HEADER;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadStackLimits, TerminateProcess};

pub(crate) struct FaultStack;

impl FaultStack {
    pub(crate) fn of_this_thread() -> Self {
        static WATCHING: std::sync::Once = std::sync::Once::new();
        WATCHING.call_once(|| unsafe {
            assert!(!AddVectoredExceptionHandler(1, Some(faulted)).is_null(), "go2rust: cannot watch for faults");
            assert!(!AddVectoredContinueHandler(0, Some(unhandled_on_a_stack_of_the_pool)).is_null(), "go2rust: cannot watch for unhandled exceptions");
            SetUnhandledExceptionFilter(Some(unhandled));
        });
        Self
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Fault {
    exception: i32,
    pub(crate) code: usize,
    pub(crate) address: usize,
    pub(crate) pc: usize,
}

impl Fault {
    pub(crate) fn name(&self) -> impl std::fmt::Display {
        let exception = self.exception;
        std::fmt::from_fn(move |to| write!(to, "{exception:#x}"))
    }

    pub(crate) fn is_of_a_nil_pointer(&self) -> bool {
        self.address < 0x1000
    }
}

pub(crate) fn nil_pointer_signal(writes: bool) -> &'static str {
    if writes { "0xc0000005 code=0x1" } else { "0xc0000005 code=0x0" }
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
    let (record, interrupted) = unsafe { (&*(*info).ExceptionRecord, &mut *(*info).ContextRecord) };
    if is_a_library_s_question_about_the_processor(record) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let [first, second] = [record.ExceptionInformation[0], record.ExceptionInformation[1]];
    let pc = record.ExceptionAddress as usize;
    if super::walk::has_no_unwind_data(interrupted) && jump_to_the_report(interrupted, [record.ExceptionCode as u32 as usize, first, second, pc]) {
        unsafe { RtlRestoreContext(interrupted, std::ptr::null()) };
    }
    report(record.ExceptionCode, first, second, pc)
}

extern "C-unwind" fn report(exception: i32, first: usize, second: usize, pc: usize) -> ! {
    crate::panic::exception_outside_the_program(exception, [first, second], pc)
}

#[cfg(target_arch = "x86_64")]
const DIRECTION_FLAG: u32 = 0x400;

#[cfg(target_arch = "x86_64")]
fn jump_to_the_report(interrupted: &mut CONTEXT, [exception, first, second, pc]: [usize; 4]) -> bool {
    if interrupted.Rsp % 16 != 8 {
        return false;
    }
    interrupted.Rcx = exception as u64;
    interrupted.Rdx = first as u64;
    interrupted.R8 = second as u64;
    interrupted.R9 = pc as u64;
    interrupted.Rip = report as *const () as u64;
    interrupted.EFlags &= !DIRECTION_FLAG;
    true
}

#[cfg(target_arch = "aarch64")]
fn jump_to_the_report(interrupted: &mut CONTEXT, arguments: [usize; 4]) -> bool {
    unsafe { interrupted.Anonymous.X[..4].copy_from_slice(&arguments.map(|a| a as u64)) };
    interrupted.Pc = report as *const () as u64;
    true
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
    let (mut low, mut top) = (0, 0);
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut top) };
    let limit = unsafe { super::stack::stack_limit(super::stack::thread_block()) } as usize;
    if limit - low > super::stack::MOST_LEFT_BY_AN_OVERFLOW {
        super::end_without_memory();
    }
    crate::panic::start_crash();
    crate::panic::print_stack_overflow(low, top);
    exit_at_once(2)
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
    interrupted.Rdx = record.ExceptionInformation[0] as u64;
    interrupted.R8 = interrupted.Rip + 1;
    interrupted.R9 = interrupted.Rsp;
    interrupted.R10 = record.ExceptionCode as u32 as u64;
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
    registers[1] = record.ExceptionInformation[0] as u64;
    registers[2] = interrupted.Pc + 1;
    registers[3] = interrupted.Sp;
    registers[4] = record.ExceptionCode as u32 as u64;
    registers[5] = after_a_fault as *const () as u64;
    interrupted.Pc = gort_after_a_fault as *const () as u64;
}

extern "C-unwind" fn after_a_fault(address: usize, code: usize, after_pc: usize, exception: i32) -> ! {
    let fault = Fault { exception, code, address, pc: after_pc - 1 };
    crate::panic::end_if_in_a_lookup(fault);
    crate::panic::faulted(fault)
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
        "mov r9, r10",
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
        "mov x3, x4",
        "blr x5",
        "brk #1",
        ".seh_endproc",
        this = sym gort_after_a_fault,
    )
}
