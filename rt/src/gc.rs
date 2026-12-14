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
//! whole stack mapping, from pthread_getattr_np, because glibc keeps the
//! thread's thread-local storage at the top of that mapping: Boehm's own
//! GC_pthread_create would scan the stack only from its start routine's
//! frame down, and miss it. The process's first thread keeps its
//! thread-local storage apart; `init` registers that block as a root.

use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

extern "C" {
    fn GC_init();
    fn GC_set_warn_proc(f: extern "C" fn(*const u8, usize));
    fn GC_malloc(n: usize) -> *mut c_void;
    fn GC_malloc_atomic(n: usize) -> *mut c_void;
    fn GC_memalign(align: usize, n: usize) -> *mut c_void;
    fn GC_free(p: *mut c_void);
    fn GC_realloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn GC_add_roots(lo: *mut c_void, hi: *mut c_void);
    fn GC_gcollect();
    fn GC_get_heap_usage_safe(heap: *mut usize, free: *mut usize, unmapped: *mut usize, since_gc: *mut usize, total: *mut usize);
    fn GC_get_gc_no() -> usize;
    fn GC_base(p: *mut c_void) -> *mut c_void;
    fn GC_register_finalizer(obj: *mut c_void, f: Option<extern "C" fn(*mut c_void, *mut c_void)>, cd: *mut c_void, ofn: *mut c_void, ocd: *mut *mut c_void);
    fn GC_set_finalize_on_demand(on: i32);
    fn GC_set_finalizer_notifier(f: extern "C" fn());
    fn GC_invoke_finalizers() -> i32;
    fn GC_general_register_disappearing_link(link: *mut *mut c_void, obj: *const c_void) -> i32;
    fn GC_allow_register_threads();
    fn GC_alloc_lock();
    fn GC_alloc_unlock();
    fn GC_get_my_stackbottom(sb: *mut StackBase) -> *mut c_void;
    fn GC_set_stackbottom(thread: *mut c_void, sb: *const StackBase);
    fn GC_get_push_other_roots() -> Option<extern "C" fn()>;
    fn GC_set_push_other_roots(f: Option<extern "C" fn()>);
    fn GC_push_all_eager(lo: *mut c_void, hi: *mut c_void);
    fn GC_get_stack_base(sb: *mut StackBase) -> i32;
    fn GC_register_my_thread(sb: *const StackBase) -> i32;
    fn GC_unregister_my_thread() -> i32;
    fn GC_expand_hp(n: usize) -> i32;
    fn GC_get_heap_size() -> usize;
    fn GC_set_free_space_divisor(d: usize);
    fn GC_disable();
    fn GC_enable();
    fn GC_gcollect_and_unmap();
    fn GC_set_on_collection_event(f: Option<extern "C" fn(std::ffi::c_int)>);
    fn pthread_create(t: *mut u64, attr: *const PthreadAttr, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(t: u64, ret: *mut *mut c_void) -> i32;
    fn pthread_detach(t: u64) -> i32;
    fn pthread_attr_init(a: *mut PthreadAttr) -> i32;
    fn pthread_attr_setstacksize(a: *mut PthreadAttr, n: usize) -> i32;
    fn pthread_attr_destroy(a: *mut PthreadAttr) -> i32;
    fn dl_iterate_phdr(f: extern "C" fn(*const PhdrInfo, usize, *mut c_void) -> i32, data: *mut c_void) -> i32;
}

/// The global allocator: the collector's heap.
pub struct Collected;

/// The collector's own alignment.
const GRANULE: usize = 16;

unsafe impl GlobalAlloc for Collected {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() <= GRANULE {
            GC_malloc(l.size()) as *mut u8
        } else {
            GC_memalign(l.align(), l.size()) as *mut u8
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        // The collector clears what it allocates.
        self.alloc(l)
    }

    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        GC_free(p as *mut c_void)
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if l.align() <= GRANULE {
            return GC_realloc(p as *mut c_void, n) as *mut u8;
        }
        let q = self.alloc(Layout::from_size_align_unchecked(n, l.align()));
        std::ptr::copy_nonoverlapping(p, q, l.size().min(n));
        self.dealloc(p, l);
        q
    }
}

/// `n` bytes that hold no pointers, such as a string's: the collector
/// does not scan them. Their contents are undefined.
#[inline]
pub fn alloc_atomic(n: usize) -> *mut u8 {
    unsafe { GC_malloc_atomic(n) as *mut u8 }
}

/// Room for `n` (more than none) zeroed values of a type that holds no
/// pointers, which the collector does not scan (Zero::NO_POINTERS).
pub fn alloc_no_pointers<T>(n: usize) -> *mut T {
    let layout = Layout::array::<T>(n).unwrap_or_else(|_| crate::panic::plain_runtime_error("go2rust: an allocation too large"));
    // The collector's objects are aligned to 16 bytes, more than any Go
    // type needs.
    assert!(layout.align() <= 16, "go2rust: a type aligned to more than 16 bytes");
    let p = alloc_atomic(layout.size());
    if p.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    // SAFETY: a new object of layout.size() bytes.
    unsafe { std::ptr::write_bytes(p, 0, layout.size()) };
    p as *mut T
}

/// Starts the collector on the process's first thread.
pub fn init() {
    unsafe {
        GC_set_warn_proc(no_warning);
        GC_init();
        GC_allow_register_threads();
        register_first_thread_tls();
        GC_set_on_collection_event(Some(collection_event));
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
            GC_set_free_space_divisor((200 / p.max(1)).max(1) as usize);
            let min = (4usize << 20).saturating_mul(p as usize) / 100;
            let heap = GC_get_heap_size();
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

thread_local! {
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
    let h = THREAD.with(|t| t.get().0);
    debug_assert!(!h.is_null(), "go2rust: a thread switched stacks before thread_stack_top");
    let sb = StackBase { mem_base: top as *mut c_void };
    unsafe { GC_set_stackbottom(h, &sb) }
}

/// The function the collector called for other roots before
/// `push_stacks` (the threads' stacks, for one).
static OTHER_ROOTS: std::sync::OnceLock<Option<extern "C" fn()>> = std::sync::OnceLock::new();

/// Has the collector push, at each collection, the memory from `lo` to
/// `hi` of each range `each` calls it with. `each` runs with every other
/// thread stopped and must not allocate or take a lock.
pub fn push_stacks(each: fn(&mut dyn FnMut(*mut u8, *mut u8))) {
    static EACH: std::sync::OnceLock<fn(&mut dyn FnMut(*mut u8, *mut u8))> = std::sync::OnceLock::new();
    extern "C" fn push() {
        if let Some(Some(f)) = OTHER_ROOTS.get() {
            f();
        }
        if let Some(each) = EACH.get() {
            each(&mut |lo, hi| unsafe { GC_push_all_eager(lo as *mut c_void, hi as *mut c_void) });
        }
    }
    if EACH.set(each).is_ok() {
        OTHER_ROOTS.get_or_init(|| unsafe { GC_get_push_other_roots() });
        unsafe { GC_set_push_other_roots(Some(push)) };
    }
}

/// The collections so far.
pub fn collections() -> usize {
    unsafe { GC_get_gc_no() }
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
    const END: std::ffi::c_int = 5;
    match event {
        START => COLLECTION_STARTED.store(crate::native::nanotime(), Ordering::Relaxed),
        END => {
            let took = crate::native::nanotime() - COLLECTION_STARTED.load(Ordering::Relaxed);
            COLLECTING.fetch_add(took.max(0) as u64, Ordering::Relaxed);
        }
        _ => {}
    }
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
    let (mut heap, mut free, mut unmapped, mut since, mut total) = (0, 0, 0, 0, 0);
    unsafe {
        GC_get_heap_usage_safe(&mut heap, &mut free, &mut unmapped, &mut since, &mut total);
        Stats { heap, free, unmapped, total: total + since, collections: GC_get_gc_no() }
    }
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
    start_finalizer_thread();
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

/// Adds a cleanup to the object that holds `p`, which may point anywhere
/// in it: the cleanup's id and the object's inverted base address, or
/// None for an address off the collector's heap (a global), whose
/// cleanups Go never runs.
pub fn add_cleanup(p: *mut u8, f: Cleanup) -> Option<(u64, usize)> {
    let base = unsafe { GC_base(p as *mut c_void) } as *mut u8;
    if base.is_null() {
        return None;
    }
    start_finalizer_thread();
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
fn start_finalizer_thread() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        unsafe {
            GC_set_finalize_on_demand(1);
            GC_set_finalizer_notifier(finalizers_ready);
        }
        spawn(64 << 20, || loop {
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
        })
        .detach();
    });
}

/// A weak reference to an object: its address, which the collector
/// clears when it frees the object. The address is kept where the
/// collector does not look, so the reference does not keep the object.
pub struct Weak(*mut *mut u8);

unsafe impl Send for Weak {}
unsafe impl Sync for Weak {}

impl Weak {
    /// A weak reference to the object that starts at `obj`.
    pub fn new(obj: *mut u8) -> Weak {
        let link = alloc_atomic(std::mem::size_of::<*mut u8>()) as *mut *mut u8;
        unsafe {
            link.write(obj);
            GC_general_register_disappearing_link(link as *mut *mut c_void, obj as *const c_void);
        }
        Weak(link)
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

/// glibc's pthread_attr_t, with room to spare.
#[repr(C, align(8))]
struct PthreadAttr([u8; 64]);

#[repr(C)]
pub(crate) struct StackBase {
    mem_base: *mut c_void,
}

/// A thread the collector knows.
pub struct Thread(u64);

/// The functions of threads made and not yet registered. Between
/// pthread_create and the new thread's registration, nothing the
/// collector scans may hold the function but this.
static STARTING: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

extern "C" fn start(arg: *mut c_void) -> *mut c_void {
    unsafe {
        let mut sb = StackBase { mem_base: std::ptr::null_mut() };
        if GC_get_stack_base(&mut sb) != 0 {
            crate::print::write_fd(2, b"fatal error: go2rust: cannot find a thread's stack\n");
            std::process::abort();
        }
        GC_register_my_thread(&sb);
    }
    let mut starting = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    let i = starting.iter().position(|a| *a == arg as usize).expect("go2rust: a thread started that spawn did not make");
    starting.swap_remove(i);
    drop(starting);
    // SAFETY: spawn passes a leaked Box of this type.
    let f = unsafe { Box::from_raw(arg as *mut Box<dyn FnOnce() + Send>) };
    // A panic must not unwind into C. The runtime reports a goroutine's
    // panic before it gets here.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    unsafe {
        GC_unregister_my_thread();
    }
    std::ptr::null_mut()
}

/// Runs `f` on a new thread with a stack of `stack` bytes.
pub fn spawn(stack: usize, f: impl FnOnce() + Send + 'static) -> Thread {
    let f: Box<Box<dyn FnOnce() + Send>> = Box::new(Box::new(f));
    let arg = Box::into_raw(f) as *mut c_void;
    STARTING.lock().unwrap_or_else(|e| e.into_inner()).push(arg as usize);
    let mut attr = PthreadAttr([0; 64]);
    let mut t = 0u64;
    unsafe {
        pthread_attr_init(&mut attr);
        pthread_attr_setstacksize(&mut attr, stack);
        let err = pthread_create(&mut t, &attr, start, arg);
        pthread_attr_destroy(&mut attr);
        if err != 0 {
            panic!("go2rust: cannot start a thread: error {err}");
        }
    }
    Thread(t)
}

impl Thread {
    /// Waits for the thread to finish.
    pub fn join(self) {
        unsafe {
            pthread_join(self.0, std::ptr::null_mut());
        }
    }

    /// Lets the thread finish on its own.
    pub fn detach(self) {
        unsafe {
            pthread_detach(self.0);
        }
    }
}

// ---- The first thread's thread-local storage.

#[repr(C)]
struct PhdrInfo {
    addr: usize,
    name: *const u8,
    phdr: *const Phdr,
    phnum: u16,
}

#[repr(C)]
struct Phdr {
    p_type: u32,
    p_flags: u32,
    p_offset: u64,
    p_vaddr: u64,
    p_paddr: u64,
    p_filesz: u64,
    p_memsz: u64,
    p_align: u64,
}

const PT_TLS: u32 = 7;

/// The executable's TLS segment: its size and alignment.
extern "C" fn find_tls(info: *const PhdrInfo, _: usize, data: *mut c_void) -> i32 {
    // SAFETY: dl_iterate_phdr passes valid program headers; the first
    // object it reports is the executable.
    unsafe {
        let info = &*info;
        for i in 0..info.phnum as usize {
            let ph = &*info.phdr.add(i);
            if ph.p_type == PT_TLS {
                *(data as *mut (usize, usize)) = (ph.p_memsz as usize, ph.p_align.max(1) as usize);
            }
        }
    }
    1
}

/// The thread pointer, which glibc's TLS layout is measured from.
#[inline]
fn thread_pointer() -> usize {
    let tp: usize;
    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::asm!("mov {}, fs:0", out(reg) tp, options(nostack, readonly, preserves_flags));
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        std::arch::asm!("mrs {}, tpidr_el0", out(reg) tp, options(nostack, nomem, preserves_flags));
    }
    tp
}

/// Registers the executable's static TLS block of the calling thread as
/// a root. On x86-64 the block ends at the thread pointer; on arm64 it
/// starts after the 16-byte thread control block.
unsafe fn register_first_thread_tls() {
    let mut seg = (0usize, 1usize);
    dl_iterate_phdr(find_tls, &mut seg as *mut (usize, usize) as *mut c_void);
    let (size, align) = seg;
    if size == 0 {
        return;
    }
    let span = size.div_ceil(align) * align + align;
    let tp = thread_pointer();
    #[cfg(target_arch = "x86_64")]
    let (lo, hi) = (tp - span, tp);
    #[cfg(target_arch = "aarch64")]
    let (lo, hi) = (tp, tp + 16 + span);
    GC_add_roots(lo as *mut c_void, hi as *mut c_void);
}

/// Has the collector scan `[lo, hi)` as roots at every collection: memory
/// outside its heap that holds pointers into it.
pub fn add_roots(lo: *mut u8, hi: *mut u8) {
    // SAFETY: the range is mapped memory the caller keeps.
    unsafe { GC_add_roots(lo as *mut c_void, hi as *mut c_void) }
}
