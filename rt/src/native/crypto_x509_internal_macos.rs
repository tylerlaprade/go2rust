//! crypto/x509/internal/macos's calls of the Security and CoreFoundation
//! frameworks.

pub fn syscall(crate::Uintptr(f): crate::Uintptr, crate::Uintptr(a1): crate::Uintptr, crate::Uintptr(a2): crate::Uintptr, crate::Uintptr(a3): crate::Uintptr, crate::Uintptr(a4): crate::Uintptr, crate::Uintptr(a5): crate::Uintptr, f1: f64) -> crate::Uintptr {
    crate::Uintptr(unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(usize, usize, usize, usize, usize, f64) -> usize>(f)(a1, a2, a3, a4, a5, f1) })
}
