use std::ffi::{c_char, c_int, c_void};
use std::fs::File;
use std::io::Write;
use std::os::fd::{FromRawFd, OwnedFd};
use std::process::Stdio;
use std::ptr;

pub const END_OF_INPUT: &str = "\u{4}";
pub const ENTER: &str = "\n";

#[link(name = "util")]
unsafe extern "C" {
    fn openpty(
        keyboard: *mut c_int,
        terminal: *mut c_int,
        name: *mut c_char,
        settings: *mut c_void,
        size: *mut c_void,
    ) -> c_int;
}

pub struct Terminal {
    keyboard: File,
    terminal: OwnedFd,
}

impl Terminal {
    pub fn open() -> Self {
        let (mut keyboard, mut terminal) = (-1, -1);
        unsafe {
            let opened = openpty(
                &raw mut keyboard,
                &raw mut terminal,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            assert_eq!(opened, 0);
            Self {
                keyboard: File::from_raw_fd(keyboard),
                terminal: OwnedFd::from_raw_fd(terminal),
            }
        }
    }

    pub fn stdin(&self) -> Stdio {
        self.terminal.try_clone().expect("a second handle").into()
    }

    pub fn press(&self, keys: &str) {
        (&self.keyboard)
            .write_all(keys.as_bytes())
            .expect("an open terminal");
    }
}
