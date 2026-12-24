use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;
use std::mem::size_of;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use std::sync::atomic::{AtomicU32, Ordering};
pub static GC_PHASE: AtomicU32 = AtomicU32::new(0);
pub static GC_THREAD: AtomicU32 = AtomicU32::new(0);
pub static LOCK: AtomicU32 = AtomicU32::new(0);
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::{Debug::*, ToolHelp::*};
use windows_sys::Win32::System::Threading::*;

pub fn start() {
    unsafe {
        let monitor = CreateThread(null(), 0, Some(sample), null(), 0, null_mut());
        assert!(!monitor.is_null());
        CloseHandle(monitor);
    }
}

unsafe extern "system" fn sample(_: *mut std::ffi::c_void) -> u32 {
    Sleep(7000);
    for module in [b"ntdll.dll\0".as_slice(), b"kernelbase.dll\0", b"kernel32.dll\0", b"ucrtbase.dll\0"] {
        let base = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(module.as_ptr());
        eprintln!("module {} {:x}", String::from_utf8_lossy(&module[..module.len()-1]), base as usize);
    }
    let process = GetCurrentProcess();
    if SymInitialize(process, null(), 1) == 0 {
        eprintln!("SymInitialize failed: {}", std::io::Error::last_os_error());
        return 1;
    }
    for (i, delay) in [(1,8000),(2,85000),(3,45000),(4,12000),(5,0)] {
        eprintln!("snapshot {i} base {:x} gc {} gc thread {} switch lock {}", GetModuleHandleW(null()) as usize, GC_PHASE.load(Ordering::Relaxed), GC_THREAD.load(Ordering::Relaxed), LOCK.load(Ordering::Relaxed));
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return 1;
        }
        let mut entry = THREADENTRY32::default();
        entry.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut next = Thread32First(snapshot, &mut entry);
        while next != 0 {
            if entry.th32OwnerProcessID == GetCurrentProcessId()
                && entry.th32ThreadID != GetCurrentThreadId()
            {
                frames(entry.th32ThreadID);
            }
            next = Thread32Next(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        Sleep(delay);
    }
    0
}

#[repr(align(16))]
struct Registers(CONTEXT);

unsafe fn frames(id: u32) {
    let process = GetCurrentProcess();
    let thread = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id);
    if thread.is_null() {
        return;
    }
    let mut cpu = 0;
    QueryThreadCycleTime(thread, &mut cpu);
    eprintln!("thread {id} cycles {cpu}");
    let mut registers = Registers(CONTEXT::default());
    let context = &mut registers.0;
    context.ContextFlags = CONTEXT_FULL_AMD64;
    let mut pcs = [0u64; 64];
    if SuspendThread(thread) != u32::MAX {
        if GetThreadContext(thread, context) != 0 {
            for pc in &mut pcs {
                if context.Rip == 0 || context.Rsp == 0 {
                    break;
                }
                *pc = context.Rip;
                let mut base = 0;
                let entry = RtlLookupFunctionEntry(context.Rip, &mut base, null_mut());
                if entry.is_null() {
                    context.Rip = (context.Rsp as *const u64).read_unaligned();
                    context.Rsp += 8;
                } else {
                    let mut handler = null_mut();
                    let mut frame = 0;
                    RtlVirtualUnwind(0, base, context.Rip, entry, context, &mut handler, &mut frame, null_mut());
                }
            }
        }
        ResumeThread(thread);
    }
    CloseHandle(thread);
    let mut info = SYMBOL_INFO_PACKAGE::default();
    info.si.SizeOfStruct = size_of::<SYMBOL_INFO>() as u32;
    info.si.MaxNameLen = 2000;
    for pc in pcs {
        if pc == 0 {
            break;
        }
        let mut offset = 0;
        if SymFromAddr(process, pc, &mut offset, &mut info.si) == 0 {
            eprintln!("  {pc:x} module+{:x}", pc - SymGetModuleBase64(process, pc));
        } else {
            let name = std::slice::from_raw_parts(info.si.Name.as_ptr().cast(), info.si.NameLen as usize);
            eprintln!("  {}+{offset:x}", String::from_utf8_lossy(name));
        }
    }
}
