use crate::go::GoType;
use crate::iface::GoHash;
use crate::map::Map;
use crate::mem::{Global, Ptr, Zero};
use crate::slice::{Index, Slice};
use crate::string::GoString;
use std::marker::PhantomData;

#[macro_export]
macro_rules! addr {
    ($package:ident::$global:ident $($path:tt)*) => {
        $crate::addr!(($package::$global) $($path)*)
    };
    ($root:tt) => {
        $root.itself()
    };
    ($root:tt .0 [$head:expr] $($path:tt)*) => {{
        let place_ = $crate::place::Named::elements(&$root);
        $crate::addr!(place_ [$head] $($path)*)
    }};
    ($root:tt [$head:expr] $([$more:expr])* $(.$field:tt $([$index:expr])*)*) => {{
        let place_ = $root.at($head);
        $(let place_ = place_.at($more);)*
        $(
            let place_ = place_.base();
            let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$field });
            $(let place_ = place_.at($index);)*
        )*
        place_
    }};
    ($root:tt .$first:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)*) => {{
        let place_ = $root.base();
        let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$first });
        $(let place_ = place_.at($head);)*
        $(
            let place_ = place_.base();
            let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$field });
            $(let place_ = place_.at($index);)*
        )*
        place_
    }};
}

#[macro_export]
macro_rules! get {
    ($root:tt) => {
        *&$root.load()
    };
    ($package:ident::$global:ident) => {
        *&$package::$global.load()
    };
    (* $pointer:expr) => {
        *&$pointer.load()
    };
    ($($path:tt)*) => {
        *&$crate::addr!($($path)*).load()
    };
}

#[macro_export]
macro_rules! set {
    ($package:ident::$global:ident $($path:tt)*) => {
        $crate::set!(($package::$global) $($path)*)
    };
    ($root:tt = $value:expr) => {{
        let next_ = $value;
        $root.to_set().store(next_)
    }};
    ($root:tt .0 [$head:expr] $([$more:expr])* $(.$field:tt $([$index:expr])*)* = $value:expr) => {{
        let next_ = $value;
        let place_ = $crate::place::Named::elements(&$root);
        $crate::set!(place_ [$head] $([$more])* $(.$field $([$index])*)* = next_)
    }};
    ($root:tt [$head:expr] $([$more:expr])* $(.$field:tt $([$index:expr])*)* = $value:expr) => {{
        let next_ = $value;
        let place_ = $root.at($head);
        $(let place_ = place_.at($more);)*
        $(
            let place_ = place_.to_set().base();
            let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$field });
            $(let place_ = place_.whole().at($index);)*
        )*
        place_.to_set().store(next_)
    }};
    ($root:tt .$first:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* = $value:expr) => {{
        let next_ = $value;
        let place_ = $root.to_set().base();
        let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$first });
        $(let place_ = place_.whole().at($head);)*
        $(
            let place_ = place_.to_set().base();
            let place_ = place_.within(unsafe { &raw mut (*place_.raw()).$field });
            $(let place_ = place_.whole().at($index);)*
        )*
        place_.to_set().store(next_)
    }};
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* += $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), +=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* -= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), -=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* *= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), *=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* /= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), /=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* %= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), %=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* &= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), &=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* |= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), |=, $value)
    };
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* ^= $value:expr) => {
        $crate::update!($crate::addr!($root $([$head])* $(.$field $([$index])*)*), ^=, $value)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! update {
    ($place:expr, $op:tt, $value:expr) => {{
        let place_ = $place;
        let mut next_ = place_.load();
        next_ $op $value;
        place_.store(next_)
    }};
}

#[macro_export]
macro_rules! variadic {
    ($($value:expr),* $(,)?) => {
        $crate::go::Variadic($crate::Slice::from(std::vec![$($value),*]))
    };
}

#[macro_export]
macro_rules! args {
    ($($value:expr),* $(,)?) => {
        $crate::variadic![$($crate::Iface::new($value)),*]
    };
}

pub trait Place {
    fn base(self) -> Self;
}

impl<T> Place for Ptr<T> {
    #[inline(always)]
    fn base(self) -> Self {
        if self.is_nil() {
            crate::panic::nil_deref()
        }
        self
    }
}

impl<T> Ptr<T> {
    #[inline(always)]
    pub fn itself(self) -> Ptr<T> {
        self
    }

    #[inline(always)]
    pub fn within<U>(&self, part: *mut U) -> Ptr<U> {
        Ptr::from_raw(part)
    }
}

impl<T> Ptr<Ptr<T>> {
    #[inline(always)]
    pub fn base(self) -> Ptr<T> {
        self.load().base()
    }
}

pub trait Access {
    fn nil() -> !;
}

pub struct Read;

impl Access for Read {
    fn nil() -> ! {
        crate::panic::nil_deref()
    }
}

pub struct Write<T>(PhantomData<T>);

impl<T: Zero> Access for Write<T> {
    fn nil() -> ! {
        if stores_a_number_first::<T>() { crate::panic::nil_deref_to_write() } else { crate::panic::nil_deref() }
    }
}

pub(crate) const fn stores_a_number_first<T: Zero>() -> bool {
    const WORD: usize = size_of::<usize>();
    const LARGEST_IN_REGISTERS: usize = 4 * WORD;
    const LARGEST_COPIED_IN_LINE: usize = if cfg!(target_arch = "aarch64") { 8 * WORD } else { 2 * WORD };
    if T::COPIED_AS_A_BLOCK || size_of::<T>() > LARGEST_IN_REGISTERS {
        T::NO_POINTERS && size_of::<T>() <= LARGEST_COPIED_IN_LINE
    } else {
        !T::ONLY_POINTERS
    }
}

pub struct Target<T, A> {
    place: Ptr<T>,
    access: PhantomData<A>,
}

impl<T, A> Target<T, A> {
    #[inline(always)]
    pub fn to_set(self) -> Self {
        self
    }

    #[inline(always)]
    pub fn raw(&self) -> *mut T {
        self.place.raw()
    }

    #[inline(always)]
    pub fn within<U>(&self, part: *mut U) -> Target<U, A> {
        Target { place: Ptr::from_raw(part), access: PhantomData }
    }
}

impl<T> Target<T, Read> {
    #[inline(always)]
    pub fn whole(self) -> Ptr<T> {
        self.place
    }
}

impl<T: Copy + Zero> Target<T, Write<T>> {
    #[inline(always)]
    pub fn store(self, v: T) {
        self.place.store(v)
    }
}

impl<T, A: Access> Place for Target<T, A> {
    #[inline(always)]
    fn base(self) -> Self {
        if self.place.is_nil() {
            A::nil()
        }
        self
    }
}

impl<T> Target<Ptr<T>, Read> {
    #[inline(always)]
    pub fn base<A: Access>(self) -> Target<T, A> {
        self.place.load().to_set().base()
    }
}

impl<T> Ptr<T> {
    #[inline(always)]
    pub fn to_set<A>(self) -> Target<T, A> {
        Target { place: self, access: PhantomData }
    }

    #[inline(always)]
    pub fn whole(self) -> Self {
        self
    }
}

impl<T, const N: usize> Ptr<[T; N]> {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Ptr<T> {
        self.elem(i)
    }
}

impl<T, const N: usize> Ptr<Ptr<[T; N]>> {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Ptr<T> {
        self.load().elem(i)
    }
}

impl<T> Ptr<Slice<T>> {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Ptr<T> {
        self.load().elem_ptr(i)
    }
}

impl<T> Slice<T> {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Ptr<T> {
        self.elem_ptr(i)
    }
}

impl<K, V> Ptr<Map<K, V>> {
    #[inline(always)]
    pub fn at(self, k: K) -> Entry<K, V> {
        self.load().at(k)
    }
}

impl<K, V> Map<K, V> {
    #[inline(always)]
    pub fn at(self, k: K) -> Entry<K, V> {
        Entry { m: self, k }
    }
}

pub struct Entry<K, V> {
    m: Map<K, V>,
    k: K,
}

pub struct EntryToSet<K, V>(Entry<K, V>);

impl<K, V> Entry<K, V> {
    #[inline(always)]
    pub fn to_set(self) -> EntryToSet<K, V> {
        EntryToSet(self)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, T> Entry<K, Ptr<T>>
where
    Ptr<T>: GoType + Zero + Clone,
{
    #[inline(always)]
    pub fn base(self) -> Ptr<T> {
        self.load().base()
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, T, const N: usize> Entry<K, Ptr<[T; N]>>
where
    Ptr<[T; N]>: GoType + Zero + Clone,
{
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Ptr<T> {
        self.load().elem(i)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, T> EntryToSet<K, Ptr<T>>
where
    Ptr<T>: GoType + Zero + Clone,
{
    #[inline(always)]
    pub fn base<A: Access>(self) -> Target<T, A> {
        self.0.load().to_set().base()
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, V: GoType + Zero + Clone> EntryToSet<K, V> {
    #[inline(always)]
    pub fn store(self, v: V) {
        self.0.store(v)
    }
}

/// A named type whose values, or a variable of it, have elements.
pub trait Named {
    type Elements;
    fn elements(&self) -> Self::Elements;
}

/// What a variable of a named type, or of a pointer to one, has elements in.
pub trait NamedVariable: Sized {
    type Elements;
    fn elements_in(variable: Ptr<Self>) -> Self::Elements;
}

impl<N: NamedVariable> NamedVariable for Ptr<N> {
    type Elements = N::Elements;
    #[inline(always)]
    fn elements_in(variable: Ptr<Self>) -> N::Elements {
        N::elements_in(variable.load())
    }
}

impl<N: NamedVariable> Named for Ptr<N> {
    type Elements = N::Elements;
    #[inline(always)]
    fn elements(&self) -> N::Elements {
        N::elements_in(*self)
    }
}

impl<N: NamedVariable + Zero + Send + Sync + 'static> Named for Global<N> {
    type Elements = N::Elements;
    #[inline(always)]
    fn elements(&self) -> N::Elements {
        N::elements_in(**self)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, V: GoType + Zero + Clone> Entry<K, V> {
    #[inline(always)]
    pub fn load(&self) -> V {
        self.m.get(&self.k)
    }

    #[inline(always)]
    pub fn store(self, v: V) {
        self.m.insert(self.k, v)
    }
}

impl Ptr<GoString> {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Byte {
        self.load().at(i)
    }
}

impl GoString {
    #[inline(always)]
    pub fn at(self, i: impl Index) -> Byte {
        Byte(self.byte_at(i))
    }
}

pub struct Byte(u8);

impl Byte {
    #[inline(always)]
    pub fn load(&self) -> u8 {
        self.0
    }
}
