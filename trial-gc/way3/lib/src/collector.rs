use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;

extern crate gort_collector as _;

unsafe extern "C" {
    fn GC_malloc(size: usize) -> *mut c_void;
    fn GC_memalign(align: usize, size: usize) -> *mut c_void;
    fn GC_realloc(at: *mut c_void, size: usize) -> *mut c_void;
    fn GC_free(at: *mut c_void);
}

struct Collected;

#[global_allocator]
static HEAP: Collected = Collected;

const ALIGNED: usize = 16;

unsafe impl GlobalAlloc for Collected {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() <= ALIGNED {
            unsafe { GC_malloc(l.size()).cast() }
        } else {
            unsafe { GC_memalign(l.align(), l.size()).cast() }
        }
    }

    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        unsafe { self.alloc(l) }
    }

    unsafe fn dealloc(&self, at: *mut u8, l: Layout) {
        if l.align() <= ALIGNED {
            unsafe { GC_free(at.cast()) }
        }
    }

    unsafe fn realloc(&self, at: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if l.align() <= ALIGNED {
            return unsafe { GC_realloc(at.cast(), size).cast() };
        }
        let new = unsafe { GC_memalign(l.align(), size).cast::<u8>() };
        unsafe { new.copy_from_nonoverlapping(at, l.size().min(size)) };
        new
    }
}
