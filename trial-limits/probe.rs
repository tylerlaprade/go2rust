use std::ffi::c_void;
use std::ptr::null_mut;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(at: *mut c_void, len: usize, kind: u32, access: u32) -> *mut c_void;
    fn VirtualProtect(at: *mut c_void, len: usize, access: u32, before: *mut u32) -> i32;
}

const COMMIT: u32 = 0x1000;
const RESERVE: u32 = 0x2000;
const READ_WRITE: u32 = 4;
const GUARD: u32 = 0x100;
const PAGES: usize = 5 * 4096;

fn block() -> *mut u8 {
    let block;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        std::arch::asm!("mov {}, gs:[0x30]", out(reg) block);
        #[cfg(target_arch = "aarch64")]
        std::arch::asm!("mov {}, x18", out(reg) block);
    }
    block
}

fn limit() -> *mut usize {
    unsafe { block().add(0x10).cast() }
}

fn commit(at: *mut c_void, access: u32) {
    assert!(!unsafe { VirtualAlloc(at, PAGES, COMMIT, access) }.is_null());
}

fn protect(at: *mut c_void) {
    assert_ne!(unsafe { VirtualProtect(at, PAGES, READ_WRITE | GUARD, &mut 0) }, 0);
}

const STACK: usize = 1 << 20;
const USED: usize = 64 << 10;

fn word(at: usize) -> *mut usize {
    unsafe { block().add(at).cast() }
}

fn as_the_stack_at(what: &str, low: usize, at: usize, set: fn(*mut c_void)) {
    let fields = [0x8, 0x10, 0x1478];
    let own = fields.map(|f| unsafe { word(f).read_volatile() });
    let limit = low + STACK - USED;
    let there = [low + STACK, limit, low];
    for i in 0..3 {
        unsafe { word(fields[i]).write_volatile(there[i]) };
    }
    set(at as *mut c_void);
    let after = unsafe { word(0x10).read_volatile() };
    for i in 0..3 {
        unsafe { word(fields[i]).write_volatile(own[i]) };
    }
    let change = if after == limit { "kept".into() } else { format!("became the guarded pages' start {:+#x}", after as isize - at as isize) };
    println!("LIMIT {what}: {change}");
}

fn new_guards(at: *mut c_void) {
    commit(at, READ_WRITE | GUARD);
}

fn reserve(len: usize) -> usize {
    let at = unsafe { VirtualAlloc(null_mut(), len, RESERVE, READ_WRITE) } as usize;
    assert_ne!(at, 0);
    at
}

fn neighbors(whose: &str, stack: usize, other: usize) {
    let top = other + STACK;
    as_the_stack_at(&format!("{whose}, commit new pages as guards"), stack, top - (128 << 10), new_guards);
    commit((top - (256 << 10)) as *mut c_void, READ_WRITE);
    as_the_stack_at(&format!("{whose}, commit pages in use as guards"), stack, top - (256 << 10), new_guards);
    commit((top - (384 << 10)) as *mut c_void, READ_WRITE);
    as_the_stack_at(&format!("{whose}, protect pages in use as guards"), stack, top - (384 << 10), protect);
}

fn main() {
    let warm = reserve(STACK);
    commit(warm as *mut c_void, READ_WRITE);
    protect(warm as *mut c_void);
    println!("LIMIT warm-up {:#x}", unsafe { limit().read_volatile() });
    let shared = reserve(8 * STACK);
    neighbors("the stack above, same reservation", shared + 2 * STACK, shared + 3 * STACK);
    neighbors("the second stack above, same reservation", shared + 2 * STACK, shared + 4 * STACK);
    neighbors("the stack below, same reservation", shared + 2 * STACK, shared + STACK);
    let (one, two) = (reserve(STACK), reserve(STACK));
    neighbors("a higher stack, another reservation", one.min(two), one.max(two));
    neighbors("a lower stack, another reservation", one.max(two), one.min(two));
}
