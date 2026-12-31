use std::collections::VecDeque;
use std::ffi::c_void;
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::io::{AsHandle, AsRawHandle, OwnedHandle};
use std::ptr;

const CTRL_Z: u8 = 0x1A;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleMode(console: *mut c_void, mode: *mut u32) -> i32;
    fn ReadConsoleW(
        console: *mut c_void,
        buffer: *mut c_void,
        length: u32,
        read: *mut u32,
        control: *const c_void,
    ) -> i32;
}

pub enum Stdin {
    File(File),
    Console(Console),
}

impl Stdin {
    pub fn open() -> io::Result<Self> {
        let handle = io::stdin().as_handle().try_clone_to_owned()?;
        let mut mode = 0;
        let is_console = unsafe { GetConsoleMode(handle.as_raw_handle(), &raw mut mode) } != 0;
        Ok(if is_console {
            Self::Console(Console {
                handle,
                bytes: VecDeque::new(),
            })
        } else {
            Self::File(File::from(handle))
        })
    }

    pub fn read_byte(&mut self) -> io::Result<Option<u8>> {
        match self {
            Self::File(file) => {
                let mut byte = [0];
                let read = file.read(&mut byte)?;
                Ok((read != 0).then_some(byte[0]))
            }
            Self::Console(console) => console.read_byte(),
        }
    }
}

pub struct Console {
    handle: OwnedHandle,
    bytes: VecDeque<u8>,
}

impl Console {
    fn read_byte(&mut self) -> io::Result<Option<u8>> {
        if self.bytes.is_empty() {
            let mut units = Vec::new();
            units.extend(self.read_unit()?);
            if units.iter().any(|unit| (0xD800..0xE000).contains(unit)) {
                units.extend(self.read_unit()?);
            }
            self.bytes.extend(String::from_utf16_lossy(&units).bytes());
        }
        Ok(self.bytes.pop_front().filter(|byte| *byte != CTRL_Z))
    }

    fn read_unit(&self) -> io::Result<Option<u16>> {
        let mut unit = 0_u16;
        let mut read = 0;
        let succeeded = unsafe {
            ReadConsoleW(
                self.handle.as_raw_handle(),
                (&raw mut unit).cast(),
                1,
                &raw mut read,
                ptr::null(),
            )
        };
        if succeeded == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((read != 0).then_some(unit))
    }
}

pub fn in_go_case(text: &str) -> &str {
    text
}
