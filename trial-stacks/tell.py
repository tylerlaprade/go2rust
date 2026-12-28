import pathlib
import sys

path = pathlib.Path(sys.argv[1], "src/platform/windows/faults.rs")
text = path.read_text()
start = "unsafe extern \"system\" fn unhandled(info: *const EXCEPTION_POINTERS) -> i32 {\n"
assert text.count(start) == 1
text = text.replace(start, start + "    tell(info);\n") + '''
fn tell(info: *const EXCEPTION_POINTERS) {
    use windows_sys::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, VirtualQuery};
    let record = unsafe { &*(*info).ExceptionRecord };
    let context = unsafe { &*(*info).ContextRecord };
    #[cfg(target_arch = "x86_64")]
    let (sp, pc, wanted) = (context.Rsp as usize, context.Rip as usize, context.Rax as usize);
    #[cfg(target_arch = "aarch64")]
    let (sp, pc, wanted) = (context.Sp as usize, context.Pc as usize, unsafe { context.Anonymous.X[15] } as usize);
    let (mut low, mut top) = (0, 0);
    unsafe { GetCurrentThreadStackLimits(&mut low, &mut top) };
    let limit = unsafe { super::stack::stack_limit(super::stack::thread_block()) } as usize;
    let below = |p: usize| top as isize - p as isize;
    crate::print::write_fd(2, format!("TELL code {:#x} flags {:#x} info {:#x} below top {} pc {pc:#x} at {:#x}\\nTELL limit {} sp {} size {} wanted {wanted}\\n", record.ExceptionCode, record.ExceptionFlags, record.ExceptionInformation[0], below(record.ExceptionInformation[1]), record.ExceptionAddress as usize, below(limit), below(sp), below(low)).as_bytes());
    let mut at = low;
    while at < top {
        let mut found = MEMORY_BASIC_INFORMATION::default();
        if unsafe { VirtualQuery(at as *const _, &mut found, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
            break;
        }
        crate::print::write_fd(2, format!("TELL pages {} to {} state {:#x} protection {:#x}\\n", below(at), below(at + found.RegionSize), found.State, found.Protect).as_bytes());
        at += found.RegionSize;
    }
}
'''
path.write_text(text)
