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

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::platform::{gort_switch, prepare};
#[cfg(unix)]
use crate::platform::{commit, counts_untouched_memory, decommit, give_back};
pub(crate) use crate::platform::page;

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
#[cfg(unix)]
const KEEP: usize = 64 << 10;
/// How deep a goroutine's stack must have been, when it last switched
/// away, for its slot to give its pages back as soon as it finishes.
const DEEP: usize = 1 << 20;
#[cfg(unix)]
const OPENED_AHEAD: usize = 64 << 10;
#[cfg(unix)]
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
    #[cfg(windows)]
    pub(crate) limit: *mut u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Guard {
    Always,
    WhileRunning,
}

unsafe impl Send for Stack {}

struct Pool {
    large: Vec<Stack>,
    small: Vec<Stack>,
    made: usize,
    chunks: Vec<Chunk>,
}

/// A mapping of slots: where it starts, how large each is, and how many
/// of them are free.
struct Chunk {
    base: *mut u8,
    size: usize,
    free: usize,
    holds_pages: bool,
    #[cfg(windows)]
    limits: [*mut u8; SLOTS_PER_CHUNK],
}

unsafe impl Send for Chunk {}

impl Chunk {
    fn is_empty_with_pages(&self) -> bool {
        self.free == SLOTS_PER_CHUNK && self.holds_pages
    }

    #[cfg(unix)]
    fn give_back(&mut self) {
        give_back(self.base, SLOTS_PER_CHUNK, self.size);
    }

    #[cfg(windows)]
    fn give_back(&mut self) {
        for (i, limit) in self.limits.iter_mut().enumerate() {
            crate::platform::close(unsafe { self.base.add((i + 1) * self.size) }, self.size, limit);
        }
    }

    #[cfg(windows)]
    fn limit(&mut self, top: *mut u8) -> &mut *mut u8 {
        &mut self.limits[(top as usize - self.base as usize) / self.size - 1]
    }
}

static POOL: Mutex<Pool> = Mutex::new(Pool { large: Vec::new(), small: Vec::new(), made: 0, chunks: Vec::new() });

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
        self.chunks.push(Chunk {
            base,
            size,
            free: SLOTS_PER_CHUNK,
            holds_pages: false,
            #[cfg(windows)]
            limits: [std::ptr::null_mut(); SLOTS_PER_CHUNK],
        });
        for i in (0..SLOTS_PER_CHUNK).rev() {
            let low = unsafe { base.add(i * size) };
            self.made += 1;
            self.slots(size).push(Stack::of(low, size, chunk));
        }
    }
}

static EMPTY_WITH_PAGES: AtomicUsize = AtomicUsize::new(0);
static ASKED_TO_GIVE_BACK: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn has_mappings_to_give_back() -> bool {
    EMPTY_WITH_PAGES.load(Ordering::Relaxed) > 1
}

pub(crate) fn give_back_empty_mappings_on_a_thread() {
    if has_mappings_to_give_back() && ASKED_TO_GIVE_BACK.fetch_add(1, Ordering::AcqRel) == 0 {
        crate::gc::spawn(1 << 20, || loop {
            let asked = ASKED_TO_GIVE_BACK.load(Ordering::Acquire);
            give_back_empty_mappings();
            if ASKED_TO_GIVE_BACK.compare_exchange(asked, 0, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                return;
            }
        })
        .detach();
    }
}

fn give_back_empty_mappings() {
    let mut keeps_one = false;
    for i in 0.. {
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let Some(chunk) = pool.chunks.get_mut(i) else { return };
        if chunk.is_empty_with_pages() && std::mem::replace(&mut keeps_one, true) {
            chunk.give_back();
            chunk.holds_pages = false;
            EMPTY_WITH_PAGES.fetch_sub(1, Ordering::Relaxed);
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
        if pool.chunks[chunk].is_empty_with_pages() {
            EMPTY_WITH_PAGES.fetch_sub(1, Ordering::Relaxed);
        }
        pool.chunks[chunk].free -= 1;
        #[cfg(windows)]
        let s = Stack { limit: *pool.chunks[chunk].limit(s.top), ..s };
        drop(pool);
        s.opened()
    }

    /// Main's stack, of a mapping of its own.
    pub fn main() -> Stack {
        let low = reserve(LARGE);
        Stack::of(low, LARGE, None).opened()
    }

    fn of(low: *mut u8, size: usize, chunk: Option<usize>) -> Stack {
        Stack {
            top: unsafe { low.add(size) },
            size,
            chunk,
            guard: guard(low),
            #[cfg(windows)]
            limit: std::ptr::null_mut(),
        }
    }

    pub fn release(self, deepest: *const u8) {
        let Some(index) = self.chunk else { return };
        let deep = (self.top as usize).saturating_sub(deepest as usize) > DEEP;
        #[cfg(unix)]
        if deep {
            let low = unsafe { self.top.sub(self.size) };
            // Above the guard page, below what the slot keeps.
            let from = unsafe { low.add(page()) };
            decommit(from, self.size - KEEP - page());
        }
        #[cfg(windows)]
        let limit = {
            let mut limit = deepest.cast_mut();
            if deep {
                crate::platform::close(self.top, self.size, &mut limit);
            }
            limit
        };
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        let chunk = &mut pool.chunks[index];
        #[cfg(windows)]
        {
            *chunk.limit(self.top) = limit;
        }
        chunk.free += 1;
        chunk.holds_pages = true;
        if chunk.is_empty_with_pages() {
            EMPTY_WITH_PAGES.fetch_add(1, Ordering::Relaxed);
        }
        pool.slots(self.size).push(self);
    }

    #[cfg(unix)]
    fn opened(self) -> Stack {
        commit(unsafe { self.top.sub(KEEP) }, KEEP);
        self
    }

    #[cfg(windows)]
    fn opened(self) -> Stack {
        if self.limit.is_null() { Stack { limit: crate::platform::open(self.top), ..self } } else { self }
    }

    #[cfg(unix)]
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

    #[cfg(unix)]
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

    #[cfg(unix)]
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

    #[cfg(unix)]
    pub(crate) fn guard_holds(&self, p: *const u8) -> bool {
        let low = self.top as usize - self.size;
        (low..low + page()).contains(&(p as usize))
    }

    #[cfg(unix)]
    fn above_guard(&self) -> *mut u8 {
        unsafe { self.top.sub(self.size - page()) }
    }

    #[cfg(unix)]
    pub(crate) fn has_no_room_for_a_signal(&self, sp: *const u8) -> bool {
        const MOST_A_SIGNAL_TAKES: usize = 64 << 10;
        let left = (sp as usize).checked_sub(self.above_guard() as usize);
        self.guard_holds(sp) || left.is_some_and(|left| left < MOST_A_SIGNAL_TAKES)
    }

    #[cfg(unix)]
    pub(crate) fn print_overflow(&self) {
        crate::panic::print_stack_overflow(self.top as usize - self.size, self.top as usize);
    }

    /// Whether `p` is an address on this stack.
    pub fn holds(&self, p: *const u8) -> bool {
        let low = self.top as usize - self.size;
        (low..self.top as usize).contains(&(p as usize))
    }
}

#[cfg(unix)]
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

    #[cfg(unix)]
    pub(crate) fn goroutine_stack(&self) -> Option<Stack> {
        self.stack
    }

    #[cfg(unix)]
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
            s.release(unsafe { crate::platform::deepest(self.deepest, self.sp) });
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
    #[cfg(unix)]
    if let Some(stack) = &(*to).stack {
        stack.guard_to_run();
    }
    #[cfg(unix)]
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

    #[cfg(unix)]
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

    #[cfg(unix)]
    #[test]
    fn a_mapping_given_back_is_empty_and_keeps_its_guard_pages() {
        let base = reserve(SLOTS_PER_CHUNK * SMALL);
        let mut chunk = Chunk { base, size: SMALL, free: SLOTS_PER_CHUNK, holds_pages: true };
        let stacks: Vec<Stack> = (0..SLOTS_PER_CHUNK).map(|i| Stack::of(unsafe { base.add(i * SMALL) }, SMALL, None).opened()).collect();
        let deepest = |s: &Stack| unsafe { s.top.sub(KEEP) };
        for s in &stacks {
            unsafe { deepest(s).write_volatile(1) };
        }
        chunk.give_back();
        for s in &stacks {
            assert_eq!(unsafe { deepest(&s.opened()).read_volatile() }, 0);
        }
        assert_eq!(count_that_can_be_written(&stacks), 0);
        unsafe { libc::munmap(base.cast(), SLOTS_PER_CHUNK * SMALL) };
    }

    #[cfg(unix)]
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
