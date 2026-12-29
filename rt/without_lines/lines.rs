crate::linked_entries!("go_lines", NONE: [usize; 1] = [0]);
crate::linked_entries!("go_pc", EMPTY: [usize; 1] = [0]);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoFrame {
    pub function: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub takes_arguments: bool,
}

const UNKNOWN: GoFrame = GoFrame { function: "", file: "", line: 0, takes_arguments: false };

pub fn stack() -> Vec<GoFrame> {
    Vec::new()
}

pub fn pc_of(_: GoFrame) -> usize {
    0
}

pub fn frame_of(_: usize) -> Option<GoFrame> {
    None
}

pub fn func_of_item(_: &str) -> Option<GoFrame> {
    None
}

pub fn literal_at(_: &str, _: u32) -> Option<GoFrame> {
    None
}

pub fn reflect_stub(_: usize) -> Option<GoFrame> {
    None
}

pub fn method_expression(_: &'static crate::iface::Type, _: &str) -> GoFrame {
    UNKNOWN
}

pub fn entry_line(_: &str, _: &str) -> u32 {
    0
}

pub(crate) const fn go_line(_: &str) -> u32 {
    0
}

#[derive(Clone, Copy)]
pub enum StartedBy {
    Statement(&'static std::panic::Location<'static>),
    Pull,
}

#[derive(Clone, Copy)]
pub struct Created {
    pub by: StartedBy,
    pub in_goroutine: u64,
}

pub fn traceback() -> String {
    let locked = if crate::sched::is_locked_to_its_thread() { ", locked to thread" } else { "" };
    format!("goroutine {} [running{locked}]{}:\n", crate::sched::local().id.get(), crate::labels::of_this_goroutine())
}

pub fn traceback_with_the_runtime() -> String {
    traceback()
}

pub(crate) fn panic_traceback() -> String {
    traceback()
}

pub(crate) const MAIN: u64 = 1;

pub fn set_main() {
    crate::sched::local().id.set(MAIN);
}

pub fn is_main() -> bool {
    crate::sched::local().id.get() == MAIN
}
