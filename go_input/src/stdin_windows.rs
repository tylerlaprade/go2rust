use std::collections::VecDeque;
use std::ffi::c_void;
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::io::{AsHandle, AsRawHandle, OwnedHandle};
use std::ptr;
use std::sync::{Mutex, PoisonError};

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
            Self::Console(Console { handle })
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
}

struct Unread {
    half_pair: Option<u16>,
    bytes: VecDeque<u8>,
}

static UNREAD: Mutex<Unread> = Mutex::new(Unread {
    half_pair: None,
    bytes: VecDeque::new(),
});

impl Unread {
    fn push(&mut self, c: char) {
        self.bytes.extend(c.encode_utf8(&mut [0; 4]).bytes());
    }

    fn add(&mut self, unit: Option<u16>) {
        let half = self.half_pair.take();
        let pair = half
            .zip(unit)
            .and_then(|(half, unit)| char::decode_utf16([half, unit]).next()?.ok());
        if let Some(c) = pair {
            self.push(c);
            return;
        }
        if half.is_some() {
            self.push(char::REPLACEMENT_CHARACTER);
        }
        if let Some(unit) = unit {
            match char::from_u32(u32::from(unit)) {
                Some(c) => self.push(c),
                None => self.half_pair = Some(unit),
            }
        }
    }
}

impl Console {
    fn read_byte(&self) -> io::Result<Option<u8>> {
        let mut unread = UNREAD.lock().unwrap_or_else(PoisonError::into_inner);
        while unread.bytes.is_empty() {
            let unit = self.read_unit()?;
            unread.add(unit);
            if unit.is_none() {
                break;
            }
        }
        Ok(unread.bytes.pop_front().filter(|byte| *byte != CTRL_Z))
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
