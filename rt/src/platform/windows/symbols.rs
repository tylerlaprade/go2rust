use std::ffi::CStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Once;
use windows_sys::Win32::Foundation::{HANDLE, HMODULE};
use windows_sys::Win32::System::Diagnostics::Debug::SYMOPT_DEFERRED_LOADS;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

type GetOptions = unsafe extern "system" fn() -> u32;
type SetOptions = unsafe extern "system" fn(u32) -> u32;
type Initialize = unsafe extern "system" fn(HANDLE, *const u16, i32) -> i32;
type GetSearchPath = unsafe extern "system" fn(HANDLE, *mut u16, u32) -> i32;
type SetSearchPath = unsafe extern "system" fn(HANDLE, *const u16) -> i32;

const LONGEST_SEARCH_PATH: usize = 32768;

pub(crate) fn look_for_symbols_beside_the_program() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if let Some(folder) = std::env::current_exe().ok().as_deref().and_then(Path::parent) {
            unsafe { add_to_search_path(folder) };
        }
    });
}

unsafe fn add_to_search_path(folder: &Path) -> Option<()> {
    let dbghelp = LoadLibraryExW(windows_sys::w!("dbghelp.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dbghelp.is_null() {
        return None;
    }
    let get_options: GetOptions = std::mem::transmute(function(dbghelp, c"SymGetOptions")?);
    let set_options: SetOptions = std::mem::transmute(function(dbghelp, c"SymSetOptions")?);
    let initialize: Initialize = std::mem::transmute(function(dbghelp, c"SymInitializeW")?);
    let get_search_path: GetSearchPath = std::mem::transmute(function(dbghelp, c"SymGetSearchPathW")?);
    let set_search_path: SetSearchPath = std::mem::transmute(function(dbghelp, c"SymSetSearchPathW")?);
    let this_process = GetCurrentProcess();
    set_options(get_options() | SYMOPT_DEFERRED_LOADS);
    initialize(this_process, null(), 1);
    let mut path = vec![0; LONGEST_SEARCH_PATH];
    get_search_path(this_process, path.as_mut_ptr(), LONGEST_SEARCH_PATH as u32);
    path.truncate(path.iter().position(|unit| *unit == 0)?);
    path.push(u16::from(b';'));
    path.extend(folder.as_os_str().encode_wide());
    path.push(0);
    set_search_path(this_process, path.as_ptr());
    Some(())
}

unsafe fn function(library: HMODULE, name: &CStr) -> Option<unsafe extern "system" fn() -> isize> {
    GetProcAddress(library, name.as_ptr().cast())
}
