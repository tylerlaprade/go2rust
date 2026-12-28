//! The collector: Boehm GC, conservative and multi-threaded, as Rust's
//! global allocator. Every allocation the program makes, Go's and the
//! runtime's alike, comes from its heap, and the heap is scanned. An
//! object nothing points to any more is freed, cycles included, as Go
//! frees it. Memory that Rust frees itself goes back at once.
//!
//! The collector finds pointers on the stacks of the threads it knows,
//! in static data, and in the heap. A goroutine's thread is made through
//! `spawn`, which registers it before it runs any Rust; a thread made by
//! std's `thread::spawn` would allocate first. A thread registers its
//! whole stack, because glibc keeps the thread's thread-local storage at
//! the top of the stack's mapping: Boehm's own GC_pthread_create would
//! scan the stack only from its start routine's frame down, and miss it.
//! Thread-local storage kept anywhere else is registered as a root
//! (platform::thread_locals_off_stack) while its thread runs.

use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;
use std::sync::atomic::{AtomicI64, AtomicU64, AtomicU8, Ordering};

use crate::mem::UPtr;

extern "C" {
    fn GC_init();
    fn GC_set_warn_proc(f: extern "C" fn(*const u8, usize));
    fn GC_malloc(n: usize) -> *mut c_void;
    fn GC_malloc_atomic(n: usize) -> *mut c_void;
    fn GC_memalign(align: usize, n: usize) -> *mut c_void;
    fn GC_free(p: *mut c_void);
    fn GC_realloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn GC_add_roots(lo: *mut c_void, hi: *mut c_void);
    fn GC_remove_roots(lo: *mut c_void, hi: *mut c_void);
    fn GC_gcollect();
    fn GC_get_free_bytes() -> usize;
    fn GC_get_unmapped_bytes() -> usize;
    fn GC_get_total_bytes() -> usize;
    fn GC_get_gc_no() -> usize;
    fn GC_base(p: *mut c_void) -> *mut c_void;
    fn GC_size(p: *const c_void) -> usize;
    fn GC_register_finalizer(obj: *mut c_void, f: Option<extern "C" fn(*mut c_void, *mut c_void)>, cd: *mut c_void, ofn: *mut c_void, ocd: *mut *mut c_void);
    fn GC_set_finalize_on_demand(on: i32);
    fn GC_set_finalizer_notifier(f: extern "C" fn());
    fn GC_invoke_finalizers() -> i32;
    fn GC_call_with_alloc_lock(f: extern "C" fn(*mut c_void) -> *mut c_void, data: *mut c_void) -> *mut c_void;
    fn GC_general_register_disappearing_link(link: *mut *mut c_void, obj: *const c_void) -> i32;
    fn GC_allow_register_threads();
    fn GC_start_mark_threads();
    fn GC_alloc_lock();
    fn GC_alloc_unlock();
    fn GC_get_my_stackbottom(sb: *mut StackBase) -> *mut c_void;
    #[cfg(unix)]
    fn GC_set_stackbottom(thread: *mut c_void, sb: *const StackBase);
    #[cfg(unix)]
    fn GC_get_push_other_roots() -> Option<extern "C" fn()>;
    fn GC_set_push_other_roots(f: Option<extern "C" fn()>);
    fn GC_push_all_eager(lo: *mut c_void, hi: *mut c_void);
    fn GC_set_sp_corrector(f: Option<extern "C" fn(*mut *mut c_void, *mut c_void)>);
    fn GC_get_stack_base(sb: *mut StackBase) -> i32;
    fn GC_register_my_thread(sb: *const StackBase) -> i32;
    fn GC_unregister_my_thread() -> i32;
    fn GC_expand_hp(n: usize) -> i32;
    fn GC_get_heap_size() -> usize;
    fn GC_set_free_space_divisor(d: usize);
    #[cfg(windows)]
    fn GC_get_free_space_divisor() -> usize;
    fn GC_set_min_bytes_allocd(n: usize);
    fn GC_exclude_static_roots(start: *const c_void, end: *const c_void);
    fn GC_disable();
    fn GC_enable();
    fn GC_gcollect_and_unmap();
    #[cfg(unix)]
    fn GC_set_handle_fork(on: std::ffi::c_int);
    fn GC_set_on_collection_event(f: Option<extern "C" fn(std::ffi::c_int)>);
}

/// The global allocator: the collector's heap.
pub struct Collected;

/// The collector's own alignment.
const GRANULE: usize = 16;

unsafe impl GlobalAlloc for Collected {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() <= GRANULE {
            new_object(GC_malloc(l.size()))
        } else {
            new_object(GC_memalign(l.align(), l.size()))
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        // The collector clears what it allocates.
        self.alloc(l)
    }

    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let p = p as *mut c_void;
        GC_free(if l.align() <= GRANULE { p } else { GC_base(p) })
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if l.align() <= GRANULE {
            return GC_realloc(p as *mut c_void, n) as *mut u8;
        }
        let q = self.alloc(Layout::from_size_align_unchecked(n, l.align()));
        if q.is_null() {
            return q;
        }
        std::ptr::copy_nonoverlapping(p, q, l.size().min(n));
        self.dealloc(p, l);
        q
    }
}

/// `n` bytes that hold no pointers, such as a string's: the collector
/// does not scan them. Their contents are undefined.
#[inline]
pub fn alloc_atomic(n: usize) -> *mut u8 {
    new_object(unsafe { GC_malloc_atomic(n) })
}

/// Room for `n` (more than none) zeroed values of a type that holds no
/// pointers, which the collector does not scan (Zero::NO_POINTERS).
pub fn alloc_no_pointers<T>(n: usize) -> *mut T {
    alloc_no_pointers_zeroed_from(n, 0)
}

#[inline]
pub fn alloc_known_unaliased<T>() -> *mut T {
    let layout = Layout::new::<T>();
    unsafe { std::alloc::realloc(alloc_no_pointers::<T>(1) as *mut u8, layout, layout.size()) as *mut T }
}

pub fn alloc_no_pointers_zeroed_from<T>(n: usize, first_zero: usize) -> *mut T {
    debug_assert!(first_zero <= n);
    let layout = Layout::array::<T>(n).unwrap_or_else(|_| crate::panic::plain_runtime_error("go2rust: an allocation too large"));
    // The collector's objects are aligned to 16 bytes, more than any Go
    // type needs.
    assert!(layout.align() <= 16, "go2rust: a type aligned to more than 16 bytes");
    let p = alloc_atomic(layout.size()) as *mut T;
    if p.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    unsafe { std::ptr::write_bytes(p.add(first_zero), 0, n - first_zero) };
    p
}

#[cfg(unix)]
pub(crate) fn fork_with_a_child_that_allocates() -> std::io::Result<libc::pid_t> {
    let addresses = crate::func::lock_addresses();
    let forked = match unsafe { libc::fork() } {
        -1 => Err(std::io::Error::last_os_error()),
        0 => {
            unsafe { GC_disable() };
            Ok(0)
        }
        child => Ok(child),
    };
    drop(addresses);
    forked
}

/// Starts the collector on the process's first thread.
pub fn init() {
    fn exclude_static<T>(section: &[T]) {
        let range = section.as_ptr_range();
        unsafe { GC_exclude_static_roots(range.start.cast(), range.end.cast()) };
    }
    unsafe {
        #[cfg(windows)]
        {
            crate::platform::report_out_of_memory();
            crate::platform::prepare_process();
        }
        GC_set_warn_proc(no_warning);
        #[cfg(unix)]
        GC_set_handle_fork(1);
        GC_init();
        #[cfg(unix)]
        {
            crate::platform::share_the_collector_s_signals();
            crate::platform::start_with_the_mask_at_start();
            crate::platform::this_thread_can_be_stopped();
            OTHER_ROOTS.get_or_init(|| GC_get_push_other_roots());
        }
        #[cfg(windows)]
        crate::platform::thread_registered(thread_stack_top());
        GC_set_push_other_roots(Some(push_other_roots));
        root_thread_locals();
        exclude_static(crate::platform::go_pc());
        exclude_static(crate::platform::go_lines());
        exclude_static(crate::platform::go_types());
        GC_set_on_collection_event(Some(collection_event));
        GC_set_finalize_on_demand(1);
        GC_set_finalizer_notifier(finalizers_ready);
    }
    set_gc_percent(gogc());
}

// ---- Pacing.
//
// Go collects once the heap has grown by GOGC percent of what the last
// collection left live, and not before the heap reaches 4 MB times
// GOGC/100; with GOGC=off it never collects. This collector allocates
// about twice the live bytes, over its free-space divisor, between
// collections, so a divisor of 200/GOGC paces it as Go's, and its heap
// is grown to Go's minimum from the start.

/// GOGC's percentage, -1 for off.
static GC_PERCENT: std::sync::Mutex<i32> = std::sync::Mutex::new(100);

#[cfg(windows)]
static LEAST_BETWEEN_COLLECTIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

#[cfg(windows)]
fn pace_with_running_stacks(bytes: usize) {
    unsafe { GC_set_min_bytes_allocd(LEAST_BETWEEN_COLLECTIONS.load(Ordering::Relaxed).max(2 * bytes / GC_get_free_space_divisor())) }
}

/// GOGC's percentage as the environment sets it at start: "off" is -1,
/// and what does not parse is the default, 100.
fn gogc() -> i32 {
    match std::env::var("GOGC").as_deref() {
        Ok("off") => -1,
        Ok(v) => v.parse().unwrap_or(100),
        Err(_) => 100,
    }
}

/// Sets GOGC's percentage, any negative one turning collections off, and
/// gives back the one before (debug.SetGCPercent).
pub fn set_gc_percent(p: i32) -> i32 {
    let p = p.max(-1);
    let mut cur = GC_PERCENT.lock().unwrap_or_else(|e| e.into_inner());
    let old = std::mem::replace(&mut *cur, p);
    unsafe {
        if p < 0 && old >= 0 {
            GC_disable();
        }
        if p >= 0 && old < 0 {
            GC_enable();
        }
        if p >= 0 {
            let min = (4usize << 20).saturating_mul(p as usize) / 100;
            lock();
            GC_set_free_space_divisor((200 / p.max(1)).max(1) as usize);
            GC_set_min_bytes_allocd(min.max(1));
            #[cfg(windows)]
            LEAST_BETWEEN_COLLECTIONS.store(min.max(1), Ordering::Relaxed);
            let heap = GC_get_heap_size();
            unlock();
            if min > heap {
                // A heap the system will not give is grown as allocation needs.
                GC_expand_hp(min - heap);
            }
        }
    }
    old
}

// ---- Stacks other than threads' own.
//
// The collector scans a thread's stack from its stack pointer to the
// stack's top. A thread that switches to a goroutine's stack tells it
// the new top first (`set_stack_top`), holding the collector's lock
// (`lock`) across the switch so that no collection sees a thread between
// two stacks. The stacks no thread is running, the thread's own among
// them, are pushed at each collection by `push_stacks`.

/// Takes the collector's lock: no collection runs until `unlock`. The
/// holder must not allocate.
pub fn lock() {
    unsafe { GC_alloc_lock() }
}

/// Releases the collector's lock, on the thread that took it.
pub fn unlock() {
    unsafe { GC_alloc_unlock() }
}

this_thread! {
    /// The collector's handle on this thread, and the top of the thread's
    /// own stack mapping, which its thread-local storage ends.
    static THREAD: std::cell::Cell<(*mut c_void, *mut u8)> = const { std::cell::Cell::new((std::ptr::null_mut(), std::ptr::null_mut())) };
}

/// The top of this thread's own stack, as the collector knows it.
pub fn thread_stack_top() -> *mut u8 {
    THREAD.with(|t| {
        if t.get().0.is_null() {
            let mut sb = StackBase { mem_base: std::ptr::null_mut() };
            let h = unsafe { GC_get_my_stackbottom(&mut sb) };
            t.set((h, sb.mem_base as *mut u8));
        }
        t.get().1
    })
}

/// Tells the collector that this thread now runs on the stack whose top
/// is `top`. The caller holds the lock (`lock`).
pub fn set_stack_top(top: *mut u8) {
    #[cfg(windows)]
    crate::platform::set_stack_top(top);
    #[cfg(unix)]
    {
        let h = THREAD.with(|t| t.get().0);
        debug_assert!(!h.is_null(), "go2rust: a thread switched stacks before thread_stack_top");
        let sb = StackBase { mem_base: top as *mut c_void };
        unsafe { GC_set_stackbottom(h, &sb) }
    }
}

/// The function the collector called for other roots before
/// `push_stacks` (the threads' stacks, for one).
#[cfg(unix)]
static OTHER_ROOTS: std::sync::OnceLock<Option<extern "C" fn()>> = std::sync::OnceLock::new();

/// Has the collector push, at each collection, the memory from `lo` to
/// `hi` of each range `each` calls it with. `each` runs with every other
/// thread stopped and must not allocate or take a lock.
pub fn push_stacks(each: fn(&mut dyn FnMut(*mut u8, *mut u8))) {
    EACH_STACK.get_or_init(|| each);
}

static EACH_STACK: std::sync::OnceLock<fn(&mut dyn FnMut(*mut u8, *mut u8))> = std::sync::OnceLock::new();

#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn each_vector_register_calls_preserve(each: &mut dyn FnMut(*mut u8, *mut u8)) {
    let mut preserved = [0u64; 8];
    unsafe {
        std::arch::asm!(
            "stp d8, d9, [{to}]", "stp d10, d11, [{to}, #16]", "stp d12, d13, [{to}, #32]", "stp d14, d15, [{to}, #48]",
            to = in(reg) preserved.as_mut_ptr(), options(nostack, preserves_flags),
        );
    }
    let preserved = preserved.as_mut_ptr_range();
    each(preserved.start.cast(), preserved.end.cast());
}

extern "C" fn push_other_roots() {
    let push = &mut |lo: *mut u8, hi: *mut u8| unsafe { GC_push_all_eager(lo.cast(), hi.cast()) };
    #[cfg(unix)]
    if let Some(Some(f)) = OTHER_ROOTS.get() {
        f();
    }
    #[cfg(target_arch = "aarch64")]
    each_vector_register_calls_preserve(push);
    #[cfg(unix)]
    crate::platform::each_vector_register_of_stopped_threads(push);
    #[cfg(windows)]
    pace_with_running_stacks(crate::platform::push_running_stacks(push));
    if let Some(each) = EACH_STACK.get() {
        each(push);
    }
}

const USED_BELOW_A_PAUSED_STACK_POINTER: usize = if cfg!(all(target_os = "macos", target_arch = "x86_64")) { 128 } else { 0 };

type ReadableStackPointer = fn(*mut u8, &mut dyn FnMut(*mut u8, *mut u8)) -> *mut u8;

pub fn correct_stack_pointers(readable: ReadableStackPointer) {
    static READABLE: std::sync::OnceLock<ReadableStackPointer> = std::sync::OnceLock::new();
    extern "C" fn correct(sp: *mut *mut c_void, _thread: *mut c_void) {
        if let Some(readable) = READABLE.get() {
            let push = &mut |lo: *mut u8, hi: *mut u8| unsafe { GC_push_all_eager(lo.cast(), hi.cast()) };
            unsafe { *sp = readable((*sp).cast::<u8>().wrapping_sub(USED_BELOW_A_PAUSED_STACK_POINTER), push).cast() };
        }
    }
    if READABLE.set(readable).is_ok() {
        unsafe { GC_set_sp_corrector(Some(correct)) };
    }
}

/// The collections so far.
pub fn collections() -> usize {
    stats().collections
}

/// When the collection under way started, on the runtime's clock.
static COLLECTION_STARTED: AtomicI64 = AtomicI64::new(0);
/// The nanoseconds collections have taken, in all.
static COLLECTING: AtomicU64 = AtomicU64::new(0);

/// The collector's notice of a step of a collection, given with its
/// lock held: one collection runs at a time.
extern "C" fn collection_event(event: std::ffi::c_int) {
    // gc.h's GC_EVENT_START and GC_EVENT_END.
    const START: std::ffi::c_int = 0;
    #[cfg(windows)]
    const MARK_START: std::ffi::c_int = 1;
    #[cfg(windows)]
    const MARK_END: std::ffi::c_int = 2;
    const END: std::ffi::c_int = 5;
    #[cfg(target_os = "linux")]
    const PRE_STOP_WORLD: std::ffi::c_int = 6;
    #[cfg(target_os = "linux")]
    const PRE_START_WORLD: std::ffi::c_int = 8;
    match event {
        #[cfg(windows)]
        MARK_START => MARKING.set(true),
        #[cfg(windows)]
        MARK_END => MARKING.set(false),
        START => COLLECTION_STARTED.store(crate::native::nanotime(), Ordering::Relaxed),
        END => {
            crate::native::sync::pool_collection();
            let took = crate::native::nanotime() - COLLECTION_STARTED.load(Ordering::Relaxed);
            COLLECTING.fetch_add(took.max(0) as u64, Ordering::Relaxed);
            let used = unsafe { GC_get_heap_size() - GC_get_free_bytes() };
            if used >= MARKED_ALONE {
                let _ = HELPERS.compare_exchange(ABSENT, WANTED, Ordering::Relaxed, Ordering::Relaxed);
            }
        }
        #[cfg(target_os = "linux")]
        PRE_STOP_WORLD => crate::platform::this_thread_stops_the_others(),
        #[cfg(target_os = "linux")]
        PRE_START_WORLD => crate::platform::the_others_may_run_again(),
        _ => {}
    }
}

#[cfg(windows)]
this_thread! {
    static MARKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(windows)]
pub(crate) fn this_thread_is_marking() -> bool {
    MARKING.get()
}

const MARKED_ALONE: usize = 512 << 10;

static HELPERS: AtomicU8 = AtomicU8::new(ABSENT);
const ABSENT: u8 = 0;
const WANTED: u8 = 1;
const STARTED: u8 = 2;

#[inline]
fn new_object(p: *mut c_void) -> *mut u8 {
    assert!(!cfg!(test), "a test that needs the collector belongs in rt/tests");
    if HELPERS.load(Ordering::Relaxed) == WANTED {
        start_helpers();
    }
    p.cast()
}

#[cold]
fn start_helpers() {
    HELPERS.store(STARTED, Ordering::Relaxed);
    unsafe { GC_start_mark_threads() }
}

pub(crate) fn register_threads() {
    static REGISTERED: std::sync::Once = std::sync::Once::new();
    REGISTERED.call_once(|| {
        HELPERS.store(STARTED, Ordering::Relaxed);
        unsafe { GC_allow_register_threads() }
    });
}

/// How long collections have taken so far, in all: time in which every
/// thread stood still.
pub fn collecting() -> std::time::Duration {
    std::time::Duration::from_nanos(COLLECTING.load(Ordering::Relaxed))
}

/// What the collector's heap holds, in bytes, and its collections.
pub struct Stats {
    /// The heap's size, which the collector has from the system.
    pub heap: usize,
    /// Bytes in the heap that hold no object.
    pub free: usize,
    /// Bytes the collector gave back to the system.
    pub unmapped: usize,
    /// Bytes allocated since the program started.
    pub total: usize,
    pub collections: usize,
}

pub fn stats() -> Stats {
    lock();
    let stats = unsafe {
        let unmapped = GC_get_unmapped_bytes();
        Stats { heap: GC_get_heap_size() + unmapped, free: GC_get_free_bytes(), unmapped, total: GC_get_total_bytes(), collections: GC_get_gc_no() }
    };
    unlock();
    stats
}

// ---- Finalizers.

/// What runs when the collector frees an object, given its address.
pub type Finalizer = Box<dyn FnOnce(*mut u8) + Send>;

/// The finalizers set, by their objects' inverted addresses: the table
/// keeps each finalizer and what it holds alive, and not its object.
static FINALIZERS: std::sync::Mutex<Option<std::collections::HashMap<usize, usize>>> = std::sync::Mutex::new(None);

/// Whether finalizers are ready to run, and the condition the
/// finalizer thread waits on.
static READY: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
static WAKE_FINALIZERS: std::sync::Condvar = std::sync::Condvar::new();

extern "C" fn finalizers_ready() {
    let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
    if !*ready {
        // The finalizer goroutine has work: it counts as running until
        // it has done it, so a goroutine waiting for what a finalizer
        // sends is not deadlocked.
        *ready = true;
        crate::sched::goroutine_started();
    }
    drop(ready);
    start_finalizer_thread();
    WAKE_FINALIZERS.notify_one();
}

extern "C" fn run_finalizer(obj: *mut c_void, _: *mut c_void) {
    let key = !(obj as usize);
    let cd = FINALIZERS.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|m| m.remove(&key));
    if let Some(cd) = cd {
        // SAFETY: set_finalizer stored a leaked Box of this type.
        let f = unsafe { Box::from_raw(cd as *mut Finalizer) };
        f(obj as *mut u8);
        // The object's cleanups run once it is unreachable again, after
        // its finalizer, as Go runs them.
        if has_cleanups(key) {
            unsafe { GC_register_finalizer(obj, Some(run_finalizer), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
        }
        return;
    }
    let cleanups = CLEANUPS.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|m| m.remove(&key));
    for (_, c) in cleanups.into_iter().flatten() {
        c()
    }
}

pub fn on_heap(p: *mut u8) -> bool {
    !unsafe { GC_base(p as *mut c_void) }.is_null()
}

#[test]
fn unit_tests_allocate_outside_the_collector() {
    let mut value = Box::new(1_u64);
    assert!(!on_heap((&raw mut *value).cast()));
}

/// Sets, or with None clears, the finalizer of the object at `obj`. An
/// address that is not the start of an object on the collector's heap
/// (a global, a zero-size value) gets none, as Go sets none on memory it
/// did not allocate. Whether `obj` starts its object: None when it is
/// not on the heap at all.
pub fn set_finalizer(obj: *mut u8, f: Option<Finalizer>) -> Option<bool> {
    let base = unsafe { GC_base(obj as *mut c_void) } as *mut u8;
    if base.is_null() {
        return None;
    }
    if base != obj {
        return Some(false);
    }
    let mut table = FINALIZERS.lock().unwrap_or_else(|e| e.into_inner());
    let table = table.get_or_insert_with(Default::default);
    if let Some(old) = table.remove(&!(obj as usize)) {
        drop(unsafe { Box::from_raw(old as *mut Finalizer) });
    }
    unsafe {
        match f {
            Some(f) => {
                table.insert(!(obj as usize), Box::into_raw(Box::new(f)) as usize);
                GC_register_finalizer(obj as *mut c_void, Some(run_finalizer), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            // The object's cleanups still run when it is unreachable.
            None if has_cleanups(!(obj as usize)) => {
                GC_register_finalizer(obj as *mut c_void, Some(run_finalizer), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())
            }
            None => GC_register_finalizer(obj as *mut c_void, None, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()),
        }
    }
    Some(true)
}

// ---- Cleanups (runtime.AddCleanup).

/// What runs once a cleanup's object is unreachable.
pub type Cleanup = Box<dyn FnOnce() + Send>;

/// The cleanups added, by their objects' inverted base addresses, each
/// with the id Stop finds it by: the collector runs the object's
/// finalizer (run_finalizer), which runs them, one after another, on the
/// finalizer goroutine, as Go runs cleanups on one goroutine.
static CLEANUPS: std::sync::Mutex<Option<std::collections::HashMap<usize, Vec<(u64, Cleanup)>>>> = std::sync::Mutex::new(None);
static NEXT_CLEANUP: AtomicU64 = AtomicU64::new(1);

fn has_cleanups(key: usize) -> bool {
    CLEANUPS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|m| m.contains_key(&key))
}

/// The address and size of the block that holds `p`, or None for an
/// address off the collector's heap. The size is the object's with a
/// byte more, rounded up to a multiple of 16.
pub fn block_of(p: *mut u8) -> Option<(usize, usize)> {
    let base = unsafe { GC_base(p as *mut c_void) };
    (!base.is_null()).then(|| (base as usize, unsafe { GC_size(base) }))
}

/// Adds a cleanup to the object that holds `p`, which may point anywhere
/// in it: the cleanup's id and the object's inverted base address, or
/// None for an address off the collector's heap (a global), whose
/// cleanups Go never runs.
pub fn add_cleanup(p: *mut u8, f: Cleanup) -> Option<(u64, usize)> {
    let base = unsafe { GC_base(p as *mut c_void) } as *mut u8;
    if base.is_null() {
        return None;
    }
    let id = NEXT_CLEANUP.fetch_add(1, Ordering::Relaxed);
    let key = !(base as usize);
    CLEANUPS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).entry(key).or_default().push((id, f));
    unsafe { GC_register_finalizer(base as *mut c_void, Some(run_finalizer), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
    Some((id, key))
}

/// Cancels a cleanup that has not run (Cleanup.Stop), given its id and
/// its object's inverted base address.
pub fn stop_cleanup(id: u64, key: usize) {
    let mut table = CLEANUPS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = table.as_mut() else { return };
    let Some(cs) = m.get_mut(&key) else { return };
    cs.retain(|(i, _)| *i != id);
    if !cs.is_empty() {
        return;
    }
    m.remove(&key);
    drop(table);
    let finalized = FINALIZERS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|m| m.contains_key(&key));
    if !finalized {
        unsafe { GC_register_finalizer(!key as *mut c_void, None, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) };
    }
}

/// Starts, once, the thread that runs finalizers as the collector
/// readies them: Go runs them on a goroutine of their own.
pub(crate) fn start_finalizer_thread() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        register_threads();
        crate::platform::spawn(64 << 20, std::ptr::null_mut()).detach();
    });
}

fn run_finalizers() {
    loop {
        let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
        while !*ready {
            ready = WAKE_FINALIZERS.wait(ready).unwrap_or_else(|e| e.into_inner());
        }
        *ready = false;
        drop(ready);
        crate::panic::run_goroutine(|| unsafe {
            GC_invoke_finalizers();
        });
        crate::sched::goroutine_finished();
    }
}

/// A weak reference to an object: its address, which the collector
/// clears when it frees the object. The address is kept where the
/// collector does not look, so the reference does not keep the object.
pub struct Weak(*mut *mut u8);

unsafe impl Send for Weak {}
unsafe impl Sync for Weak {}

impl Weak {
    pub fn new(obj: *mut u8) -> Weak {
        let link = alloc_atomic(std::mem::size_of::<*mut u8>()) as *mut *mut u8;
        unsafe {
            link.write(obj);
            let base = GC_base(obj as *mut c_void);
            if !base.is_null() {
                GC_general_register_disappearing_link(link as *mut *mut c_void, base);
            }
        }
        Weak(link)
    }

    pub fn raw(&self) -> UPtr {
        UPtr { p: self.0 as *mut u8 }
    }

    pub fn from_raw(raw: UPtr) -> Weak {
        Weak(raw.p as *mut *mut u8)
    }

    pub fn upgrade(&self) -> *mut u8 {
        extern "C" fn read(link: *mut c_void) -> *mut c_void {
            unsafe { *(link as *mut *mut c_void) }
        }
        unsafe { GC_call_with_alloc_lock(read, self.0 as *mut c_void) as *mut u8 }
    }

    /// The object's address, or null once it is freed. A caller holding
    /// a pointer to an object at that address may compare: the collector
    /// clears the reference before it reuses the memory.
    pub fn get(&self) -> *mut u8 {
        unsafe { std::ptr::read_volatile(self.0) }
    }
}

/// The collector's warnings, about large blocks it may keep alive by
/// mistake, are not the program's output.
extern "C" fn no_warning(_: *const u8, _: usize) {}

/// A full collection.
pub fn collect() {
    explicitly(|| unsafe { GC_gcollect() })
}

/// A full collection, then the free heap given back to the system
/// (debug.FreeOSMemory).
pub fn collect_and_unmap() {
    explicitly(|| unsafe { GC_gcollect_and_unmap() })
}

/// The collections asked for (runtime.GC, debug.FreeOSMemory).
static FORCED: AtomicU64 = AtomicU64::new(0);

/// How many collections were asked for.
pub fn forced_collections() -> u64 {
    FORCED.load(Ordering::Relaxed)
}

/// GOGC's percentage, -1 for off.
pub fn gc_percent() -> i32 {
    *GC_PERCENT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs a collection asked for: Go's runtime.GC collects with GOGC=off
/// too, and the collector disabled skips collections asked for.
fn explicitly(collect: impl FnOnce()) {
    FORCED.fetch_add(1, Ordering::Relaxed);
    let percent = GC_PERCENT.lock().unwrap_or_else(|e| e.into_inner());
    if *percent < 0 {
        unsafe { GC_enable() };
        collect();
        unsafe { GC_disable() };
    } else {
        drop(percent);
        collect();
    }
}

// ---- Threads.

#[repr(C)]
pub(crate) struct StackBase {
    mem_base: *mut c_void,
}

pub use crate::platform::Thread;

/// The functions of threads made and not yet registered. Between
/// pthread_create and the new thread's registration, nothing the
/// collector scans may hold the function but this.
static STARTING: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

fn register_this_thread() {
    unsafe {
        let mut sb = StackBase { mem_base: std::ptr::null_mut() };
        if GC_get_stack_base(&mut sb) != 0 {
            crate::print::write_fd(2, b"fatal error: go2rust: cannot find a thread's stack\n");
            std::process::abort();
        }
        #[cfg(unix)]
        crate::platform::register(|| {
            GC_register_my_thread(&sb);
        });
        #[cfg(windows)]
        {
            GC_register_my_thread(&sb);
            crate::platform::thread_registered(sb.mem_base.cast());
        }
    }
    crate::platform::after_thread_locals_drop(end);
    THREAD_LOCALS.with(|r| r.set(root_thread_locals()));
}

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RunsGo {
    Always,
    WhenCalledBack,
}

#[cfg(windows)]
this_thread! {
    static RUNS_GO: std::cell::Cell<RunsGo> = const { std::cell::Cell::new(RunsGo::Always) };
}

#[cfg(windows)]
pub(crate) fn runs_go_on_this_thread() -> RunsGo {
    if !crate::platform::is_registered() {
        register_this_thread();
        RUNS_GO.set(RunsGo::WhenCalledBack);
    }
    RUNS_GO.get()
}

pub(crate) extern "C" fn start(arg: *mut c_void) -> *mut c_void {
    #[cfg(unix)]
    crate::platform::start_with_the_mask_at_start();
    register_this_thread();
    let f = if arg.is_null() { Box::new(Box::new(run_finalizers) as Box<dyn FnOnce() + Send>) } else { started(arg) };
    // A panic must not unwind into C. The runtime reports a goroutine's
    // panic before it gets here.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::ptr::null_mut()
}

this_thread! {
    static THREAD_LOCALS: std::cell::Cell<Option<std::ops::Range<*mut u8>>> = const { std::cell::Cell::new(None) };
}

extern "C" fn end() {
    unsafe {
        if let Some(r) = THREAD_LOCALS.with(std::cell::Cell::take) {
            GC_remove_roots(r.start as *mut c_void, r.end as *mut c_void);
        }
        #[cfg(unix)]
        crate::platform::unregister(|| {
            GC_unregister_my_thread();
        });
        #[cfg(windows)]
        {
            crate::platform::thread_unregistered();
            GC_unregister_my_thread();
        }
    }
}

fn started(arg: *mut c_void) -> Box<Box<dyn FnOnce() + Send>> {
    let mut starting = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    let i = starting.iter().position(|a| *a == arg as usize).expect("go2rust: a thread started that spawn did not make");
    starting.swap_remove(i);
    drop(starting);
    // SAFETY: spawn passes a leaked Box of this type.
    unsafe { Box::from_raw(arg as *mut Box<dyn FnOnce() + Send>) }
}

/// Runs `f` on a new thread with a stack of `stack` bytes.
pub fn spawn(stack: usize, f: impl FnOnce() + Send + 'static) -> Thread {
    let f: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(move || {
        f();
        THREADS.fetch_sub(1, Ordering::SeqCst);
    }));
    let arg = Box::into_raw(f) as *mut c_void;
    THREADS.fetch_add(1, Ordering::SeqCst);
    crate::native::runtime_debug::check_max_threads();
    STARTING.lock().unwrap_or_else(|e| e.into_inner()).push(arg as usize);
    register_threads();
    crate::platform::spawn(stack, arg)
}

static THREADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

pub(crate) fn threads() -> usize {
    THREADS.load(Ordering::SeqCst)
}

fn root_thread_locals() -> Option<std::ops::Range<*mut u8>> {
    let r = crate::platform::thread_locals_off_stack()?;
    add_roots(r.start, r.end);
    Some(r)
}

/// Has the collector scan `[lo, hi)` as roots at every collection: memory
/// outside its heap that holds pointers into it.
pub fn add_roots(lo: *mut u8, hi: *mut u8) {
    // SAFETY: the range is mapped memory the caller keeps.
    unsafe { GC_add_roots(lo as *mut c_void, hi as *mut c_void) }
}
