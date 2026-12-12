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
    fn GC_general_register_disappearing_link(link: *mut *mut c_void, obj: *const c_void) -> i32;
    fn GC_allow_register_threads();
    fn GC_get_stack_base(sb: *mut StackBase) -> i32;
    fn GC_register_my_thread(sb: *const StackBase) -> i32;
    fn GC_unregister_my_thread() -> i32;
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

/// Starts the collector on the process's first thread.
pub fn init() {
    unsafe {
        GC_set_warn_proc(no_warning);
        GC_init();
        GC_allow_register_threads();
        register_first_thread_tls();
    }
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
    unsafe { GC_gcollect() }
}

// ---- Threads.

/// glibc's pthread_attr_t, with room to spare.
#[repr(C, align(8))]
struct PthreadAttr([u8; 64]);

#[repr(C)]
struct StackBase {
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
