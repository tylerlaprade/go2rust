#[path = "../../src/mem.rs"]
pub mod mem;
#[path = "../../src/place.rs"]
pub mod place;
#[cfg(test)]
mod sharing;
#[path = "../../src/slice.rs"]
pub mod slice;

pub use mem::Ptr;

mod gc {
    pub fn alloc_known_unaliased<T: crate::mem::Zero>() -> *mut T {
        alloc_no_pointers(1)
    }

    pub fn alloc_no_pointers<T: crate::mem::Zero>(n: usize) -> *mut T {
        let values: Vec<T> = (0..n).map(|_| T::zero()).collect();
        Box::leak(values.into_boxed_slice()).as_mut_ptr()
    }

    pub fn alloc_no_pointers_zeroed_from<T: crate::mem::Zero>(n: usize, first_zero: usize) -> *mut T {
        let mut values = Box::<[T]>::new_uninit_slice(n);
        for value in &mut values[first_zero..] {
            value.write(T::zero());
        }
        Box::leak(values).as_mut_ptr().cast()
    }
}

mod native {
    pub fn fatal(_: &crate::GoString) -> ! {
        unreachable!()
    }
}

pub use string::GoString;

mod string {
    #[derive(Clone, Copy)]
    pub struct GoString;

    impl GoString {
        pub fn lit(_: &'static str) -> GoString {
            GoString
        }

        pub fn as_bytes(&self) -> &[u8] {
            unreachable!()
        }

        pub fn byte_at(&self, _: impl crate::slice::Index) -> u8 {
            unreachable!()
        }
    }
}

mod iface {
    pub trait GoHash {}
}

mod map {
    use std::marker::PhantomData;

    pub struct Map<K, V>(PhantomData<(K, V)>);

    impl<K, V> Clone for Map<K, V> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<K, V> Copy for Map<K, V> {}

    impl<K, V> Map<K, V> {
        pub fn get(&self, _: &K) -> V {
            unreachable!()
        }

        pub fn insert(&self, _: K, _: V) {
            unreachable!()
        }
    }
}

mod go {
    use crate::mem::Ptr;
    use crate::slice::{Index, Slice};

    pub trait GoType {}

    impl<T> Slice<T> {
        pub fn elem_ptr(&self, i: impl Index) -> Ptr<T> {
            self.index_addr(i)
        }
    }

    pub struct Type(usize);

    impl Type {
        pub fn size(&self) -> usize {
            self.0
        }
    }

    pub trait GoValue: crate::mem::Zero + Clone + 'static {
        fn go_type() -> &'static Type;
    }

    impl<T: crate::mem::Zero + Clone + 'static> GoValue for T {
        fn go_type() -> &'static Type {
            &Type(std::mem::size_of::<T>())
        }
    }

    pub fn has_pointers(_: &Type) -> bool {
        false
    }

    pub trait GoNum: Copy {
        const IS_SIGNED: bool;
        fn to_i64(self) -> i64;
        fn from_i64(v: i64) -> Self;
    }

    impl GoNum for isize {
        const IS_SIGNED: bool = true;
        fn to_i64(self) -> i64 {
            self as i64
        }
        fn from_i64(v: i64) -> Self {
            v as isize
        }
    }

    pub fn go_convert<A: GoNum, B: GoNum>(a: A) -> B {
        B::from_i64(a.to_i64())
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

    pub fn bounds<I: crate::slice::Index>(kind: Bounds, i: I, len: isize) -> ! {
        bounds_of(kind, i.at(), I::SIGNED, len)
    }

    pub fn bounds_of(kind: Bounds, i: isize, signed: bool, len: isize) -> ! {
        if signed {
            panic!("{kind:?} {i} with length {len}")
        }
        panic!("{kind:?} {} with length {len}", i as usize)
    }

    pub fn runtime_error(message: &str) -> ! {
        panic!("{message}")
    }

    pub fn nil_deref() -> ! {
        panic!("nil pointer")
    }

    pub fn nil_deref_to_write() -> ! {
        nil_deref()
    }

    pub fn index_out_of_range(i: impl crate::slice::Index, len: isize) -> ! {
        panic!("index {} with length {len}", i.at())
    }

    pub fn value_method_nil(_: &str, _: &str) -> ! {
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::mem::{Ptr, Zero};
    use super::place::Place;
    use super::slice::{GoArray, GoSeq, Slice};
    use crate::place::NamedVariable;
    use crate::{addr, get, set};
    use std::{cell::Cell, panic, thread};

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Pair {
        a: u64,
        b: u64,
    }

    #[derive(Clone, Copy)]
    #[repr(transparent)]
    struct Grid([[u64; 2]; 2]);

    impl NamedVariable for Grid {
        type Elements = Ptr<[[u64; 2]; 2]>;

        fn elements_in(variable: Ptr<Self>) -> Self::Elements {
            Ptr::from_raw(variable.base().raw().cast())
        }
    }

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct State {
        pair: Pair,
        grid: Grid,
        count: u64,
    }

    impl Zero for State {
        fn zero() -> Self {
            State { pair: Pair { a: 0, b: 0 }, grid: Grid([[0; 2]; 2]), count: 0 }
        }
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
                        addr!(g.0[1][1]).store(i);
                    }
                });
            });
            assert_eq!(get!(p.pair.b), 16);
            assert_eq!(get!(g.0[0][1]), 17);
            assert_eq!(get!(p.grid.0[1][1]), 16);
        });
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn read_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        let _ = get!(p.grid.0[0][9]);
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn write_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        set!(p.grid.0[9][0] = 1);
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn address_checks_nil_before_array_bounds() {
        let p = Ptr::<State>::default();
        let _ = addr!(p.grid.0[0][9]);
    }

    fn check_fields<S: GoSeq<Elem = Pair>>(p: Ptr<S>, array: Ptr<[Pair; 2]>) {
        let item = || GoSeq::element(|| p, GoSeq::save(|| p), 0);
        let a = addr!((item()).a);
        a.store(7);
        set!((GoArray::elem_ptr(array, 0)).b = 0);
        assert_eq!(GoSeq::len(p), 2);
        assert_eq!(GoSeq::cap(p), 2);
        thread::scope(|scope| {
            scope.spawn(|| {
                assert_eq!(get!((GoArray::elem_ptr(array, 0)).a), 7);
                assert_eq!(get!((item()).a), 7);
                assert_eq!(a.load(), 7);
            });
            scope.spawn(|| {
                set!((item()).b = 1);
            });
        });
        assert_eq!(get!((item()).b), 1);
        a.store(8);
        assert_eq!(get!((item()).a), 8);
        assert_eq!(get!((GoArray::elem_ptr(array, 0)).b), 1);
    }

    #[test]
    fn generic_elements_have_independent_fields() {
        both_alignments(|storage| {
            let pairs = storage.cast::<[Pair; 2]>();
            check_fields(pairs, pairs);
            both_alignments(|header| {
                let slice = header.cast::<Slice<Pair>>();
                slice.store(Slice::from_raw(pairs.raw().cast::<Pair>(), 2, 2));
                check_fields(slice, pairs);
                let pointer = header.cast::<Ptr<[Pair; 2]>>();
                pointer.store(pairs);
                check_fields(pointer, pairs);
            });
        });
    }

    #[test]
    fn only_sequence_handles_are_saved() {
        let mut a = [1, 2];
        let p = Ptr::from_raw(&raw mut a);
        let calls = Cell::new(0);
        let place = || {
            calls.set(calls.get() + 1);
            p
        };
        let saved = GoSeq::save(place);
        assert_eq!(calls.get(), 0);
        p.store([3, 4]);
        GoSeq::element(place, saved, 0).store(5);
        assert_eq!(calls.get(), 1);
        assert_eq!(p.load(), [5, 4]);
        let mut s = Slice::from_raw(p.raw().cast::<i32>(), 2, 2);
        let sp = Ptr::from_raw(&raw mut s);
        let base = || {
            calls.set(calls.get() + 1);
            sp
        };
        let first = GoSeq::save(base);
        assert_eq!(calls.get(), 2);
        sp.store(Slice::default());
        GoSeq::element(base, first, 1).store(6);
        assert_eq!(calls.get(), 2);
        let mut q = p;
        let qp = Ptr::from_raw(&raw mut q);
        let old = GoSeq::save(|| qp);
        qp.store(Ptr::default());
        GoSeq::element(|| qp, old, 0).store(7);
        assert_eq!(a, [7, 6]);
    }

    #[test]
    fn generic_local_reads_and_updates() {
        fn increment<S: GoSeq<Elem = i32>>(mut values: S) -> S {
            let saved = GoSeq::save(|| Ptr::from_raw((&raw const values) as *mut S));
            let old = GoSeq::element(|| Ptr::from_raw((&raw const values) as *mut S), saved, 0).load();
            GoSeq::element(|| Ptr::from_raw(&raw mut values), saved, 0).store(old + 1);
            values
        }
        let mut array = [3, 4];
        assert_eq!(increment(array), [4, 4]);
        let p = Ptr::from_raw(&raw mut array);
        let slice = Slice::from_raw(p.raw().cast::<i32>(), 2, 2);
        increment(slice);
        assert_eq!(p.load(), [4, 4]);
        increment(p);
        assert_eq!(p.load(), [5, 4]);
    }

    #[test]
    #[should_panic(expected = "nil pointer")]
    fn generic_nil_array_pointer_checks_nil_before_bounds() {
        let mut a = Ptr::<[u64; 2]>::default();
        let p = Ptr::from_raw(&raw mut a);
        assert_eq!(GoSeq::len(p), 2);
        assert_eq!(GoSeq::cap(p), 2);
        let saved = GoSeq::save(|| p);
        GoSeq::element(|| p, saved, 9);
    }

    #[test]
    fn indices_run_once_in_order() {
        both_alignments(|p| {
            let order = Cell::new(0);
            let index = |i: isize| {
                order.set(order.get() * 10 + i);
                i - 1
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
            assert_eq!(step.replace(2), 1);
            p
        };
        let value = || {
            assert_eq!(step.replace(1), 0);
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
