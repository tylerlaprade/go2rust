unsafe extern "C" {
    fn GC_gcollect();
    fn GC_get_heap_size() -> usize;
    fn GC_get_free_bytes() -> usize;
}

pub fn live() -> isize {
    unsafe {
        GC_gcollect();
        GC_get_heap_size() as isize - GC_get_free_bytes() as isize
    }
}
