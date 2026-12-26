use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::{GoString, Ptr};

const REGION: usize = 1 << 40;
const MOST_AT_ONCE: usize = 1 << 20;

struct Home {
    name: GoString,
    root: usize,
}

struct Root {
    low: AtomicUsize,
    high: AtomicUsize,
    frame: AtomicUsize,
    next_free: AtomicUsize,
}

struct Region {
    base: usize,
    page: usize,
    used: AtomicUsize,
    homes: *mut Home,
    roots: *const Root,
    roots_made: AtomicUsize,
    first_free_root: Mutex<usize>,
}

unsafe impl Send for Region {}
unsafe impl Sync for Region {}

const NO_ROOT: usize = 0;

static MADE: OnceLock<Region> = OnceLock::new();

fn region() -> &'static Region {
    MADE.get_or_init(|| {
        let page = crate::stack::page();
        let reserve = |len| {
            let p = crate::platform::reserve(len);
            assert!(!p.is_null(), "go2rust: no address space to watch variables in");
            p
        };
        Region {
            base: reserve(REGION) as usize,
            page,
            used: AtomicUsize::new(0),
            homes: reserve(REGION / page * size_of::<Home>()).cast(),
            roots: reserve(MOST_AT_ONCE * size_of::<Root>()).cast(),
            roots_made: AtomicUsize::new(1),
            first_free_root: Mutex::new(NO_ROOT),
        }
    })
}

impl Region {
    fn root(&self, i: usize) -> &Root {
        unsafe { &*self.roots.add(i) }
    }

    fn home_of(&self, address: usize) -> *mut Home {
        unsafe { self.homes.add((address - self.base) / self.page) }
    }

    fn holds(&self, address: usize) -> bool {
        (self.base..self.base + self.used.load(Ordering::SeqCst)).contains(&address)
    }

    fn take_root(&self) -> usize {
        let mut first = self.first_free_root.lock().unwrap();
        if *first == NO_ROOT {
            let made = self.roots_made.fetch_add(1, Ordering::SeqCst);
            assert!(made < MOST_AT_ONCE, "go2rust: more than {MOST_AT_ONCE} variables watched at once");
            return made;
        }
        let next = self.root(*first).next_free.load(Ordering::SeqCst);
        std::mem::replace(&mut *first, next)
    }

    fn give_root_back(&self, i: usize) {
        let mut first = self.first_free_root.lock().unwrap();
        self.root(i).next_free.store(*first, Ordering::SeqCst);
        *first = i;
    }

    fn end(&self, i: usize) {
        let root = self.root(i);
        let low = root.low.swap(0, Ordering::SeqCst);
        if low != 0 {
            crate::platform::make_unreachable(low as *mut u8, root.high.load(Ordering::SeqCst) - low);
            self.give_root_back(i);
        }
    }
}

pub(crate) fn each_root(push: &mut dyn FnMut(*mut u8, *mut u8)) {
    let Some(region) = MADE.get() else { return };
    for i in 1..region.roots_made.load(Ordering::SeqCst).min(MOST_AT_ONCE) {
        let root = region.root(i);
        let low = root.low.load(Ordering::SeqCst);
        if low != 0 {
            push(low as *mut u8, root.high.load(Ordering::SeqCst) as *mut u8);
        }
    }
}

#[inline(never)]
pub fn home<T>(value: T) -> Ptr<T> {
    let region = region();
    let here = 0u8;
    let len = size_of::<T>().max(1).next_multiple_of(region.page);
    let offset = region.used.fetch_add(len, Ordering::SeqCst);
    assert!(offset + len <= REGION, "go2rust: no room left to watch another variable");
    let low = region.base + offset;
    unsafe { (low as *mut T).write(value) };
    let i = region.take_root();
    let root = region.root(i);
    root.frame.store(&raw const here as usize, Ordering::SeqCst);
    root.high.store(low + size_of::<T>(), Ordering::SeqCst);
    root.low.store(low, Ordering::SeqCst);
    unsafe { region.home_of(low).write(Home { name: GoString::default(), root: i }) };
    Ptr::from_raw(low as *mut T)
}

pub struct End {
    low: usize,
    root: usize,
}

pub fn end<T>(home: Ptr<T>, name: GoString) -> End {
    let low = home.raw() as usize;
    let kept = unsafe { &mut *region().home_of(low) };
    kept.name = name;
    End { low, root: kept.root }
}

impl crate::Zero for End {
    fn zero() -> Self {
        End { low: 0, root: NO_ROOT }
    }
}

impl Drop for End {
    fn drop(&mut self) {
        let region = region();
        if region.root(self.root).low.load(Ordering::SeqCst) == self.low {
            region.end(self.root);
        }
    }
}

pub(crate) fn frames_dropped_below(landing: *const u8) {
    let Some(region) = MADE.get() else { return };
    let here = 0u8;
    let dropped = &raw const here as usize..landing as usize;
    for i in 1..region.roots_made.load(Ordering::SeqCst).min(MOST_AT_ONCE) {
        let root = region.root(i);
        if root.low.load(Ordering::SeqCst) != 0 && dropped.contains(&root.frame.load(Ordering::SeqCst)) {
            region.end(i);
        }
    }
}

pub(crate) fn variable_that_ended(address: *const u8) -> Option<GoString> {
    let region = MADE.get()?;
    region.holds(address as usize).then(|| unsafe { (*region.home_of(address as usize)).name })
}
