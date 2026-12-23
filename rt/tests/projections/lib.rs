#[path = "../../src/mem.rs"]
pub mod mem;
#[path = "../../src/projection.rs"]
mod projection;

mod gc {
    pub fn alloc_no_pointers<T>(_: usize) -> *mut T {
        unreachable!()
    }
}

mod panic {
    pub fn nil_deref() -> ! {
        panic!("nil pointer")
    }

    pub fn index_out_of_range(i: isize, len: isize) -> ! {
        panic!("index {i} with length {len}")
    }

    pub fn value_method_nil(_: &str, _: &str) -> ! {
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::mem::Ptr;
    use crate::{addr, get, set};
    use std::{cell::Cell, panic, thread};

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Pair {
        a: u64,
        b: u64,
    }

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Grid([[u64; 2]; 2]);

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct State {
        pair: Pair,
        grid: Grid,
        count: u64,
    }

    fn both_alignments(test: impl Fn(Ptr<State>)) {
        for offset in [0, 1] {
            let mut words = [0u64; 8];
            let raw = words
                .as_mut_ptr()
                .cast::<u8>()
                .wrapping_add(offset)
                .cast::<State>();
            assert_eq!(raw.is_aligned(), offset == 0);
            test(Ptr::from_raw(raw));
        }
    }

    fn go_index(i: isize, len: usize) -> usize {
        if i < 0 || i as usize >= len {
            super::panic::index_out_of_range(i, len as isize);
        }
        i as usize
    }

    #[test]
    fn separate_locations() {
        both_alignments(|p| {
            let g = addr!(p.grid);
            let a = addr!(g.0[0]);
            thread::scope(|scope| {
                scope.spawn(|| {
                    for _ in 0..16 {
                        assert_eq!(get!(p.pair.a), 0);
                        assert_eq!(get!(a[0]), 0);
                    }
                });
                scope.spawn(|| {
                    for i in 1..=16 {
                        set!(p.pair.b = i);
                        set!(a[1] = i + 1);
                    }
                });
                scope.spawn(|| {
                    for i in 1..=16 {
                        addr!(g.0[go_index(1, 2)][go_index(1, 2)]).store(i);
                    }
                });
            });
            assert_eq!(get!(p.pair.b), 16);
            assert_eq!(get!(g.0[go_index(0, 2)][go_index(1, 2)]), 17);
            assert_eq!(get!(p.grid.0[1][1]), 16);
        });
    }

    #[test]
    fn operands_before_nil_check() {
        let p = Ptr::<State>::default();
        let step = Cell::new(0);
        let root = || {
            assert_eq!(step.replace(1), 0);
            p
        };
        let value = || {
            assert_eq!(step.replace(2), 1);
            1
        };
        assert!(
            panic::catch_unwind(panic::AssertUnwindSafe(|| {
                set!((root()).count = value());
            }))
            .is_err()
        );
        assert_eq!(step.get(), 2);
        assert!(panic::catch_unwind(|| get!(p.count)).is_err());
        assert!(panic::catch_unwind(|| addr!(p.count)).is_err());
    }

    impl Pair {
        fn after(&self, f: impl FnOnce()) -> u64 {
            f();
            self.a
        }
    }

    #[test]
    fn copy_before_call() {
        both_alignments(|p| {
            set!(p.pair.a = 3);
            assert_eq!(get!(p.pair).after(|| set!(p.pair.a = 9)), 3);
            set!(p.count = get!(p.count) + 1);
            assert_eq!(get!(p.count), 1);
        });
    }
}
