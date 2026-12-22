//! crypto/x509/internal/macos's calls of the Security and CoreFoundation
//! frameworks.

pub fn syscall(f: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, f1: f64) -> usize {
    unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(usize, usize, usize, usize, usize, f64) -> usize>(f)(a1, a2, a3, a4, a5, f1) }
}
