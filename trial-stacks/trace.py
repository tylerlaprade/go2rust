import pathlib
import sys

root = pathlib.Path(sys.argv[1], "src")
changes = sys.argv[2:]


def change(path, old, new):
    p = root / path
    t = p.read_text()
    assert t.count(old) >= 1, (path, old)
    p.write_text(t.replace(old, new))


stack = root / "platform/windows/stack.rs"
stack.write_text(stack.read_text() + '''
pub(crate) const EVENTS: usize = 4096;
pub(crate) static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub(crate) static mut RING: [(&str, u32, usize, usize, usize, usize, usize, usize); EVENTS] = [("", 0, 0, 0, 0, 0, 0, 0); EVENTS];

#[inline(never)]
pub(crate) fn trace(what: &'static str, about: usize) {
    let here = 0u8;
    let block = thread_block();
    let read = |at: usize| unsafe { block.add(at).cast::<usize>().read_volatile() };
    let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let i = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % EVENTS;
    unsafe { RING[i] = (what, id, &here as *const u8 as usize, read(STACK_BASE), read(STACK_LIMIT), read(LOWEST_ADDRESS), read(GUARANTEED_BYTES), about) };
}

pub(crate) fn tell_events() {
    let next = NEXT.load(std::sync::atomic::Ordering::SeqCst);
    let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
    let mut told = 0;
    for n in (next.saturating_sub(EVENTS)..next).rev() {
        let (what, thread, sp, base, limit, lowest, guaranteed, about) = unsafe { RING[n % EVENTS] };
        let wrong = !(lowest..=base).contains(&limit) || !(limit..=base).contains(&sp);
        crate::print::write_fd(2, format!("TELL event {n} {what} {} base {base:#x} sp -{:#x} limit {}{:#x} lowest -{:#x} guaranteed {guaranteed:#x} about {about:#x}{}\\n", if thread == id { "this" } else { "other" }, base.wrapping_sub(sp), if limit > base { "+" } else { "-" }, base.abs_diff(limit), base.wrapping_sub(lowest), if wrong { " WRONG" } else { "" }).as_bytes());
        told += 1;
        if told > 45 {
            break;
        }
    }
}
''')
windows = root / "platform/windows.rs"
windows.write_text(windows.read_text() + "\npub(crate) use stack::{tell_events, trace};\n")
faults = root / "platform/windows/faults.rs"
t = faults.read_text()
marker = "    let mut at = low;\n    while at < top {\n"
assert t.count(marker) == 1
t = t.replace(marker, "    super::tell_events();\n" + marker)
start = "unsafe extern \"system\" fn faulted(info: *mut EXCEPTION_POINTERS) -> i32 {\n"
assert t.count(start) == 1
t = t.replace(start, start + "    super::trace(\"exception\", unsafe { (*(*info).ExceptionRecord).ExceptionCode } as usize);\n")
faults.write_text(t)
change("stack.rs", "    let r = gort_switch(&mut (*from).sp, (*to).sp, msg);\n", "    crate::platform::trace(\"leaves for\", (*to).top as usize);\n    let r = gort_switch(&mut (*from).sp, (*to).sp, msg);\n    crate::platform::trace(\"is back\", (*from).top as usize);\n")
change("stack.rs", "extern \"C\" fn begin(ctx: usize, msg: usize) -> ! {\n", "extern \"C\" fn begin(ctx: usize, msg: usize) -> ! {\n    crate::platform::trace(\"begins\", ctx);\n")
change("stack.rs", "    pub fn release(self, deepest: *const u8) {\n", "    pub fn release(self, deepest: *const u8) {\n        crate::platform::trace(\"releases\", self.top as usize);\n")
change("platform/windows/stack.rs", "    let limit = limit_of_an_opened(stack);\n" if "third" in changes else "    let limit = top.wrapping_sub(page());\n", "    let limit = limit_of_an_opened(stack);\n    trace(\"opens\", stack.top as usize);\n" if "third" in changes else "    let limit = top.wrapping_sub(page());\n    trace(\"opens\", top as usize);\n")
change("landing.rs", "        unsafe { gort_land(self.0.get().cast()) }\n", "        crate::platform::trace(\"lands\", 0);\n        unsafe { gort_land(self.0.get().cast()) }\n")
change("landing.rs", "            LANDED => None,\n", "            LANDED => {\n                crate::platform::trace(\"has landed\", 0);\n                None\n            }\n")
change("lines/debug.rs", "        learn(&mut known, pcs, ", "        crate::platform::trace(\"looks up\", 0);\n        let walk = std::backtrace::Backtrace::force_capture();\n        crate::platform::trace(\"has walked\", 0);\n        std::hint::black_box(&walk);\n        learn(&mut known, pcs, ")
if "reset" in changes:
    change("stack.rs", "if self.limit.is_null() { Stack { limit: crate::platform::open(self.top), ..self } } else { self }", "Stack { limit: crate::platform::open(self.top), ..self }")
if "unguaranteed" in changes:
    change("platform/windows/threads.rs", "assert_ne!(unsafe { SetThreadStackGuarantee(&mut (super::LEFT_FOR_AN_OVERFLOW as u32)) }, 0,", "assert_ne!(1, 0,")
