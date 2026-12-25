#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[macro_export]
macro_rules! linked_entries {
    ($section:literal, $name:ident: [$t:ty; $n:expr] = $entries:expr) => {
        #[used]
        #[cfg_attr(target_os = "linux", link_section = $section)]
        #[cfg_attr(target_os = "macos", link_section = concat!("__DATA,", $section))]
        #[cfg_attr(windows, link_section = concat!($section, "$m"))]
        static $name: [$t; $n] = $entries;
    };
}

#[cfg(unix)]
macro_rules! linked_slice {
    ($section:literal, $t:ty) => {{
        extern "C" {
            #[cfg_attr(target_os = "linux", link_name = concat!("__start_", $section))]
            #[cfg_attr(target_os = "macos", link_name = concat!("\x01section$start$__DATA$", $section))]
            static START: u8;
            #[cfg_attr(target_os = "linux", link_name = concat!("__stop_", $section))]
            #[cfg_attr(target_os = "macos", link_name = concat!("\x01section$end$__DATA$", $section))]
            static STOP: u8;
        }
        // SAFETY: the linker puts every crate's entries between the two
        // symbols, one after another.
        unsafe {
            let start = std::ptr::addr_of!(START) as *const $t;
            let stop = std::ptr::addr_of!(STOP) as *const $t;
            std::slice::from_raw_parts::<'static, $t>(start, stop.offset_from(start) as usize)
        }
    }};
}

pub(crate) fn go_type_lists() -> &'static [fn(&mut crate::abi::TypeLists)] {
    linked_slice!("go_type_lists", fn(&mut crate::abi::TypeLists))
}

pub(crate) fn go_types() -> &'static [fn() -> &'static crate::Type] {
    linked_slice!("go_types", fn() -> &'static crate::Type)
}

pub(crate) fn go_lines() -> &'static [u8] {
    linked_slice!("go_lines", u8)
}

pub(crate) fn go_pc() -> &'static [u8] {
    linked_slice!("go_pc", u8)
}

#[cfg(target_arch = "x86_64")]
pub const GOARCH: &str = "amd64";
#[cfg(target_arch = "aarch64")]
pub const GOARCH: &str = "arm64";

pub(crate) enum Disposition {
    Catch,
    Default,
    Ignore,
}
