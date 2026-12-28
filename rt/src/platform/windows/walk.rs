use super::faults::gort_after_a_fault;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT, RtlCaptureContext, RtlLookupFunctionEntry, RtlVirtualUnwind, UNW_FLAG_NHANDLER};
use windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits;

#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT_UNWOUND_TO_CALL_AMD64 as UNWOUND_TO_CALL, IMAGE_RUNTIME_FUNCTION_ENTRY as Function};
#[cfg(target_arch = "aarch64")]
use windows_sys::Win32::System::Diagnostics::Debug::{CONTEXT_UNWOUND_TO_CALL_ARM64 as UNWOUND_TO_CALL, IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY as Function};

#[cfg(target_arch = "x86_64")]
type Address = u64;
#[cfg(target_arch = "aarch64")]
type Address = usize;

#[cfg(target_arch = "x86_64")]
fn place(at: &CONTEXT) -> (Address, usize) {
    (at.Rip, at.Rsp as usize)
}

#[cfg(target_arch = "aarch64")]
fn place(at: &CONTEXT) -> (Address, usize) {
    (at.Pc as usize, at.Sp as usize)
}

#[cfg(target_arch = "x86_64")]
fn inside_the_call(after: Address) -> Address {
    after
}

#[cfg(target_arch = "aarch64")]
fn inside_the_call(after: Address) -> Address {
    after.saturating_sub(4)
}

#[cfg(target_arch = "x86_64")]
unsafe fn return_from_leaf(at: &mut CONTEXT) {
    at.Rip = unsafe { *(at.Rsp as *const u64) };
    at.Rsp += 8;
}

#[cfg(target_arch = "aarch64")]
unsafe fn return_from_leaf(at: &mut CONTEXT) {
    at.Pc = unsafe { at.Anonymous.Anonymous.Lr };
}

pub(super) fn has_no_unwind_data(at: &CONTEXT) -> bool {
    unsafe { RtlLookupFunctionEntry(place(at).0, &mut 0, null_mut()) }.is_null()
}

#[repr(C, align(16))]
struct Registers(std::mem::MaybeUninit<CONTEXT>);

#[derive(Clone, Copy, PartialEq)]
enum Left {
    ByACall,
    ByAnInterruption,
    ByAFault,
}

pub(crate) fn collect() -> Vec<usize> {
    let mut registers = Registers(std::mem::MaybeUninit::uninit());
    let mut trace = Vec::with_capacity(32);
    let (mut low, mut high) = (0, 0);
    let at = unsafe {
        GetCurrentThreadStackLimits(&mut low, &mut high);
        RtlCaptureContext(registers.0.as_mut_ptr());
        registers.0.assume_init_mut()
    };
    let mut left = Left::ByACall;
    loop {
        let (pc, sp) = place(at);
        if pc == 0 || !(low..high).contains(&sp) {
            return trace;
        }
        trace.push(pc as usize - 1);
        let control = match left {
            Left::ByACall => inside_the_call(pc),
            Left::ByAnInterruption => pc,
            Left::ByAFault => pc - 1,
        };
        let mut image = 0;
        let function = unsafe { RtlLookupFunctionEntry(control, &mut image, null_mut()) };
        let was_interrupted = left != Left::ByACall;
        if function.is_null() {
            if !was_interrupted {
                return trace;
            }
            unsafe { return_from_leaf(at) };
            left = Left::ByACall;
        } else {
            if unsafe { gort_guarded(&mut Step { image, control, function, at }) } == FAULTED {
                return trace;
            }
            left = if at.ContextFlags & UNWOUND_TO_CALL != 0 {
                Left::ByACall
            } else if image as usize + unsafe { (*function).BeginAddress } as usize == gort_after_a_fault as *const () as usize {
                Left::ByAFault
            } else {
                Left::ByAnInterruption
            };
        }
        let next = place(at).1;
        if next < sp || next == sp && !was_interrupted {
            return trace;
        }
        low = next;
    }
}

#[repr(C)]
struct Step {
    image: Address,
    control: Address,
    function: *const Function,
    at: *mut CONTEXT,
}

unsafe extern "C" fn step(step: *mut Step) {
    let (mut handler, mut frame): (*mut c_void, _) = (null_mut(), 0);
    unsafe {
        let s = &*step;
        RtlVirtualUnwind(UNW_FLAG_NHANDLER, s.image, s.control, s.function, s.at, &mut handler, &mut frame, null_mut());
    }
}

const FAULTED: usize = 1;

unsafe extern "C" {
    fn gort_guarded(step: *mut Step) -> usize;
}

#[cfg(target_arch = "x86_64")]
std::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl gort_guarded",
    "gort_guarded:",
    ".seh_proc gort_guarded",
    "sub rsp, 40",
    ".seh_stackalloc 40",
    ".seh_endprologue",
    ".Lgort_guarded_from:",
    "call {step}",
    "nop",
    ".Lgort_guarded_to:",
    "xor eax, eax",
    "add rsp, 40",
    "ret",
    ".Lgort_guarded_faulted:",
    "mov eax, {faulted}",
    "add rsp, 40",
    "ret",
    ".seh_handler __C_specific_handler, @unwind, @except",
    ".seh_handlerdata",
    ".long 1",
    ".long .Lgort_guarded_from@IMGREL",
    ".long .Lgort_guarded_to@IMGREL",
    ".long 1",
    ".long .Lgort_guarded_faulted@IMGREL",
    ".text",
    ".seh_endproc",
    step = sym step,
    faulted = const FAULTED,
);

#[cfg(target_arch = "aarch64")]
std::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl gort_guarded",
    "gort_guarded:",
    ".seh_proc gort_guarded",
    "stp x29, x30, [sp, #-16]!",
    ".seh_save_fplr_x 16",
    "mov x29, sp",
    ".seh_set_fp",
    ".seh_endprologue",
    ".Lgort_guarded_from:",
    "bl {step}",
    "nop",
    ".Lgort_guarded_to:",
    "mov x0, #0",
    ".Lgort_guarded_leave:",
    ".seh_startepilogue",
    "ldp x29, x30, [sp], #16",
    ".seh_save_fplr_x 16",
    ".seh_endepilogue",
    "ret",
    ".Lgort_guarded_faulted:",
    "mov x0, #{faulted}",
    "b .Lgort_guarded_leave",
    ".seh_handler __C_specific_handler, @unwind, @except",
    ".seh_handlerdata",
    ".long 1",
    ".long .Lgort_guarded_from@IMGREL",
    ".long .Lgort_guarded_to@IMGREL",
    ".long 1",
    ".long .Lgort_guarded_faulted@IMGREL",
    ".text",
    ".seh_endproc",
    step = sym step,
    faulted = const FAULTED,
);

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc::{Sender, channel};

    static WALKED: Mutex<Option<Sender<Vec<usize>>>> = Mutex::new(None);

    unsafe extern "C-unwind" fn walk_here() -> ! {
        WALKED.lock().unwrap().take().unwrap().send(collect()).unwrap();
        loop {
            std::thread::park();
        }
    }

    #[unsafe(naked)]
    unsafe extern "C" fn stopped_at_a_store<const BELOW: usize>() {
        std::arch::naked_asm!(
            ".seh_proc {this}",
            "push rbx",
            ".seh_pushreg rbx",
            "sub rsp, 32",
            ".seh_stackalloc 32",
            ".seh_endprologue",
            "mov qword ptr [rsp + 8], 0",
            "lea r8, [rip + 2f + 1]",
            "mov r9, rsp",
            "lea rax, [rip + {walk_here}]",
            "jmp {after}",
            "2:",
            "mov byte ptr [rax - {below}], bl",
            "add rsp, 32",
            "pop rbx",
            "ret",
            ".seh_endproc",
            this = sym stopped_at_a_store::<BELOW>,
            walk_here = sym walk_here,
            after = sym gort_after_a_fault,
            below = const BELOW,
        )
    }

    #[test]
    fn a_store_whose_offset_reads_as_a_return_is_not_an_epilogue() {
        let walks = [stopped_at_a_store::<60>, stopped_at_a_store::<61>].map(|stop| {
            let (walked, walk) = channel();
            *WALKED.lock().unwrap() = Some(walked);
            std::thread::spawn(move || unsafe { stop() });
            walk.recv().unwrap()
        });
        assert_eq!(walks[0].len(), walks[1].len(), "{walks:x?}");
        assert!(walks[0].len() > 5, "{walks:x?}");
    }
}
