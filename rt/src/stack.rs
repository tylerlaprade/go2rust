//! Goroutines' stacks, and the switch from one to another.
//!
//! A goroutine runs on a stack of its own: a slot in a region of address
//! space reserved for stacks, whose pages the system commits as they are
//! touched. To switch, a thread pushes the registers the C ABI has a
//! callee preserve, stores its stack pointer and loads another's
//! (`switch`). A new stack starts with saved registers that make the
//! switch land in `gort_goroutine_start`, which calls the goroutine's
//! entry. Unwinding stops there: it is the bottom of the goroutine's
//! calls.

use std::ffi::c_void;
use std::sync::Mutex;

use crate::platform::{commit, counts_untouched_memory, decommit};

/// Main's stack and the first goroutines': gc lets a goroutine's stack
/// grow to 1 GB. It is address space, committed as it is used.
pub const LARGE: usize = 1 << 30;
/// The others', so that more of them fit.
pub const SMALL: usize = 256 << 20;
/// The most large stacks there are for goroutines, and the most of the
/// address space they take: one part in so many.
const MOST_LARGE: usize = 16384;
const PART_FOR_LARGE: usize = 8;

/// Slots reserved at a time, in one mapping.
const SLOTS_PER_CHUNK: usize = 64;
/// What a finished goroutine's slot keeps committed, at its top, for the
/// next goroutine to use, unless every slot of its mapping is free.
const KEEP: usize = 64 << 10;
/// How deep a goroutine's stack must have been, when it last switched
/// away, for its slot to give its pages back as soon as it finishes.
const DEEP: usize = 1 << 20;
const OPENED_AHEAD: usize = 64 << 10;
const USED_WITH_SIGNALS_HELD: usize = 256 << 10;

/// A stack: its highest address, where it starts, and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack {
    pub top: *mut u8,
    pub size: usize,
    /// The mapping it is a slot of, by its index in the pool: none for
    /// main's.
    chunk: Option<usize>,
    guard: Guard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Guard {
    Always,
    WhileRunning,
}

unsafe impl Send for Stack {}

/// The slots of finished goroutines, large and small, how many slots
/// there are, the mappings they are slots of, and the one mapping whose
/// slots are all free that keeps its pages.
struct Pool {
    large: Vec<Stack>,
    small: Vec<Stack>,
    made: usize,
    chunks: Vec<Chunk>,
    idle: Option<usize>,
}

/// A mapping of slots: where it starts, how large each is, and how many
/// of them are free.
struct Chunk {
    base: *mut u8,
    size: usize,
    free: usize,
}

unsafe impl Send for Chunk {}

static POOL: Mutex<Pool> = Mutex::new(Pool { large: Vec::new(), small: Vec::new(), made: 0, chunks: Vec::new(), idle: None });

pub(crate) fn page() -> usize {
    unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize }
}

/// Reserves `len` bytes of address space, readable and writable,
/// committed as touched.
fn reserve(len: usize) -> *mut u8 {
    let p = crate::platform::reserve(len);
    if p.is_null() {
        crate::panic::start_crash();
        crate::print::write_fd(2, b"fatal error: go2rust: out of address space for goroutine stacks\n");
        std::process::exit(2);
    }
    p
}

/// Makes the page at `p` a guard: touching it faults.
fn guard(p: *mut u8) -> Guard {
    if crate::platform::guard(p, page()) { Guard::Always } else { Guard::WhileRunning }
}

fn most_large(address_space: usize) -> usize {
    let most = (address_space / PART_FOR_LARGE / LARGE).min(MOST_LARGE);
    most - most % SLOTS_PER_CHUNK
}

impl Pool {
    fn slots(&mut self, size: usize) -> &mut Vec<Stack> {
        if size == LARGE { &mut self.large } else { &mut self.small }
    }

    fn grow(&mut self) {
        static MOST: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let most_large = *MOST.get_or_init(|| most_large(crate::platform::address_space()));
        let size = if self.made < most_large { LARGE } else { SMALL };
        let base = reserve(SLOTS_PER_CHUNK * size);
        let chunk = Some(self.chunks.len());
        self.chunks.push(Chunk { base, size, free: SLOTS_PER_CHUNK });
        for i in (0..SLOTS_PER_CHUNK).rev() {
            let low = unsafe { base.add(i * size) };
            self.made += 1;
            self.slots(size).push(Stack { top: unsafe { low.add(size) }, size, chunk, guard: guard(low) });
        }
    }
}

impl Stack {
    /// A goroutine's stack: a finished goroutine's, or a new slot.
    pub fn new() -> Stack {
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let (s, chunk) = loop {
            let free = pool.large.pop().or_else(|| pool.small.pop());
            match free.and_then(|s| Some((s, s.chunk?))) {
                Some(found) => break found,
                None => pool.grow(),
            }
        };
        pool.chunks[chunk].free -= 1;
        if pool.idle == Some(chunk) {
            pool.idle = None;
        }
        drop(pool);
        s.open_top();
        s
    }

    /// Main's stack, of a mapping of its own.
    pub fn main() -> Stack {
        let low = reserve(LARGE);
        let s = Stack { top: unsafe { low.add(LARGE) }, size: LARGE, chunk: None, guard: guard(low) };
        s.open_top();
        s
    }

    /// Gives a finished goroutine's stack back, for another goroutine.
    /// `deepest` is the lowest stack pointer it is known to have had. A
    /// deep stack gives its pages below the top few back to the system
    /// at once; the others' go back when every slot of their mapping is
    /// free, in one call, but for one such mapping, which keeps them for
    /// the goroutines to come: a program that starts and finishes a few
    /// goroutines at a time would otherwise give the pages back and fault
    /// them in again for each.
    pub fn release(self, deepest: *const u8) {
        let Some(index) = self.chunk else { return };
        if (self.top as usize).saturating_sub(deepest as usize) > DEEP {
            let low = unsafe { self.top.sub(self.size) };
            // Above the guard page, below what the slot keeps.
            let from = unsafe { low.add(page()) };
            decommit(from, self.size - KEEP - page());
        }
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let chunk = &mut pool.chunks[index];
        chunk.free += 1;
        if chunk.free == SLOTS_PER_CHUNK {
            let (base, size) = (chunk.base, chunk.size);
            match pool.idle {
                None => pool.idle = Some(index),
                Some(_) => decommit(base, SLOTS_PER_CHUNK * size),
            }
        }
        pool.slots(self.size).push(self);
    }

    fn open_top(&self) {
        commit(unsafe { self.top.sub(KEEP) }, KEEP);
    }

    pub(crate) fn open_down_to(&self, p: *mut u8) -> bool {
        if self.guard_holds(p) {
            return false;
        }
        if counts_untouched_memory() {
            let low = (p as usize - OPENED_AHEAD & !(page() - 1)).max(self.above_guard() as usize);
            commit(low as *mut u8, self.top as usize - low);
        }
        true
    }

    fn guard_to_run(&self) {
        match self.guard {
            Guard::Always => {}
            Guard::WhileRunning => {
                if !crate::platform::forbid(unsafe { self.top.sub(self.size) }, page()) {
                    crate::panic::start_crash();
                    crate::print::write_fd(2, b"fatal error: go2rust: out of memory mappings for a goroutine's guard page\n");
                    std::process::exit(2);
                }
            }
        }
    }

    fn lift_guard_to_leave(&self, sp: *const u8) {
        match self.guard {
            Guard::WhileRunning if !self.has_no_room_for_a_signal(sp) => {
                crate::platform::allow(unsafe { self.top.sub(self.size) }, page());
            }
            Guard::Always | Guard::WhileRunning => {}
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn open_where_it_stops(&self, sp: *mut u8) -> *mut u8 {
        let lowest = sp.wrapping_sub(crate::platform::BELOW_THE_STACK_POINTER).max(self.above_guard());
        self.open_down_to(lowest);
        lowest
    }

    pub(crate) fn guard_holds(&self, p: *const u8) -> bool {
        let low = self.top as usize - self.size;
        (low..low + page()).contains(&(p as usize))
    }

    fn above_guard(&self) -> *mut u8 {
        unsafe { self.top.sub(self.size - page()) }
    }

    pub(crate) fn has_no_room_for_a_signal(&self, sp: *const u8) -> bool {
        const MOST_A_SIGNAL_TAKES: usize = 64 << 10;
        let left = (sp as usize).checked_sub(self.above_guard() as usize);
        self.guard_holds(sp) || left.is_some_and(|left| left < MOST_A_SIGNAL_TAKES)
    }

    pub(crate) fn print_overflow(&self) {
        crate::panic::print_stack_overflow(self.top as usize - self.size, self.top as usize);
    }

    /// Whether `p` is an address on this stack.
    pub fn holds(&self, p: *const u8) -> bool {
        let low = self.top as usize - self.size;
        (low..self.top as usize).contains(&(p as usize))
    }
}

pub(crate) fn open_what_runs_with_signals_held() {
    let here = 0u8;
    if let Some(stack) = crate::sched::running_stack().filter(|_| counts_untouched_memory()) {
        let lowest = (&raw const here as usize - USED_WITH_SIGNALS_HELD).max(stack.above_guard() as usize);
        stack.open_down_to(lowest as *mut u8);
    }
}

/// A suspended stack's saved stack pointer: where a switch to it loads
/// from. Its registers are saved on the stack below.
pub type Sp = *mut u8;

/// A place to run: a goroutine's stack, or a thread's own. Every context
/// is on one list, which the collector's lock guards, so the collector
/// can scan the contexts no thread is running.
pub struct Context {
    /// The saved stack pointer, while the context is not running.
    sp: Sp,
    /// The lowest stack pointer it has switched away from.
    deepest: Sp,
    /// The stack's top.
    top: *mut u8,
    running: bool,
    prev: *mut Context,
    next: *mut Context,
    /// The goroutine's stack, which the context gives back when dropped:
    /// none for a thread's own.
    stack: Option<Stack>,
    /// What a new context runs, with the message of the switch to it.
    start: Option<Box<dyn FnOnce(usize)>>,
}

/// The first context on the list.
struct List(std::cell::UnsafeCell<*mut Context>);
unsafe impl Sync for List {}
static CONTEXTS: List = List(std::cell::UnsafeCell::new(std::ptr::null_mut()));

/// Pushes the stacks of the contexts no thread is running. The collector
/// calls it, with every other thread stopped.
fn push_suspended(push: &mut dyn FnMut(*mut u8, *mut u8)) {
    let mut c = unsafe { *CONTEXTS.0.get() };
    while !c.is_null() {
        let ctx = unsafe { &*c };
        if !ctx.running && !ctx.sp.is_null() {
            push(ctx.sp, ctx.top);
        }
        c = ctx.next;
    }
}

impl Context {
    /// The context of the stack this thread is running on: its own.
    pub fn thread() -> Box<Context> {
        crate::gc::push_stacks(push_suspended);
        let top = crate::gc::thread_stack_top();
        Context::link(Box::new(Context { sp: std::ptr::null_mut(), deepest: top, top, running: true, prev: std::ptr::null_mut(), next: std::ptr::null_mut(), stack: None, start: None }))
    }

    /// A context that, at the first switch to it, runs `f` on `stack`
    /// with the switch's message. `f` must not return: it ends by
    /// switching away for good, after which another context drops this
    /// one.
    pub fn new(stack: Stack, f: impl FnOnce(usize) + 'static) -> Box<Context> {
        let mut c = Box::new(Context { sp: std::ptr::null_mut(), deepest: stack.top, top: stack.top, running: false, prev: std::ptr::null_mut(), next: std::ptr::null_mut(), stack: Some(stack), start: Some(Box::new(f)) });
        c.sp = prepare(&stack, begin, &mut *c as *mut Context as usize);
        Context::link(c)
    }

    /// A context like `new`'s that takes its stack at the first switch to
    /// it: a goroutine that has yet to run holds no stack, so a program
    /// that starts many before they run does not touch a stack for each,
    /// and each that runs takes the stack the last to finish gave back.
    pub fn later(f: impl FnOnce(usize) + 'static) -> Box<Context> {
        let null = std::ptr::null_mut();
        Context::link(Box::new(Context { sp: null, deepest: null, top: null, running: false, prev: std::ptr::null_mut(), next: std::ptr::null_mut(), stack: None, start: Some(Box::new(f)) }))
    }

    /// Gives a context `later` made its stack, before the first switch to
    /// it.
    unsafe fn take_stack(&mut self) {
        let stack = Stack::new();
        let sp = prepare(&stack, begin, self as *mut Context as usize);
        // Under the collector's lock: it scans the context once sp is set.
        crate::gc::lock();
        self.top = stack.top;
        self.deepest = stack.top;
        self.stack = Some(stack);
        self.sp = sp;
        crate::gc::unlock();
    }

    fn link(mut c: Box<Context>) -> Box<Context> {
        let p = &mut *c as *mut Context;
        crate::gc::lock();
        unsafe {
            let head = CONTEXTS.0.get();
            c.next = *head;
            if !c.next.is_null() {
                (*c.next).prev = p;
            }
            *head = p;
        }
        crate::gc::unlock();
        c
    }

    pub(crate) fn goroutine_stack(&self) -> Option<Stack> {
        self.stack
    }

    pub(crate) fn lowest_touched(&self) -> *mut u8 {
        self.stack.map_or(self.top, |s| crate::platform::lowest_touched(s.above_guard(), s.top))
    }

    /// Whether the context runs on a goroutine's stack and has not yet
    /// been switched to.
    pub fn fresh(&self) -> bool {
        self.start.is_some()
    }
}

/// The first code a new context runs, on its own stack: the switch to it
/// left the collector's lock for it to release.
extern "C" fn begin(ctx: usize, msg: usize) -> ! {
    crate::gc::unlock();
    let f = unsafe { (*(ctx as *mut Context)).start.take() }.expect("go2rust: a context started twice");
    f(msg);
    crate::print::write_fd(2, b"fatal error: go2rust: a goroutine's stack returned to nothing\n");
    std::process::abort()
}

impl Drop for Context {
    fn drop(&mut self) {
        crate::gc::lock();
        unsafe {
            if self.prev.is_null() {
                *CONTEXTS.0.get() = self.next;
            } else {
                (*self.prev).next = self.next;
            }
            if !self.next.is_null() {
                (*self.next).prev = self.prev;
            }
        }
        crate::gc::unlock();
        if let Some(s) = self.stack.take() {
            s.release(self.deepest);
        }
    }
}

/// Switches this thread from `from`, the context it is running, to `to`,
/// and returns, once some switch comes back to `from`, that switch's
/// message.
///
/// # Safety
///
/// `from` is the context this thread runs; `to` is not running, and
/// neither is dropped while suspended.
pub unsafe fn switch_to(from: *mut Context, to: *mut Context, msg: usize) -> usize {
    if (*to).stack.is_none() && (*to).start.is_some() {
        (*to).take_stack();
    }
    if let Some(stack) = &(*to).stack {
        stack.guard_to_run();
    }
    if let Some(stack) = &(*from).stack {
        let here = 0u8;
        stack.lift_guard_to_leave(&here);
    }
    crate::gc::lock();
    (*from).running = false;
    (*to).running = true;
    crate::gc::set_stack_top((*to).top);
    let r = gort_switch(&mut (*from).sp, (*to).sp, msg);
    // Back on `from`, from whichever context switched here, which left
    // the lock for this side to release.
    crate::gc::unlock();
    (*from).deepest = (*from).deepest.min((*from).sp);
    r
}

/// Prepares `stack` for its first switch: the switch will call
/// `entry(arg, msg)` on it, `msg` being the switch's message. The entry
/// must not return: it ends by switching away for good.
fn prepare(stack: &Stack, entry: extern "C" fn(usize, usize) -> !, arg: usize) -> Sp {
    let start = gort_goroutine_start as *const () as usize;
    unsafe {
        let top = stack.top as *mut usize;
        #[cfg(target_arch = "x86_64")]
        {
            // What the switch pops, lowest first: the control words
            // (MXCSR, then the x87 control word), r15, r14, r13, r12,
            // rbx, rbp, and the address it returns to.
            let frame: [usize; 8] = [0x037F_0000_1F80, 0, 0, entry as usize, arg, 0, 0, start];
            let sp = top.sub(9);
            for (i, w) in frame.iter().enumerate() {
                sp.add(i).write(*w);
            }
            sp as Sp
        }
        #[cfg(target_arch = "aarch64")]
        {
            // What the switch loads: x19 to x30, d8 to d15, FPCR, and
            // padding to 16 bytes.
            let sp = top.sub(22);
            for i in 0..22 {
                sp.add(i).write(0);
            }
            sp.write(arg);
            sp.add(1).write(entry as usize);
            sp.add(11).write(start);
            sp as Sp
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_switch(save: *mut *mut u8, to: *mut u8, msg: usize) -> usize {
    std::arch::naked_asm!(
        "push rbp",
        "push rbx",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "sub rsp, 8",
        "stmxcsr [rsp]",
        "fnstcw [rsp + 4]",
        "mov [rdi], rsp",
        "mov rsp, rsi",
        "ldmxcsr [rsp]",
        "fldcw [rsp + 4]",
        "add rsp, 8",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbx",
        "pop rbp",
        "mov rax, rdx",
        "ret",
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_undefined rip",
        "mov rdi, r12",
        "mov rsi, rax",
        "sub rsp, 8",
        "call r13",
        "ud2",
        ".cfi_endproc",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_switch(save: *mut *mut u8, to: *mut u8, msg: usize) -> usize {
    std::arch::naked_asm!(
        "sub sp, sp, #176",
        "stp x19, x20, [sp, #0]",
        "stp x21, x22, [sp, #16]",
        "stp x23, x24, [sp, #32]",
        "stp x25, x26, [sp, #48]",
        "stp x27, x28, [sp, #64]",
        "stp x29, x30, [sp, #80]",
        "stp d8, d9, [sp, #96]",
        "stp d10, d11, [sp, #112]",
        "stp d12, d13, [sp, #128]",
        "stp d14, d15, [sp, #144]",
        "mrs x9, fpcr",
        "str x9, [sp, #160]",
        "mov x9, sp",
        "str x9, [x0]",
        "mov sp, x1",
        "ldr x9, [sp, #160]",
        "msr fpcr, x9",
        "ldp x19, x20, [sp, #0]",
        "ldp x21, x22, [sp, #16]",
        "ldp x23, x24, [sp, #32]",
        "ldp x25, x26, [sp, #48]",
        "ldp x27, x28, [sp, #64]",
        "ldp x29, x30, [sp, #80]",
        "ldp d8, d9, [sp, #96]",
        "ldp d10, d11, [sp, #112]",
        "ldp d12, d13, [sp, #128]",
        "ldp d14, d15, [sp, #144]",
        "add sp, sp, #176",
        "mov x0, x2",
        "ret",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_undefined x30",
        "mov x1, x0",
        "mov x0, x19",
        "blr x20",
        "brk #0",
        ".cfi_endproc",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn a_stop_beside_the_guard_page_is_read_from_above_it() {
        let s = Stack::new();
        let above = s.above_guard() as usize;
        for sp in (above - page()..above + 1024).step_by(8) {
            let lowest = s.open_where_it_stops(sp as *mut u8);
            assert_eq!(lowest as usize, (sp - crate::platform::BELOW_THE_STACK_POINTER).max(above));
            unsafe { lowest.write_volatile(1) };
        }
        s.release(s.above_guard());
    }

    #[test]
    fn large_stacks_take_an_eighth_of_the_address_space_at_most() {
        assert_eq!(most_large(1 << 47), MOST_LARGE);
        assert_eq!(most_large(usize::MAX), MOST_LARGE);
        assert_eq!(most_large(1 << 39), 64);
        assert_eq!(most_large((1 << 39) - 1), 0);
        assert_eq!(most_large(0), 0);
    }

    fn count_that_can_be_written(stacks: &[Stack]) -> usize {
        let mut ends = [0; 2];
        assert_eq!(unsafe { libc::pipe(ends.as_mut_ptr()) }, 0);
        let readable = |p: *const u8| unsafe { libc::write(ends[1], p.cast(), 1) == 1 && libc::read(ends[0], (&mut 0u8 as *mut u8).cast(), 1) == 1 };
        let mut count = 0;
        for s in stacks {
            s.guard_to_run();
            count += readable(unsafe { s.top.sub(s.size) }) as usize;
            s.lift_guard_to_leave(s.top);
        }
        for end in ends {
            unsafe { libc::close(end) };
        }
        count
    }

    #[test]
    fn every_stack_has_a_guard_page_when_it_runs() {
        const STACKS: usize = MOST_LARGE + 4096;
        let take = || (0..STACKS).map(|_| Stack::new()).collect::<Vec<_>>();
        let first = take();
        assert_eq!(count_that_can_be_written(&first), 0);
        for s in &first {
            s.release(s.above_guard());
        }
        let again = take();
        assert!(again.iter().all(|s| first.contains(s)));
        assert_eq!(count_that_can_be_written(&again), 0);
        for s in again {
            s.release(s.top);
        }
    }
}
