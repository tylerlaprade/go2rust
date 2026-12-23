use std::ffi::c_void;
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};

/// Writes `b` to file descriptor `fd` with no buffering, as Go's os
/// package and print builtins do.
pub fn write_fd(fd: i32, b: &[u8]) -> isize {
    let mut f = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(fd) });
    match f.write_all(b) {
        Ok(()) => b.len() as isize,
        Err(e) => -(e.raw_os_error().unwrap_or(5) as isize),
    }
}

/// A thread the collector knows.
pub struct Thread(libc::pthread_t);

pub(crate) fn spawn(stack: usize, arg: *mut c_void) -> Thread {
    let mut attr = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
    let mut t: libc::pthread_t = 0;
    unsafe {
        libc::pthread_attr_init(attr.as_mut_ptr());
        libc::pthread_attr_setstacksize(attr.as_mut_ptr(), stack);
        let err = libc::pthread_create(&mut t, attr.as_ptr(), crate::gc::start, arg);
        libc::pthread_attr_destroy(attr.as_mut_ptr());
        if err != 0 {
            panic!("go2rust: cannot start a thread: error {err}");
        }
    }
    Thread(t)
}

impl Thread {
    /// Waits for the thread to finish.
    pub fn join(self) {
        unsafe {
            libc::pthread_join(self.0, std::ptr::null_mut());
        }
    }

    /// Lets the thread finish on its own.
    pub fn detach(self) {
        unsafe {
            libc::pthread_detach(self.0);
        }
    }
}

pub(crate) struct Wake {
    reader: PipeReader,
    writer: PipeWriter,
}

impl Wake {
    pub(crate) fn new() -> std::io::Result<Wake> {
        let (reader, writer) = std::io::pipe()?;
        if unsafe { libc::fcntl(writer.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Wake { reader, writer })
    }

    pub(crate) fn fd(&self) -> RawFd {
        self.reader.as_raw_fd()
    }

    pub(crate) fn wake(&self) {
        let _ = (&self.writer).write(&[1]);
    }

    pub(crate) fn wait(&self) {
        let _ = (&self.reader).read(&mut [0; 64]);
    }
}

/// A write to a closed pipe on standard output or error kills the
/// program with SIGPIPE, as Go's does. Rust starts with SIGPIPE ignored,
/// so the default action comes back first.
pub fn sigpipe() {
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        libc::kill(libc::getpid(), libc::SIGPIPE);
    }
    std::process::exit(2)
}

pub fn debug_write(fd: usize, p: crate::mem::UPtr, n: i32) -> i32 {
    match unsafe { libc::write(fd as i32, p.p as *const std::ffi::c_void, n as usize) } {
        -1 => -crate::native::errno(),
        r => r as i32,
    }
}

pub(crate) fn reserve(len: usize) -> *mut u8 {
    let p = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE, -1, 0) };
    if p == libc::MAP_FAILED { std::ptr::null_mut() } else { p.cast() }
}

pub(crate) fn commit(_base: *mut u8, _len: usize) {}

pub(crate) fn set_signal(sig: u32, action: super::Disposition) {
    let handler = match action {
        super::Disposition::Catch => crate::native::os_signal::caught as *const () as usize,
        super::Disposition::Default => libc::SIG_DFL,
        super::Disposition::Ignore => libc::SIG_IGN,
    };
    unsafe { libc::signal(sig as i32, handler) };
}

pub(crate) fn inherited_ignore(sig: u32) -> bool {
    let mut old = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    unsafe { libc::sigaction(sig as i32, std::ptr::null(), old.as_mut_ptr()) == 0 && old.assume_init().sa_sigaction == libc::SIG_IGN }
}
