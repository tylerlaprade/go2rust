//! The builtin print and println, and raw writes to the standard files.

use std::io::Write;
use std::mem::ManuallyDrop;
use std::os::unix::io::FromRawFd;

use crate::iface::{Iface, Kind};
use crate::num::{C128, C64};
use crate::string::GoString;

/// Writes `b` to file descriptor `fd` with no buffering, as Go's os
/// package and print builtins do.
pub fn write_fd(fd: i32, b: &[u8]) -> isize {
    let mut f = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(fd) });
    match f.write_all(b) {
        Ok(()) => b.len() as isize,
        Err(e) => -(e.raw_os_error().unwrap_or(5) as isize),
    }
}

/// Nothing is buffered; kept for callers that flush before exiting.
pub fn flush_stdout() {}

/// One operand of print or println.
pub trait Printable {
    fn print_to(&self, out: &mut Vec<u8>);
}

macro_rules! printable_int {
    ($($t:ty),*) => { $(impl Printable for $t { fn print_to(&self, out: &mut Vec<u8>) { out.extend_from_slice(self.to_string().as_bytes()) } })* };
}
printable_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl Printable for bool {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(if *self { b"true" } else { b"false" })
    }
}

impl Printable for f64 {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(print_float(*self).as_bytes())
    }
}

impl Printable for f32 {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(print_float(*self as f64).as_bytes())
    }
}

impl Printable for C128 {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.push(b'(');
        self.re.print_to(out);
        self.im.print_to(out);
        out.extend_from_slice(b"i)");
    }
}

impl Printable for C64 {
    fn print_to(&self, out: &mut Vec<u8>) {
        C128 { re: self.re as f64, im: self.im as f64 }.print_to(out)
    }
}

impl Printable for GoString {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.as_bytes())
    }
}

impl<T> Printable for crate::mem::Ptr<T> {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(format!("{:#x}", self.raw() as usize).as_bytes())
    }
}

impl<T> Printable for crate::slice::Slice<T> {
    fn print_to(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(format!("[{}/{}]{:#x}", self.len(), self.cap(), self.data().raw() as usize).as_bytes())
    }
}

impl Printable for Iface {
    fn print_to(&self, out: &mut Vec<u8>) {
        let t = self.t.map(|t| t as *const _ as usize).unwrap_or(0);
        out.extend_from_slice(format!("({:#x},{:#x})", t, self.data_ptr() as usize).as_bytes())
    }
}

/// println of a non-empty interface: its itab's address and its data
/// word, as gc's printiface prints them.
impl Printable for crate::iface::NonEmpty {
    fn print_to(&self, out: &mut Vec<u8>) {
        let t = self.tab.map(|t| t as *const _ as usize).unwrap_or(0);
        out.extend_from_slice(format!("({:#x},{:#x})", t, self.data_ptr() as usize).as_bytes())
    }
}

/// runtime.printfloat: `+1.500000e+000`.
pub fn print_float(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v + v == v && v > 0.0 {
        return "+Inf".into();
    }
    if v + v == v && v < 0.0 {
        return "-Inf".into();
    }
    const N: usize = 7;
    let mut buf = [0u8; N + 7];
    buf[0] = b'+';
    let mut e: i32 = 0;
    let mut v = v;
    if v == 0.0 {
        if (1.0 / v) < 0.0 {
            buf[0] = b'-';
        }
    } else {
        if v < 0.0 {
            v = -v;
            buf[0] = b'-';
        }
        while v >= 10.0 {
            e += 1;
            v /= 10.0;
        }
        while v < 1.0 {
            e -= 1;
            v *= 10.0;
        }
        let mut h = 5.0;
        for _ in 0..N {
            h /= 10.0;
        }
        v += h;
        if v >= 10.0 {
            e += 1;
            v /= 10.0;
        }
    }
    for i in 0..N {
        let s = v as i64;
        buf[i + 2] = (s as u8).wrapping_add(b'0');
        v -= s as f64;
        v *= 10.0;
    }
    buf[1] = buf[2];
    buf[2] = b'.';
    buf[N + 2] = b'e';
    buf[N + 3] = b'+';
    if e < 0 {
        e = -e;
        buf[N + 3] = b'-';
    }
    buf[N + 4] = (e / 100) as u8 + b'0';
    buf[N + 5] = (e / 10 % 10) as u8 + b'0';
    buf[N + 6] = (e % 10) as u8 + b'0';
    String::from_utf8_lossy(&buf).into_owned()
}

/// `print(args...)` or `println(args...)`, written to standard error.
pub fn print(args: &[&dyn Printable], ln: bool) {
    let mut out = Vec::new();
    for (i, a) in args.iter().enumerate() {
        if ln && i > 0 {
            out.push(b' ');
        }
        a.print_to(&mut out);
    }
    if ln {
        out.push(b'\n');
    }
    write_fd(2, &out);
}

/// How the runtime prints a value of a predeclared kind in a panic
/// message, or None for other kinds.
pub fn print_value(v: &Iface) -> Option<String> {
    let t = v.t?;
    let a = v.val_opt()?;
    let mut out = Vec::new();
    match t.kind {
        Kind::Bool => a.downcast_ref::<bool>()?.print_to(&mut out),
        Kind::Int => a.downcast_ref::<isize>()?.print_to(&mut out),
        Kind::Int64 => a.downcast_ref::<i64>()?.print_to(&mut out),
        Kind::Int8 => a.downcast_ref::<i8>()?.print_to(&mut out),
        Kind::Int16 => a.downcast_ref::<i16>()?.print_to(&mut out),
        Kind::Int32 => a.downcast_ref::<i32>()?.print_to(&mut out),
        Kind::Uint | Kind::Uintptr => a.downcast_ref::<usize>()?.print_to(&mut out),
        Kind::Uint64 => a.downcast_ref::<u64>()?.print_to(&mut out),
        Kind::Uint8 => a.downcast_ref::<u8>()?.print_to(&mut out),
        Kind::Uint16 => a.downcast_ref::<u16>()?.print_to(&mut out),
        Kind::Uint32 => a.downcast_ref::<u32>()?.print_to(&mut out),
        Kind::Float64 => a.downcast_ref::<f64>()?.print_to(&mut out),
        Kind::Float32 => a.downcast_ref::<f32>()?.print_to(&mut out),
        Kind::Complex128 => a.downcast_ref::<C128>()?.print_to(&mut out),
        Kind::Complex64 => a.downcast_ref::<C64>()?.print_to(&mut out),
        Kind::String => a.downcast_ref::<GoString>()?.print_to(&mut out),
        _ => return None,
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

/// Function values, maps and channels print as their addresses, as Go's
/// print does.
fn print_addr(a: usize, out: &mut Vec<u8>) {
    out.extend_from_slice(format!("{:#x}", a).as_bytes())
}

impl<F: ?Sized> Printable for crate::func::Func<F> {
    fn print_to(&self, out: &mut Vec<u8>) {
        print_addr(self.addr(), out)
    }
}

impl<K, V> Printable for crate::map::Map<K, V> {
    fn print_to(&self, out: &mut Vec<u8>) {
        print_addr(self.addr(), out)
    }
}

impl<T, const D: u8> Printable for crate::chan::Chan<T, D> {
    fn print_to(&self, out: &mut Vec<u8>) {
        print_addr(self.addr(), out)
    }
}

impl Printable for crate::mem::UPtr {
    fn print_to(&self, out: &mut Vec<u8>) {
        print_addr(self.p as usize, out)
    }
}

/// A value of a type parameter's type, which println prints as it would
/// print a value of the type argument: by the kind of its type.
pub struct Dyn(pub Iface);

impl Printable for Dyn {
    fn print_to(&self, out: &mut Vec<u8>) {
        let Some(t) = self.0.t else {
            return self.0.print_to(out);
        };
        let p = self.0.value_addr();
        // SAFETY: an interface's data word points to a value of its
        // dynamic type, which has the layout of the kind's Rust type.
        unsafe {
            match t.kind {
                Kind::Bool => (*(p as *const bool)).print_to(out),
                Kind::Int | Kind::Int64 => (*(p as *const i64)).print_to(out),
                Kind::Int8 => (*(p as *const i8)).print_to(out),
                Kind::Int16 => (*(p as *const i16)).print_to(out),
                Kind::Int32 => (*(p as *const i32)).print_to(out),
                Kind::Uint | Kind::Uint64 | Kind::Uintptr => (*(p as *const u64)).print_to(out),
                Kind::Uint8 => (*(p as *const u8)).print_to(out),
                Kind::Uint16 => (*(p as *const u16)).print_to(out),
                Kind::Uint32 => (*(p as *const u32)).print_to(out),
                Kind::Float32 => (*(p as *const f32)).print_to(out),
                Kind::Float64 => (*(p as *const f64)).print_to(out),
                Kind::Complex64 => (*(p as *const C64)).print_to(out),
                Kind::Complex128 => (*(p as *const C128)).print_to(out),
                Kind::String => (*(p as *const GoString)).print_to(out),
                // One word, the address Go prints.
                Kind::Pointer | Kind::UnsafePointer | Kind::Chan | Kind::Map | Kind::Func => print_addr(*(p as *const usize), out),
                Kind::Slice => (*(p as *const crate::slice::Slice<u8>)).print_to(out),
                _ => self.0.print_to(out),
            }
        }
    }
}
