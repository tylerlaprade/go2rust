use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::os::windows::io::AsRawHandle;
use std::process::Stdio;
use std::sync::{Mutex, MutexGuard, Once, PoisonError};

pub const END_OF_INPUT: &str = "\u{1a}\r";
pub const ENTER: &str = "\r";

const KEY_EVENT: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct KeyEvent {
    kind: u16,
    down: i32,
    repeat: u16,
    key: u16,
    scan: u16,
    character: u16,
    modifiers: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn AllocConsole() -> i32;
    fn FreeConsole() -> i32;
    fn WriteConsoleInputW(
        console: *mut c_void,
        events: *const KeyEvent,
        length: u32,
        written: *mut u32,
    ) -> i32;
    fn FlushConsoleInputBuffer(console: *mut c_void) -> i32;
}

static CONSOLE: Once = Once::new();
static TURN: Mutex<()> = Mutex::new(());

pub struct Terminal {
    keyboard: File,
    _turn: MutexGuard<'static, ()>,
}

impl Terminal {
    pub fn open() -> Self {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        CONSOLE.call_once(|| unsafe {
            FreeConsole();
            assert_ne!(AllocConsole(), 0);
        });
        let keyboard = OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONIN$")
            .expect("a console");
        assert_ne!(
            unsafe { FlushConsoleInputBuffer(keyboard.as_raw_handle()) },
            0
        );
        Self {
            keyboard,
            _turn: turn,
        }
    }

    pub fn stdin(&self) -> Stdio {
        self.keyboard.try_clone().expect("a second handle").into()
    }

    pub fn press(&self, keys: &str) {
        self.press_units(&keys.encode_utf16().collect::<Vec<_>>());
    }

    pub fn press_units(&self, units: &[u16]) {
        let events: Vec<KeyEvent> = units
            .iter()
            .copied()
            .flat_map(|character| {
                [1, 0].map(|down| KeyEvent {
                    kind: KEY_EVENT,
                    down,
                    repeat: 1,
                    key: 0,
                    scan: 0,
                    character,
                    modifiers: 0,
                })
            })
            .collect();
        let length = u32::try_from(events.len()).expect("few keys");
        let mut written = 0;
        let succeeded = unsafe {
            WriteConsoleInputW(
                self.keyboard.as_raw_handle(),
                events.as_ptr(),
                length,
                &raw mut written,
            )
        };
        assert!(succeeded != 0 && written == length);
    }
}
