use std::sync::atomic::Ordering;

use crate::mem::UPtr;
use crate::slice::Slice;
use crate::string::GoString;

#[repr(C)]
struct Label {
    key: GoString,
    value: GoString,
}

#[repr(C)]
struct Labels {
    list: Slice<Label>,
}

fn is_plain(text: &[u8]) -> bool {
    text.iter().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'/' | b'_'))
}

fn quoted(text: &[u8]) -> String {
    let mut out = String::from('"');
    for chunk in text.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\\' | '"' => out.extend(['\\', c]),
                ' '..='~' => out.push(c),
                '\0'..'\x7f' => out.push_str(&format!("\\x{:02x}", c as u32)),
                '\x7f'..='\u{ffff}' => out.push_str(&format!("\\u{:04x}", c as u32)),
                _ => out.push_str(&format!("\\U{:08x}", c as u32)),
            }
        }
        chunk.invalid().iter().for_each(|b| out.push_str(&format!("\\x{b:02x}")));
    }
    out.push('"');
    out
}

fn printed(text: &GoString) -> String {
    let text = text.as_bytes();
    if is_plain(text) { String::from_utf8_lossy(text).into_owned() } else { quoted(text) }
}

pub(crate) fn of_this_goroutine() -> String {
    let UPtr { p } = crate::sched::local().labels.get();
    let labels = unsafe { (p as *const Labels).as_ref() }.map_or(&[][..], |labels| labels.list.as_slice());
    if labels.is_empty() || crate::godebug::TRACEBACK_LABELS.load(Ordering::SeqCst) != 1 {
        return String::new();
    }
    let labels: Vec<_> = labels.iter().map(|l| format!("{}: {}", printed(&l.key), printed(&l.value))).collect();
    format!(" {{{}}}", labels.join(", "))
}
