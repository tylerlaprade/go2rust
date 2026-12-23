#[path = "../../src/mem.rs"]
pub mod mem;
#[cfg(test)]
mod sharing;
#[path = "../../src/slice.rs"]
pub mod slice;

mod gc {
    pub fn alloc_no_pointers<T: crate::mem::Zero>(n: usize) -> *mut T {
        let values: Vec<T> = (0..n).map(|_| T::zero()).collect();
        Box::leak(values.into_boxed_slice()).as_mut_ptr()
    }
}

mod string {
    pub struct GoString;

    impl GoString {
        pub fn as_bytes(&self) -> &[u8] {
            unreachable!()
        }
    }
}

mod go {
    pub struct Type(usize);

    impl Type {
        pub fn size(&self) -> usize {
            self.0
        }
    }

    pub trait GoValue: crate::mem::Zero + Clone + 'static {
        fn go_type() -> &'static Type;
    }

    impl GoValue for isize {
        fn go_type() -> &'static Type {
            &Type(std::mem::size_of::<isize>())
        }
    }

    pub fn has_pointers(_: &Type) -> bool {
        false
    }

    pub fn go_index(i: isize, len: usize) -> usize {
        usize::try_from(i).ok().filter(|i| *i < len).unwrap()
    }
}

mod panic {
    #[derive(Debug)]
    pub enum Bounds {
        Index,
        SliceAlen,
        SliceAcap,
        SliceB,
        Slice3Alen,
        Slice3Acap,
        Slice3B,
        Slice3C,
        Convert,
    }

    pub fn bounds(kind: Bounds, i: isize, len: isize) -> ! {
        panic!("{kind:?} {i} with length {len}")
    }

    pub fn runtime_error(message: &str) -> ! {
        panic!("{message}")
    }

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
    fn pointer_operations() {
        both_alignments(|p| {
            let mut value = p.load();
            value.count = 3;
            p.store(value);
            p.with_mut(|s| s.count += 2);
            assert_eq!(p.with(|s| s.count), 5);
        });
        let mut pair = Pair { a: 1, b: 2 };
        let p = Ptr::from_raw(std::ptr::from_mut(&mut pair));
        let b = p.project(|v| &mut v.b);
        b.store(7);
        assert_eq!(p.load().b, 7);
        assert_eq!(p.load().a, 1);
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
    #[should_panic(expected = "nil pointer")]
    fn read_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        let _ = get!(p.grid.0[go_index(0, 2)][go_index(9, 2)]);
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn write_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        set!(p.grid.0[go_index(9, 2)][go_index(0, 2)] = 1);
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn address_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        let _ = addr!(p.grid.0[go_index(0, 2)][go_index(9, 2)]);
    }

    #[test]
    fn indices_run_once_in_order() {
        both_alignments(|p| {
            let order = Cell::new(0);
            let index = |i: isize| {
                order.set(order.get() * 10 + i);
                go_index(i - 1, 2)
            };
            set!(p.grid.0[index(1)][index(2)] = 42);
            assert_eq!(order.get(), 12);
            assert_eq!(get!(p.grid.0[0][1]), 42);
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
