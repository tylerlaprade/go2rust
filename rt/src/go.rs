//! What translated code calls: the operations docs/translation_rules.md
//! names, over the runtime's value types.

use crate::slice::{Bound, Index};
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::mem::Gc;

use crate::chan::{Chan, SelectCase};
use crate::iface::{box_erased, copy_erased, eq_at, hash_at, new_erased, zero_erased, EqualAt, Field, GoHash, HashAt, Iface, Kind, Method, Ops, PtrTo, Receiver, Type, Val, Wrapper};
use crate::map::Map;
use crate::mem::{Ptr, UPtr, Zero};
use crate::num::{GoInt, C128, C64};
use crate::slice::Slice;
use crate::string::GoString;

// ---- Types at run time (translation_rules.md 4.6).

/// A Go type the runtime can describe: what an interface value holding
/// one carries.
pub trait GoType: Copy + Send + Sync + Zero + 'static {
    fn go_type() -> &'static Type;
    /// The methods of a pointer to this type, for `*T` in an interface.
    fn ptr_methods() -> Vec<Method> {
        Vec::new()
    }
    /// Whether this is a variadic parameter's type (Variadic).
    const VARIADIC: bool = false;
    /// A dynamic call's argument as a parameter of this type
    /// (reflect.Value.Call): a nil interface stays nil for an interface
    /// type, as Go passes it.
    fn from_arg(i: Iface) -> Self {
        if i.is_nil() && Self::go_type().kind == Kind::Interface {
            return from_any::<Self>(i);
        }
        i.assert::<Self>()
    }
    /// A parameter of this type as a dynamic call's argument
    /// (reflect.MakeFunc).
    fn to_arg(self) -> Iface {
        Iface::new(self)
    }
}

/// A variadic parameter, `...T`: the slice of the arguments past the
/// others, which says it was one, so that func(...T) and func([]T) are
/// two types, as in Go. Its descriptor is []T's; the function type's
/// says variadic.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Variadic<T>(pub Slice<T>);

impl<T> Zero for Variadic<T> {
    fn zero() -> Self {
        Variadic(Slice::zero())
    }
}

impl<T: GoType> GoType for Variadic<T> {
    fn go_type() -> &'static Type {
        <Slice<T> as GoType>::go_type()
    }
    const VARIADIC: bool = true;
    fn from_arg(i: Iface) -> Self {
        Variadic(<Slice<T> as GoType>::from_arg(i))
    }
    fn to_arg(self) -> Iface {
        Iface::new(self.0)
    }
}

/// What every Go value is: describable, copyable, with a zero value.
pub trait GoValue: GoType + Zero {}
impl<T: GoType + Zero> GoValue for T {}

/// Go's comparable: == and hashing for map keys.
pub trait GoEq: PartialEq + GoHash {}
impl<T: PartialEq + GoHash> GoEq for T {}

/// A value's underlying value: a newtype's contents, or the value itself.
/// A type parameter with a core type reaches its operations through it.
pub trait GoUnder: Sized {
    type Under;
    fn under(self) -> Self::Under;
    fn wrap(u: Self::Under) -> Self;
    /// The underlying value in place: what generic code indexes when a
    /// type parameter's core type is an array.
    fn under_mut(&mut self) -> &mut Self::Under;
}

macro_rules! under_identity {
    ($($t:ty),*) => {
        $(impl GoUnder for $t {
            type Under = $t;
            fn under(self) -> Self { self }
            fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
        })*
    };
}
under_identity!(bool, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, C64, C128, GoString, UPtr, Iface);
impl<T> GoUnder for Slice<T> {
    type Under = Slice<T>;
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}
impl<K, V> GoUnder for Map<K, V> {
    type Under = Map<K, V>;
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}
impl<T> GoUnder for Ptr<T> {
    type Under = Ptr<T>;
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}
impl<T, const D: u8> GoUnder for Chan<T, D> {
    type Under = Chan<T, D>;
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}
impl<F: ?Sized> GoUnder for crate::func::Func<F> {
    type Under = crate::func::Func<F>;
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}
impl<T, const N: usize> GoUnder for [T; N] {
    type Under = [T; N];
    fn under(self) -> Self { self }
    fn wrap(u: Self) -> Self { u }
    fn under_mut(&mut self) -> &mut Self { self }
}

/// A number, as generic code converts it: through the widest type of its
/// kind.
pub trait GoNum: Copy {
    const IS_FLOAT: bool;
    const IS_SIGNED: bool;
    const IS_COMPLEX: bool = false;
    fn to_i64(self) -> i64;
    fn to_u64(self) -> u64;
    fn to_f64(self) -> f64;
    fn from_i64(v: i64) -> Self;
    fn from_u64(v: u64) -> Self;
    fn from_f64(v: f64) -> Self;
    fn to_c128(self) -> C128 {
        C128::new(self.to_f64(), 0.0)
    }
    fn from_c128(v: C128) -> Self {
        Self::from_f64(v.re)
    }
    /// A constant, rounded to 64 bits and to 32.
    fn from_constant(wide: C128, _narrow: C64) -> Self {
        Self::from_c128(wide)
    }
}

macro_rules! go_num_complex {
    ($($c:ident, $f:ty);*) => {
        $(impl GoNum for $c {
            const IS_FLOAT: bool = true;
            const IS_SIGNED: bool = true;
            const IS_COMPLEX: bool = true;
            fn to_i64(self) -> i64 { FloatToInt::<i64>::to_int(self.re as f64) }
            fn to_u64(self) -> u64 { FloatToInt::<u64>::to_int(self.re as f64) }
            fn to_f64(self) -> f64 { self.re as f64 }
            fn from_i64(v: i64) -> Self { $c::new(v as $f, 0.0) }
            fn from_u64(v: u64) -> Self { $c::new(v as $f, 0.0) }
            fn from_f64(v: f64) -> Self { $c::new(v as $f, 0.0) }
            fn to_c128(self) -> C128 { C128::new(self.re as f64, self.im as f64) }
            fn from_c128(v: C128) -> Self { $c::new(v.re as $f, v.im as $f) }
            fn from_constant(wide: C128, narrow: C64) -> Self {
                if size_of::<$f>() == 4 { $c::new(narrow.re as $f, narrow.im as $f) } else { Self::from_c128(wide) }
            }
        })*
    };
}
go_num_complex!(C64, f32; C128, f64);

macro_rules! go_num_int {
    ($signed:expr, $($t:ty),*) => {
        $(impl GoNum for $t {
            const IS_FLOAT: bool = false;
            const IS_SIGNED: bool = $signed;
            fn to_i64(self) -> i64 { self as i64 }
            fn to_u64(self) -> u64 { self as u64 }
            fn to_f64(self) -> f64 { self as f64 }
            fn from_i64(v: i64) -> Self { v as $t }
            fn from_u64(v: u64) -> Self { v as $t }
            fn from_f64(v: f64) -> Self { FloatToInt::<$t>::to_int(v) }
        })*
    };
}
go_num_int!(true, i8, i16, i32, i64, isize);
go_num_int!(false, u8, u16, u32, u64, usize);
macro_rules! go_num_float {
    ($($t:ty),*) => {
        $(impl GoNum for $t {
            const IS_FLOAT: bool = true;
            const IS_SIGNED: bool = true;
            fn to_i64(self) -> i64 { FloatToInt::<i64>::to_int(self) }
            fn to_u64(self) -> u64 { FloatToInt::<u64>::to_int(self) }
            fn to_f64(self) -> f64 { self as f64 }
            fn from_i64(v: i64) -> Self { v as $t }
            fn from_u64(v: u64) -> Self { v as $t }
            fn from_f64(v: f64) -> Self { v as $t }
            fn from_constant(wide: C128, narrow: C64) -> Self {
                if size_of::<$t>() == 4 { narrow.re as $t } else { wide.re as $t }
            }
        })*
    };
}
go_num_float!(f32, f64);

/// Go's conversion between number types, for generic code.
pub fn go_convert<A: GoNum, B: GoNum>(a: A) -> B {
    if A::IS_COMPLEX {
        B::from_c128(a.to_c128())
    } else if A::IS_FLOAT {
        B::from_f64(a.to_f64())
    } else if A::IS_SIGNED {
        B::from_i64(a.to_i64())
    } else {
        B::from_u64(a.to_u64())
    }
}

/// The operations of a union of numbers and strings: ordering, min and
/// max, and +.
pub trait GoOrdered: PartialOrd + GoMinMax + std::ops::Add<Output = Self> + Sized {}
impl<T: PartialOrd + GoMinMax + std::ops::Add<Output = T>> GoOrdered for T {}

/// The operations of a union of numbers with complex ones among them:
/// arithmetic, and no order.
pub trait GoNumeric: GoNum + GoArith + std::ops::Add<Output = Self> + std::ops::Sub<Output = Self> + std::ops::Mul<Output = Self> + GoNeg {}
impl<T> GoNumeric for T where T: GoNum + GoArith + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<Output = T> + GoNeg {}

/// The operations of a union of real numbers: arithmetic, and order.
pub trait GoNumber: GoNumeric + PartialOrd + GoMinMax {}
impl<T> GoNumber for T where T: GoNumeric + PartialOrd + GoMinMax {}

/// The operations of a union of integers.
pub trait GoInteger:
    GoNumber + GoInt + std::ops::BitAnd<Output = Self> + std::ops::BitOr<Output = Self> + std::ops::BitXor<Output = Self> + std::ops::Not<Output = Self>
{
}
impl<T> GoInteger for T where
    T: GoNumber + GoInt + std::ops::BitAnd<Output = T> + std::ops::BitOr<Output = T> + std::ops::BitXor<Output = T> + std::ops::Not<Output = T>
{
}

/// The parts of a type that reflect reads. Element and key types are
/// found when first asked for: a type may contain itself.
pub enum Parts {
    None,
    /// A pointer's element.
    Elem(fn() -> &'static Type),
    /// An array's element, length, and the slice type of its element,
    /// which slicing the array gives: Parts::array::<T, N>().
    Array(fn() -> &'static Type, usize, fn() -> &'static Type),
    /// A slice's element and operations: Parts::slice::<T>().
    Slice(fn() -> &'static Type, Ops),
    /// A map's key, element and operations: Parts::map::<K, V>().
    Map(fn() -> &'static Type, fn() -> &'static Type, Ops),
    /// A channel's element, operations and direction (reflect.ChanDir):
    /// Parts::chan::<T>(), recv_chan, send_chan.
    Chan(fn() -> &'static Type, Ops, u8),
    Struct(fn() -> Vec<Field>),
    /// A named func type's underlying func type: Parts::func::<Func<F>>().
    Func(fn() -> &'static Type),
}

impl Parts {
    /// The parts of a type defined from the runtime's struct type `T`.
    pub fn fields_of<T: GoType>() -> Parts {
        Parts::Struct(|| T::go_type().fields.to_vec())
    }

    /// The parts of a named type whose underlying type is the func type
    /// `F`.
    pub fn func<F: GoType>() -> Parts {
        Parts::Func(F::go_type)
    }

    /// The parts of `[N]T`, or of a named type whose underlying type it is.
    pub fn array<T: GoType + Zero, const N: usize>() -> Parts {
        Parts::Array(T::go_type, N, <Slice<T> as GoType>::go_type)
    }

    /// The parts of `[]T`, or of a named type whose underlying type it is.
    pub fn slice<T: GoType + Zero>() -> Parts {
        Parts::Slice(T::go_type, Ops::Slice { make: |len, cap| crate::mem::boxed(Slice::<T>::make(len, cap)) })
    }

    /// The parts of `map[K]V`, or of a named type of it.
    pub fn map<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>() -> Parts {
        Parts::Map(K::go_type, V::go_type, Ops::Map { len: map_len::<K, V>, entries: map_entries::<K, V>, index: map_index::<K, V>, clone: map_clone::<K, V>, make: |n| crate::mem::boxed(Map::<K, V>::make(n)), set: map_set::<K, V>, clear: map_clear::<K, V> })
    }

    /// The parts of `chan T`, or of a named type of it.
    pub fn chan<T: GoType + Zero + Clone + Send + 'static>() -> Parts {
        Self::chan_of::<T>(crate::chan::BOTH)
    }

    /// The parts of `<-chan T`, or of a named type of it.
    pub fn recv_chan<T: GoType + Zero + Clone + Send + 'static>() -> Parts {
        Self::chan_of::<T>(crate::chan::RECV)
    }

    /// The parts of `chan<- T`, or of a named type of it.
    pub fn send_chan<T: GoType + Zero + Clone + Send + 'static>() -> Parts {
        Self::chan_of::<T>(crate::chan::SEND)
    }

    fn chan_of<T: GoType + Zero + Clone + Send + 'static>(dir: u8) -> Parts {
        Parts::Chan(
            T::go_type,
            Ops::Chan {
                len: |p| unsafe { (*(p as *const Chan<T>)).len() },
                cap: |p| unsafe { (*(p as *const Chan<T>)).cap() },
                recv: |p| {
                    let (v, ok) = unsafe { (*(p as *const Chan<T>)).recv2() };
                    (crate::mem::boxed(v), ok)
                },
                send: |p, v| unsafe { (*(p as *const Chan<T>)).send(v.downcast_ref::<T>().expect("reflect: a value of another type sent").clone()) },
                close: |p| unsafe { (*(p as *const Chan<T>)).close() },
                make: |n| crate::mem::boxed(Chan::<T>::make(n)),
            },
            dir,
        )
    }
}

impl Method {
    pub fn new<F: MethodFn>(name: &'static str, f: F) -> Method {
        Method { name, f: Wrapper::new(Box::leak(Box::new(f))), typ: F::func_type, bind: bind_erased::<F> }
    }

    /// A method entry whose wrapper has more parameters or results than
    /// function types go to (MethodFn's 31 and 64): interfaces call it, and
    /// reflect's method values and expressions of it panic.
    pub fn opaque<F: Copy + Any + Send + Sync>(name: &'static str, f: F) -> Method {
        fn no_type() -> &'static Type {
            crate::panic::go_panic(Iface::new(GoString::from_str("go2rust: the type of a method with more than 31 parameters or 64 results is not supported")))
        }
        fn no_bind(_: Wrapper, _: &'static Type, _: Gc<Val>) -> Gc<Val> {
            no_type();
            unreachable!()
        }
        Method { name, f: Wrapper::new(Box::leak(Box::new(f))), typ: no_type, bind: no_bind }
    }
}

pub trait MethodFn: Copy + Send + Sync + 'static {
    fn func_type() -> &'static Type;
    fn bind(self, of: &'static Type, recv: Gc<Val>) -> Gc<Val>;
}

/// MethodFn::bind for a Method's wrapper
pub fn bind_erased<F: MethodFn>(f: Wrapper, of: &'static Type, recv: Gc<Val>) -> Gc<Val> {
    f.get::<F>().expect("go2rust: a method wrapper of another type").bind(of, recv)
}

macro_rules! method_fns {
    ($($p:ident),*) => {
        #[allow(non_snake_case)]
        impl<$($p: GoType,)* R: Results> MethodFn for fn(Receiver $(, $p)*) -> R {
            fn func_type() -> &'static Type {
                <crate::func::Func<dyn Fn($($p),*) -> R + Send + Sync> as GoType>::go_type()
            }
            fn bind(self, of: &'static Type, recv: Gc<Val>) -> Gc<Val> {
                crate::mem::boxed(crate::func::Func::<dyn Fn($($p),*) -> R + Send + Sync>::any_method(move |$($p: $p),*| -> R { self(Receiver::boxed(of, &*recv) $(, $p)*) }))
            }
        }
    };
}
// Go puts no limit on a function's parameters; the runtime describes
// functions of up to 31.
method_fns!();
method_fns!(A1);
method_fns!(A1, A2);
method_fns!(A1, A2, A3);
method_fns!(A1, A2, A3, A4);
method_fns!(A1, A2, A3, A4, A5);
method_fns!(A1, A2, A3, A4, A5, A6);
method_fns!(A1, A2, A3, A4, A5, A6, A7);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30);
method_fns!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30, A31);

impl Field {
    pub fn new<F: GoType>(name: &'static str, offset: usize, pkg: &'static str, embedded: bool, tag: &'static (impl AsRef<[u8]> + ?Sized)) -> Field {
        Field { name, typ: F::go_type, offset, embedded, pkg, tag: tag.as_ref() }
    }
}

/// Every descriptor made so far, by its Rust type: one per type, shared
/// by all threads.
static DESCRIBED: Mutex<Option<HashMap<TypeId, &'static Type>>> = Mutex::new(None);

this_thread! {
    /// The descriptors this thread has looked up: a lookup that finds its
    /// type here takes no lock.
    static SEEN: std::cell::RefCell<HashMap<TypeId, &'static Type, std::hash::BuildHasherDefault<IdHasher>>> = Default::default();
}

/// Hashes a TypeId, which is a hash already, by folding its words.
#[derive(Default)]
struct IdHasher(u64);

impl std::hash::Hasher for IdHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.rotate_left(8) ^ b as u64;
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 ^= n;
    }
    fn write_u128(&mut self, n: u128) {
        self.0 ^= n as u64 ^ (n >> 64) as u64;
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

fn seen(id: TypeId, t: &'static Type) -> &'static Type {
    // A thread being torn down has no cache: the global one answers.
    let _ = SEEN.try_with(|s| s.borrow_mut().insert(id, t));
    t
}

fn cached(id: TypeId) -> Option<&'static Type> {
    if let Ok(Some(t)) = SEEN.try_with(|s| s.borrow().get(&id).copied()) {
        return Some(t);
    }
    let t = DESCRIBED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&id).copied())?;
    Some(seen(id, t))
}

/// Every descriptor made so far.
pub fn described() -> Vec<&'static Type> {
    DESCRIBED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| m.values().copied().collect()).unwrap_or_default()
}

fn cache(id: TypeId, t: Type) -> &'static Type {
    let mut g = DESCRIBED.lock().unwrap_or_else(|e| e.into_inner());
    let t = *g.get_or_insert_with(HashMap::new).entry(id).or_insert_with(|| Box::leak(Box::new(t)));
    drop(g);
    seen(id, t)
}

/// A descriptor's name: a literal, or, for an instance of a generic
/// type, the code that spells it from its type arguments, run only when
/// the instance is first described.
pub trait TypeName {
    fn type_name(self) -> String;
}

impl TypeName for &str {
    fn type_name(self) -> String {
        self.to_string()
    }
}

impl<F: FnOnce() -> String> TypeName for F {
    fn type_name(self) -> String {
        self()
    }
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn sorted(mut ms: Vec<Method>) -> &'static [Method] {
    ms.sort_by(|a, b| crate::abi::compare_keys(a.name, b.name));
    leak(ms)
}

/// Go's Type.Name(): a defined type's name without its package
/// ("Pair[int,main.T]" for main.Pair[int,main.T]); "" for a type
/// literal, which has no package.
fn type_name(name: &'static str, pkg_path: &str) -> &'static str {
    if pkg_path.is_empty() {
        return if name == "error" { name } else { "" };
    }
    let head = name.find('[').unwrap_or(name.len());
    match name[..head].rfind('.') {
        Some(i) => &name[i + 1..],
        None => name,
    }
}

/// A type's name without the number at its end, "·3", that gc gives a
/// type declared in a function, and the number.
fn split_number(name: &'static str) -> (&'static str, &'static str) {
    match name.trim_end_matches(|c: char| c.is_ascii_digit()).strip_suffix('·') {
        Some(base) => name.split_at(base.len()),
        None => (name, ""),
    }
}

/// The name an instance of a generic type gives its type argument T.
pub fn link_name<T: GoType>() -> String {
    link_name_of(T::go_type())
}

/// A type's name as gc's linker has it (LinkString): packages by their
/// paths, unexported fields and methods with theirs, types declared in
/// functions with their numbers, and an embedded field's name where it is
/// not its type's.
pub(crate) fn link_name_of(t: &'static Type) -> String {
    let of = |f: Option<fn() -> &'static Type>| link_name_of(f.expect("a composite type's descriptor without its element")());
    let list = |ts: &[&'static Type]| ts.iter().map(|t| link_name_of(t)).collect::<Vec<_>>().join(", ");
    if !t.pkg_path.is_empty() {
        return format!("{}.{}{}", path_prefix(t.pkg_path), t.named, t.number);
    }
    match t.kind {
        Kind::Pointer => format!("*{}", of(t.elem)),
        Kind::Slice => format!("[]{}", of(t.elem)),
        Kind::Array => format!("[{}]{}", t.len, of(t.elem)),
        Kind::Map => format!("map[{}]{}", of(t.key), of(t.elem)),
        Kind::Chan => chan_name(t.chan_dir, &of(t.elem)),
        Kind::Func => {
            let mut params = list(t.params);
            if let (true, Some((last, rest))) = (t.variadic, t.params.split_last()) {
                let comma = if rest.is_empty() { "" } else { ", " };
                params = format!("{}{comma}...{}", list(rest), of(last.elem));
            }
            match t.results {
                [] => format!("func({params})"),
                [r] => format!("func({params}) {}", link_name_of(r)),
                rs => format!("func({params}) ({})", list(rs)),
            }
        }
        Kind::Struct if !t.fields.is_empty() => {
            let mut spelled = &t.name["struct { ".len()..];
            let fields: Vec<String> = t.fields.iter().map(|f| link_field(f, &mut spelled)).collect();
            format!("struct {{ {} }}", fields.join("; "))
        }
        Kind::Interface if t.name.starts_with("interface { ") => {
            let method = |(key, typ): (&&'static str, &fn() -> &'static Type)| {
                let (name, pkg) = crate::abi::split_key(key);
                let sig = link_name_of(typ());
                format!("{}{}", link_member(name, pkg), &sig["func".len()..])
            };
            format!("interface {{ {} }}", t.imethods.iter().zip(t.itypes).map(method).collect::<Vec<_>>().join("; "))
        }
        _ => t.name.to_string(),
    }
}

/// A field in its unnamed struct type's link name. `spelled` is what the
/// type's own name has from this field on, which quotes the tag as Go
/// does.
fn link_field(f: &Field, spelled: &mut &'static str) -> String {
    let t = (f.typ)();
    let plain = if f.embedded { t.name.len() } else { f.name.len() + 1 + t.name.len() };
    let tag = if f.tag.is_empty() { 0 } else { quoted_len(&spelled[plain + 1..]) + 1 };
    let (tag, rest) = spelled[plain..].split_at(tag);
    *spelled = rest.strip_prefix("; ").unwrap_or(rest);
    let of = if t.kind == Kind::Pointer && t.named.is_empty() { t.elem.expect("a pointer type's descriptor without its element")() } else { t };
    let own = f.embedded && of.named == f.name && of.number.is_empty() && !of.pkg_path.is_empty() && (f.pkg.is_empty() || f.pkg == of.pkg_path);
    let name = match (own, f.embedded) {
        (true, _) => String::new(),
        (false, true) => link_member(f.name, f.pkg) + " = ",
        (false, false) => link_member(f.name, f.pkg) + " ",
    };
    format!("{name}{}{tag}", link_name_of(t))
}

/// The length of the quoted string that `s` starts with.
fn quoted_len(s: &str) -> usize {
    let mut escaped = true;
    let end = s.bytes().position(|b| {
        let end = b == b'"' && !escaped;
        escaped = b == b'\\' && !escaped;
        end
    });
    end.expect("a quoted tag") + 1
}

/// A field's or method's name, an unexported one with its package.
fn link_member(name: &str, pkg: &str) -> String {
    if pkg.is_empty() { name.to_string() } else { format!("{}.{name}", path_prefix(pkg)) }
}

/// A package's path as gc's symbols have it (objabi.PathToPrefix): a dot
/// after the last slash, and any byte that is not printable ASCII, a
/// quote or a percent sign as %xx.
pub(crate) fn path_prefix(path: &str) -> String {
    let last = path.rfind('/').map_or(0, |i| i + 1);
    let mut s = String::with_capacity(path.len());
    for (i, b) in path.bytes().enumerate() {
        if b <= b' ' || (b == b'.' && i >= last) || b == b'%' || b == b'"' || b >= 0x7f {
            s.push_str(&format!("%{b:02x}"));
        } else {
            s.push(b as char);
        }
    }
    s
}

/// A channel type's name: `chan (<-chan int)` needs its parentheses.
fn chan_name(dir: u8, elem: &str) -> String {
    match dir {
        crate::chan::RECV => format!("<-chan {elem}"),
        crate::chan::SEND => format!("chan<- {elem}"),
        _ if elem.starts_with("<-chan ") => format!("chan ({elem})"),
        _ => format!("chan {elem}"),
    }
}

/// `*T` and `new(T)` for T's descriptor.
fn ptr_of<T: GoType + Zero>() -> Option<PtrTo> {
    Some(PtrTo { typ: <Ptr<T> as GoType>::go_type, new: new_erased::<T> })
}

/// The descriptor of `**T`, the pointer type of `*T`'s descriptor. It
/// has no pointer type of its own, unlike every other descriptor: each
/// would need the next, without end.
fn ptr_ptr<T: GoType>() -> &'static Type {
    pointer_descriptor(TypeId::of::<Ptr<Ptr<T>>>(), layout::<Ptr<Ptr<T>>>(), <Ptr<T> as GoType>::go_type, Vec::new, None)
}

fn pointer_descriptor(id: TypeId, layout: &ValueLayout, elem: fn() -> &'static Type, methods: fn() -> Vec<Method>, ptr: Option<PtrTo>) -> &'static Type {
    if let Some(t) = cached(id) {
        return t;
    }
    let name = format!("*{}", elem().name);
    let t = build(layout, name, "", Kind::Pointer, 8, methods(), Parts::Elem(elem), Some(eq_at::<UPtr>), Some(hash_at::<UPtr>), ptr);
    cache(id, t)
}

/// The size a generic struct or array type's descriptor is given: its
/// type arguments decide its Go size, which its parts give.
pub const SIZE_FROM_PARTS: usize = usize::MAX;

struct ValueLayout {
    size: usize,
    zero: fn() -> Gc<Val>,
    copy: unsafe fn(*mut u8, *const u8),
    boxv: unsafe fn(*const u8) -> Gc<Val>,
    as_val: unsafe fn(*const u8) -> &'static Val,
    rust: std::any::TypeId,
}

fn layout<T: GoType + Zero>() -> &'static ValueLayout {
    const {
        &ValueLayout {
            size: std::mem::size_of::<T>(),
            zero: zero_erased::<T>,
            copy: copy_erased::<T>,
            boxv: box_erased::<T>,
            as_val: crate::iface::as_val_erased::<T>,
            rust: std::any::TypeId::of::<T>(),
        }
    }
}

fn build(layout: &ValueLayout, name: String, pkg_path: &'static str, kind: Kind, size: usize, methods: Vec<Method>, parts: Parts, eq: Option<EqualAt>, hash: Option<HashAt>, ptr: Option<PtrTo>) -> Type {
    let (name, number) = split_number(Box::leak(name.into_boxed_str()));
    let named = type_name(name, pkg_path);
    let methods = sorted(methods);
    let (mut elem, mut key, mut len, mut fields, mut ops, mut chan_dir) = (None, None, 0, &[][..], Ops::None, crate::chan::BOTH);
    let mut slice_of = None;
    let mut sig = None;
    match parts {
        Parts::None => {}
        Parts::Func(f) => sig = Some(f),
        Parts::Elem(e) => elem = Some(e),
        Parts::Array(e, n, s) => {
            elem = Some(e);
            len = n;
            slice_of = Some(s);
        }
        Parts::Slice(e, o) => {
            elem = Some(e);
            ops = o;
        }
        Parts::Chan(e, o, d) => {
            elem = Some(e);
            ops = o;
            chan_dir = d;
        }
        Parts::Map(k, e, o) => {
            key = Some(k);
            elem = Some(e);
            ops = o;
        }
        Parts::Struct(f) => fields = leak(f()),
    }
    Type {
        name,
        named,
        pkg_path,
        number,
        kind,
        given_size: size,
        methods,
        given_eq: eq,
        given_hash: hash,
        from_parts: std::sync::OnceLock::new(),
        comparable_by_parts: false,
        zero: layout.zero,
        elem,
        key,
        len,
        fields,
        params: &[],
        results: &[],
        variadic: false,
        itab: false,
        sig,
        chan_dir,
        imethods: &[],
        itypes: &[],
        rsize: layout.size,
        copy: layout.copy,
        boxv: layout.boxv,
        as_val: layout.as_val,
        rust: layout.rust,
        ops,
        ptr,
        slice_of,
        direct: matches!(kind, Kind::Pointer | Kind::UnsafePointer | Kind::Map | Kind::Chan | Kind::Func),
        abi: crate::abi::AbiSlot::new(),
    }
}

/// The descriptor of a named type whose values Go cannot compare.
pub fn describe<T: GoType + Zero>(name: impl TypeName, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    cache(id, build(layout::<T>(), name.type_name(), pkg_path, kind, size, methods(), parts, None, None, ptr_of::<T>()))
}

/// The descriptor of a named type Go can compare.
pub fn describe_comparable<T: GoType + Zero + PartialEq + GoHash>(name: impl TypeName, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    cache(id, build(layout::<T>(), name.type_name(), pkg_path, kind, size, methods(), parts, Some(eq_at::<T>), Some(hash_at::<T>), ptr_of::<T>()))
}

/// A value of a struct type as a value of another struct type with the
/// same fields, which Go converts between: what a generic function does
/// with a type parameter whose core type is a struct, `U{Value_: d}` and
/// `struct{ Value_ T }(u)` (translation_rules.md 4.8). The two are laid
/// out alike, field by field.
pub fn reshape<To: GoType, From: GoType>(v: From) -> To {
    assert_eq!(std::mem::size_of::<To>(), std::mem::size_of::<From>(), "go2rust: reshaping {} as {}", From::go_type().name, To::go_type().name);
    // SAFETY: both are struct types of the same fields, laid out in
    // order (repr(C)), and Copy.
    unsafe { std::mem::transmute_copy(&v) }
}

/// The descriptor of an instance of a generic struct or array type, or
/// of a struct or array type declared in a generic function, whose
/// fields or elements mention type parameters Go cannot compare in
/// general: Go compares an instance when its parts' types can be
/// compared, so Pair[string, int] compares and Pair[[]int, int] does not.
pub fn describe_instance<T: GoType + Zero>(name: impl TypeName, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    let (eq, hash): (Option<EqualAt>, Option<HashAt>) = match &parts {
        Parts::Struct(_) => (Some(eq_fields::<T>), Some(hash_fields::<T>)),
        Parts::Array(..) => (Some(eq_elems::<T>), Some(hash_elems::<T>)),
        _ => (None, None),
    };
    let mut t = build(layout::<T>(), name.type_name(), pkg_path, kind, size, methods(), parts, eq, hash, ptr_of::<T>());
    t.comparable_by_parts = true;
    cache(id, t)
}

pub(crate) fn from_parts(t: &Type) -> crate::iface::FromParts {
    match t.kind {
        Kind::Struct => crate::iface::FromParts { size: go_struct_size(t.fields), comparable: t.fields.iter().all(|f| (f.typ)().eq().is_some()) },
        Kind::Array => {
            let elem = (t.elem.expect("array descriptor without element"))();
            crate::iface::FromParts { size: t.len * elem.size(), comparable: elem.eq().is_some() }
        }
        _ => unreachable!("go2rust: {} has no parts", t.name),
    }
}

unsafe fn eq_elems<T: GoType>(a: *const u8, b: *const u8) -> bool {
    let t = T::go_type();
    let e = (t.elem.expect("an array's element"))();
    let eq = e.eq().expect("an element of a comparable array");
    (0..t.len).all(|i| eq(a.add(i * e.rsize), b.add(i * e.rsize)))
}

unsafe fn hash_elems<T: GoType>(a: *const u8, mut seed: usize) -> usize {
    let t = T::go_type();
    let e = (t.elem.expect("an array's element"))();
    let hash = e.hash().expect("an element of a hashable array");
    for i in 0..t.len {
        seed = hash(a.add(i * e.rsize), seed);
    }
    seed
}

/// The descriptor of an unnamed struct type, which is generic over its
/// fields' types: its name, as %T prints it, and Go's size come from the
/// instance's fields, and == and hashing go field by field (blank ones
/// left out), when every field's type has them. `methods` are those
/// promoted from its embedded fields.
pub fn describe_struct<T: GoType + Zero>(name: impl TypeName, methods: fn() -> Vec<Method>, fields: fn() -> Vec<Field>) -> &'static Type {
    describe_instance::<T>(name, "", Kind::Struct, SIZE_FROM_PARTS, methods, Parts::Struct(fields))
}

/// Go's alignment of a type.
pub(crate) fn go_align(t: &'static Type) -> usize {
    match t.kind {
        Kind::Bool | Kind::Int8 | Kind::Uint8 => 1,
        Kind::Int16 | Kind::Uint16 => 2,
        Kind::Int32 | Kind::Uint32 | Kind::Float32 | Kind::Complex64 => 4,
        Kind::Array => go_align((t.elem.expect("array descriptor without element"))()),
        Kind::Struct => t.fields.iter().map(|f| go_align((f.typ)())).max().unwrap_or(1),
        _ => 8,
    }
}

/// Go's size of a struct of these fields: each at its alignment, a last
/// field of size 0 padded to 1 in a struct that is not empty, the whole
/// rounded up to the largest alignment.
fn go_struct_size(fs: &[Field]) -> usize {
    let (mut off, mut align, mut last) = (0usize, 1usize, 0usize);
    for f in fs {
        let ft = (f.typ)();
        let a = go_align(ft);
        align = align.max(a);
        off = (off + a - 1) / a * a;
        last = ft.size();
        off += ft.size();
    }
    if off > 0 && last == 0 {
        off += 1;
    }
    (off + align - 1) / align * align
}

/// == of two values of an unnamed struct type, field by field.
unsafe fn eq_fields<T: GoType>(a: *const u8, b: *const u8) -> bool {
    T::go_type().fields.iter().filter(|f| f.name != "_").all(|f| {
        let eq = (f.typ)().eq().expect("a field of a comparable struct");
        eq(a.add(f.offset), b.add(f.offset))
    })
}

unsafe fn hash_fields<T: GoType>(a: *const u8, mut seed: usize) -> usize {
    for f in T::go_type().fields.iter().filter(|f| f.name != "_") {
        let hash = (f.typ)().hash().expect("a field of a hashable struct");
        seed = hash(a.add(f.offset), seed);
    }
    seed
}

/// The descriptor of a named interface type: Go compares and hashes its
/// values by their dynamic values. `imethods` are the interface's method
/// keys, sorted.
pub fn describe_interface<T: GoType + Zero + PartialEq + GoHash + GoInterface>(name: impl TypeName, pkg_path: &'static str, imethods: &'static [&'static str], itypes: fn() -> Vec<fn() -> &'static Type>) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    let mut t = build(layout::<T>(), name.type_name(), pkg_path, Kind::Interface, 16, Vec::new(), Parts::None, Some(eq_at::<T>), Some(hash_at::<T>), ptr_of::<T>());
    t.itab = T::ITAB;
    t.imethods = imethods;
    t.itypes = leak(itypes());
    cache(id, t)
}

/// The descriptor of an unnamed interface type with methods: named as
/// reflect spells it, `interface { main.bar() int; String() string }`,
/// from its methods' names and function types, and its methods keyed by
/// name (`keys`), as an instance's types are its own.
pub fn describe_method_set<T: GoType + Zero + PartialEq + GoHash + GoInterface>(names: &'static [&'static str], keys: &'static [&'static str], itypes: fn() -> Vec<fn() -> &'static Type>) -> &'static Type {
    let name = || {
        let ms: Vec<String> = names.iter().zip(itypes()).map(|(n, f)| format!("{n}{}", f().name.strip_prefix("func").unwrap_or(&f().name))).collect();
        format!("interface {{ {} }}", ms.join("; "))
    };
    describe_interface::<T>(name, "", keys, itypes)
}

macro_rules! basic_go_type {
    ($($t:ty => $d:ident),*) => {
        $(impl GoType for $t {
            fn go_type() -> &'static Type {
                &crate::types::$d
            }
        })*
    };
}
basic_go_type!(bool => BOOL, i8 => INT8, i16 => INT16, i32 => INT32, isize => INT, i64 => INT64, u8 => UINT8, u16 => UINT16, u32 => UINT32, usize => UINT, crate::types::Uintptr => UINTPTR, u64 => UINT64, f32 => FLOAT32, f64 => FLOAT64, C64 => COMPLEX64, C128 => COMPLEX128, GoString => STRING, UPtr => UNSAFE_POINTER);

impl<T: GoType> GoType for Ptr<T> {
    fn go_type() -> &'static Type {
        let ptr = PtrTo { typ: ptr_ptr::<T>, new: new_erased::<Self> };
        pointer_descriptor(TypeId::of::<Self>(), layout::<Self>(), T::go_type, T::ptr_methods, Some(ptr))
    }
}

impl<T: GoType + Zero> GoType for Slice<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build(layout::<Self>(), format!("[]{}", T::go_type().name), "", Kind::Slice, 24, Vec::new(), Parts::slice::<T>(), None, None, ptr_of::<Self>());
        cache(id, t)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero> GoType for Map<K, V> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build(layout::<Self>(), format!("map[{}]{}", K::go_type().name, V::go_type().name), "", Kind::Map, 8, Vec::new(), Parts::map::<K, V>(), None, None, ptr_of::<Self>());
        cache(id, t)
    }
}

impl<T: GoType + Zero, const N: usize> GoType for [T; N] {
    fn go_type() -> &'static Type {
        describe_instance::<Self>(|| format!("[{}]{}", N, T::go_type().name), "", Kind::Array, SIZE_FROM_PARTS, Vec::new, Parts::array::<T, N>())
    }
}

unsafe fn map_len<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) -> isize {
    (*(p as *const Map<K, V>)).len()
}

unsafe fn map_entries<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) -> Vec<(Gc<Val>, Gc<Val>)> {
    let mut it = (*(p as *const Map<K, V>)).iter();
    let mut out = Vec::new();
    loop {
        let (ok, k, v) = it.next();
        if !ok {
            return out;
        }
        out.push((crate::mem::boxed(k), crate::mem::boxed(v)));
    }
}

unsafe fn map_clone<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) -> Gc<Val> {
    let src = &*(p as *const Map<K, V>);
    if src.is_nil() {
        return crate::mem::boxed(Map::<K, V>::zero());
    }
    let m = Map::<K, V>::make(src.len());
    let mut it = src.iter();
    loop {
        let (ok, k, v) = it.next();
        if !ok {
            return crate::mem::boxed(m);
        }
        m.set(k, v);
    }
}

unsafe fn map_set<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8, k: &Val, v: Option<&Val>) {
    let m = &*(p as *const Map<K, V>);
    let k = k.downcast_ref::<K>().expect("go2rust: reflect: a map key boxed as another type").clone();
    match v {
        Some(v) => m.set(k, v.downcast_ref::<V>().expect("go2rust: reflect: a map element boxed as another type").clone()),
        None => m.delete(&k),
    }
}

unsafe fn map_clear<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) {
    (*(p as *const Map<K, V>)).clear()
}

unsafe fn map_index<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8, k: &Val) -> Option<Gc<Val>> {
    let k = k.downcast_ref::<K>()?;
    match (*(p as *const Map<K, V>)).get2(k) {
        (v, true) => Some(crate::mem::boxed(v)),
        _ => None,
    }
}

impl<T: GoType + Zero + Clone + Send + 'static, const D: u8> GoType for Chan<T, D> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build(layout::<Self>(), chan_name(D, T::go_type().name), "", Kind::Chan, 8, Vec::new(), Parts::chan_of::<T>(D), Some(eq_at::<Self>), Some(hash_at::<Self>), ptr_of::<Self>());
        cache(id, t)
    }
}

/// The descriptor of a function type from its parameter and result
/// types: `func(int, string) (bool, error)`. A Rust function type does
/// not say whether its last parameter is variadic, so `func(...T)` is
/// described as `func([]T)`.
fn func_type<F: ?Sized + Send + Sync + 'static>(params: Vec<&'static Type>, variadic: bool, results: Vec<&'static Type>, ops: Ops) -> &'static Type
where
    crate::func::Func<F>: GoType + Zero,
{
    type Value<F> = crate::func::Func<F>;
    function_descriptor(TypeId::of::<Value<F>>(), layout::<Value<F>>(), ptr_of::<Value<F>>(), params, variadic, results, ops)
}

fn function_descriptor(id: TypeId, layout: &ValueLayout, ptr: Option<PtrTo>, params: Vec<&'static Type>, variadic: bool, results: Vec<&'static Type>, ops: Ops) -> &'static Type {
    if let Some(t) = cached(id) {
        return t;
    }
    let names = |ts: &[&'static Type]| ts.iter().map(|t| t.name).collect::<Vec<_>>().join(", ");
    let mut ps: Vec<String> = params.iter().map(|t| t.name.to_string()).collect();
    if variadic {
        // ...T for the last parameter, a []T.
        if let Some(last) = ps.last_mut() {
            *last = format!("...{}", last.strip_prefix("[]").unwrap_or(last));
        }
    }
    let mut name = format!("func({})", ps.join(", "));
    match results.len() {
        0 => {}
        1 => name = format!("{name} {}", results[0].name),
        _ => name = format!("{name} ({})", names(&results)),
    }
    let mut t = build(layout, name, "", Kind::Func, 8, Vec::new(), Parts::None, None, None, ptr);
    t.params = leak(params);
    t.results = leak(results);
    t.variadic = variadic;
    t.ops = ops;
    cache(id, t)
}

/// What a function returns: nothing (`()`), one value, or a tuple of
/// several. (So `func() struct{}` is described as `func()`: the one Go
/// result type that is `()`.)
pub trait Results: Sized + 'static {
    fn types() -> Vec<&'static Type>;
    fn to_ifaces(self) -> Vec<Iface>;
    fn from_ifaces(results: Vec<Iface>) -> Self;
}

const WRONG_COUNT: &str = "reflect: wrong return count from function created by MakeFunc";

impl<R: GoType> Results for R {
    fn types() -> Vec<&'static Type> {
        if TypeId::of::<R>() == TypeId::of::<()>() {
            Vec::new()
        } else {
            vec![R::go_type()]
        }
    }

    fn to_ifaces(self) -> Vec<Iface> {
        if TypeId::of::<R>() == TypeId::of::<()>() {
            Vec::new()
        } else {
            vec![Iface::new(self)]
        }
    }

    fn from_ifaces(results: Vec<Iface>) -> Self {
        if TypeId::of::<R>() == TypeId::of::<()>() {
            return Iface::new(()).assert::<R>();
        }
        R::from_arg(results.into_iter().next().expect(WRONG_COUNT))
    }
}

macro_rules! several_results {
    ($last:ident) => {};
    ($first:ident $($r:ident)+) => {
        #[allow(non_snake_case)]
        impl<$first: GoType, $($r: GoType),+> Results for ($first, $($r),+) {
            fn types() -> Vec<&'static Type> {
                vec![$first::go_type(), $($r::go_type()),+]
            }

            fn to_ifaces(self) -> Vec<Iface> {
                let ($first, $($r),+) = self;
                vec![Iface::new($first), $(Iface::new($r)),+]
            }

            fn from_ifaces(results: Vec<Iface>) -> Self {
                let mut results = results.into_iter();
                ($first::from_arg(results.next().expect(WRONG_COUNT)), $($r::from_arg(results.next().expect(WRONG_COUNT))),+)
            }
        }
        several_results!($($r)+);
    };
}
// Go puts no limit on a function's results; the runtime describes
// functions of up to 64.
several_results!(
    R1 R2 R3 R4 R5 R6 R7 R8 R9 R10 R11 R12 R13 R14 R15 R16 R17 R18 R19 R20 R21 R22 R23 R24 R25 R26 R27 R28 R29 R30 R31 R32
    R33 R34 R35 R36 R37 R38 R39 R40 R41 R42 R43 R44 R45 R46 R47 R48 R49 R50 R51 R52 R53 R54 R55 R56 R57 R58 R59 R60 R61 R62 R63 R64
);

macro_rules! func_go_types {
    ($($p:ident),*) => {
        #[allow(non_snake_case, unused_mut, unused_variables)]
        impl<$($p: GoType,)* R: Results> GoType for crate::func::Func<dyn Fn($($p),*) -> R + Send + Sync> {
            fn go_type() -> &'static Type {
                type F<$($p,)* R> = dyn Fn($($p),*) -> R + Send + Sync;
                let ops = Ops::Func {
                    call: |f, args| {
                        // SAFETY: the caller's word is a function value of this type.
                        let f = unsafe { &*(f as *const crate::func::Func<F<$($p,)* R>>) };
                        let mut it = args.into_iter();
                        (f.get())($(<$p as GoType>::from_arg(it.next().expect("reflect: too few arguments"))),*).to_ifaces()
                    },
                    make: |imp, frame| crate::mem::boxed(crate::func::Func::<F<$($p,)* R>>::made(frame, move |$($p: $p),*| -> R { R::from_ifaces(imp(vec![$($p.to_arg()),*])) })),
                };
                let variadic = [false $(, <$p as GoType>::VARIADIC)*].last().copied().unwrap_or(false);
                func_type::<F<$($p,)* R>>(vec![$($p::go_type()),*], variadic, R::types(), ops)
            }
        }
    };
}
// Go puts no limit on a function's parameters; the runtime describes
// functions of up to 32.
func_go_types!();
func_go_types!(A1);
func_go_types!(A1, A2);
func_go_types!(A1, A2, A3);
func_go_types!(A1, A2, A3, A4);
func_go_types!(A1, A2, A3, A4, A5);
func_go_types!(A1, A2, A3, A4, A5, A6);
func_go_types!(A1, A2, A3, A4, A5, A6, A7);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30, A31);
func_go_types!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30, A31, A32);

/// struct{}, which carries nothing, as () does.
impl GoType for () {
    fn go_type() -> &'static Type {
        describe_comparable::<()>("struct {}", "", Kind::Struct, 0, Vec::new, Parts::Struct(Vec::new))
    }
}

impl GoType for Iface {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build(layout::<Self>(), "interface {}".to_string(), "", Kind::Interface, 16, Vec::new(), Parts::None, Some(eq_at::<Self>), Some(hash_at::<Self>), ptr_of::<Self>());
        cache(id, t)
    }
}

// ---- Interface values (4.6).

/// An interface type's Rust type: Iface, or a transparent newtype of
/// Iface or of NonEmpty (go_interface!), which says which.
pub trait GoInterface {
    /// Whether its values hold an itab (NonEmpty).
    const ITAB: bool;

    /// The value as `any`.
    fn dynamic(&self) -> Iface;

    /// `x.(T)` of a value of this interface type, which Go's message
    /// names.
    fn assert<T: GoType>(&self) -> T
    where
        Self: GoType,
    {
        self.dynamic().assert_from::<T>(Self::go_type)
    }
}

impl GoInterface for Iface {
    const ITAB: bool = false;

    fn dynamic(&self) -> Iface {
        *self
    }
}

/// A value of the interface type T as `any`: its dynamic type and value.
pub fn to_any<T: GoType>(v: T) -> Iface {
    let t = T::go_type();
    assert!(t.kind == Kind::Interface && std::mem::size_of::<T>() == std::mem::size_of::<Iface>(), "go2rust: {} is not an interface type", t.name);
    let v = std::mem::ManuallyDrop::new(v);
    // SAFETY: an interface type is Iface or a transparent newtype of Iface
    // or of NonEmpty, as its descriptor's itab says.
    unsafe {
        if t.itab {
            std::mem::transmute_copy::<T, crate::iface::NonEmpty>(&v).to_any()
        } else {
            std::mem::transmute_copy::<T, Iface>(&v)
        }
    }
}

/// The interface value `i`, whose dynamic type has the interface type
/// T's methods, or nil, as a value of T.
pub fn from_any<T: GoType>(i: Iface) -> T {
    let t = T::go_type();
    assert!(t.kind == Kind::Interface && std::mem::size_of::<T>() == std::mem::size_of::<Iface>(), "go2rust: {} is not an interface type", t.name);
    // SAFETY: as to_any.
    unsafe {
        if t.itab {
            std::mem::transmute_copy::<crate::iface::NonEmpty, T>(&crate::iface::NonEmpty::of(i, t))
        } else {
            std::mem::transmute_copy::<Iface, T>(&i)
        }
    }
}

pub trait IntoGo {
    type Go: GoType;
    fn into_go(self) -> Self::Go;
}

impl<T: GoType> IntoGo for T {
    type Go = T;
    #[inline(always)]
    fn into_go(self) -> T {
        self
    }
}

impl IntoGo for &'static str {
    type Go = GoString;
    #[inline(always)]
    fn into_go(self) -> GoString {
        GoString::lit(self)
    }
}

pub trait Of: GoType {
    #[inline]
    fn of(v: impl IntoGo) -> Self {
        Iface::new(v).to::<Self>()
    }
}

impl<T: GoType> Of for T {}

#[inline(always)]
pub fn panic(v: impl IntoGo) -> ! {
    crate::panic::go_panic(Iface::new(v))
}

impl Iface {
    /// A concrete value boxed into an interface.
    pub fn new<T: IntoGo>(v: T) -> Iface {
        let v = v.into_go();
        let t = T::Go::go_type();
        // An interface value converted to an interface keeps its dynamic
        // type: generic code boxes a T that may be an interface. Every
        // interface type is Iface or a transparent newtype of it
        // (go_interface!).
        if t.kind == Kind::Interface {
            return to_any(v);
        }
        Iface::with_type(t, v)
    }

    /// Whether the dynamic type is T, or for an interface type T (a type
    /// switch's case T in generic code), implements it.
    pub fn is<T: GoType>(&self) -> bool {
        let want = T::go_type();
        match self.t {
            Some(t) if want.kind == Kind::Interface => t.implements(want),
            Some(t) => crate::iface::same(t, want),
            None => false,
        }
    }

    /// `x.(T)`, panicking as Go does.
    pub fn assert<T: GoType>(&self) -> T {
        self.assert_from::<T>(Iface::go_type)
    }

    /// `x.(T)` of a value of the interface type `from`.
    pub fn assert_from<T: GoType>(&self, from: fn() -> &'static Type) -> T {
        match self.downcast::<T>() {
            Some(v) => v,
            None if T::go_type().kind == Kind::Interface => self.lacks(T::go_type()),
            None => crate::panic::type_assertion(Some(from()), self.ty(), T::go_type(), None),
        }
    }

    /// The panic of `x.(I)` when the dynamic type lacks a method of I.
    fn lacks(&self, inter: &'static Type) -> ! {
        let missing = self.t.and_then(|t| t.missing(inter));
        crate::panic::type_assertion(None, self.ty(), inter, missing.as_deref())
    }

    /// `v, ok := x.(T)`.
    pub fn assert_ok<T: GoType + Zero>(&self) -> (T, bool) {
        match self.downcast::<T>() {
            Some(v) => (v, true),
            None => (T::zero(), false),
        }
    }

    fn downcast<T: GoType>(&self) -> Option<T> {
        if !self.is::<T>() {
            return None;
        }
        if T::go_type().kind == Kind::Interface {
            // To an interface type: the same value, as that type.
            return Some(from_any::<T>(*self));
        }
        self.val_opt().and_then(|v| v.downcast_ref::<T>()).cloned()
    }

    /// `x.(I)` for the interface type I, `inter`.
    pub fn assert_iface(&self, inter: &'static Type) -> Iface {
        if self.implements(inter) {
            return self.clone();
        }
        self.lacks(inter)
    }

    /// `v, ok := x.(I)`.
    pub fn assert_iface_ok(&self, inter: &'static Type) -> (Iface, bool) {
        if self.implements(inter) {
            (self.clone(), true)
        } else {
            (Iface::zero(), false)
        }
    }

    /// The value as `any`: itself. (A non-empty interface's to_any takes
    /// its itab's type.)
    #[inline]
    pub fn to_any(&self) -> Iface {
        *self
    }

    /// The value as a value of the interface type T, whose methods its
    /// dynamic type has, as a conversion or an assertion made sure (4.6).
    #[inline]
    pub fn to<T: GoType>(&self) -> T {
        from_any::<T>(*self)
    }
}

/// A non-empty interface value's assertions and type switches go through
/// its any form, as Iface's do.
impl crate::iface::NonEmpty {
    /// The value as a value of the interface type T (Iface::to).
    #[inline]
    pub fn to<T: GoType>(&self) -> T {
        from_any::<T>(self.to_any())
    }

    pub fn is<T: GoType>(&self) -> bool {
        self.to_any().is::<T>()
    }

    pub fn assert<T: GoType>(&self) -> T {
        self.to_any().assert::<T>()
    }

    pub fn assert_ok<T: GoType + Zero>(&self) -> (T, bool) {
        self.to_any().assert_ok::<T>()
    }

    pub fn implements(&self, inter: &'static Type) -> bool {
        self.to_any().implements(inter)
    }

    pub fn assert_iface(&self, inter: &'static Type) -> Iface {
        self.to_any().assert_iface(inter)
    }

    pub fn assert_iface_ok(&self, inter: &'static Type) -> (Iface, bool) {
        self.to_any().assert_iface_ok(inter)
    }

    pub fn get<T: Clone + 'static>(&self, t: &'static Type) -> Option<T> {
        self.to_any().get::<T>(t)
    }
}

// ---- Arithmetic (4.7).

/// / and % with Go's rules: truncation, a panic on integer division by
/// zero, and no overflow panic.
pub trait GoArith: Sized {
    fn div(self, b: Self) -> Self;
    fn rem(self, b: Self) -> Self;
}

macro_rules! arith_int {
    ($($t:ty),*) => {
        $(impl GoArith for $t {
            #[inline]
            fn div(self, b: Self) -> Self { GoInt::go_div(self, b) }
            #[inline]
            fn rem(self, b: Self) -> Self { GoInt::go_rem(self, b) }
        })*
    };
}
arith_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl GoArith for f64 {
    fn div(self, b: Self) -> Self {
        self / b
    }
    fn rem(self, _b: Self) -> Self {
        unreachable!("Go has no % on floats")
    }
}
impl GoArith for f32 {
    fn div(self, b: Self) -> Self {
        self / b
    }
    fn rem(self, _b: Self) -> Self {
        unreachable!("Go has no % on floats")
    }
}
impl GoArith for C128 {
    fn div(self, b: Self) -> Self {
        C128::div(self, b)
    }
    fn rem(self, _b: Self) -> Self {
        unreachable!("Go has no % on complex numbers")
    }
}
impl GoArith for C64 {
    fn div(self, b: Self) -> Self {
        C64::div(self, b)
    }
    fn rem(self, _b: Self) -> Self {
        unreachable!("Go has no % on complex numbers")
    }
}

pub fn go_div<T: GoArith>(a: T, b: T) -> T {
    a.div(b)
}

pub fn go_rem<T: GoArith>(a: T, b: T) -> T {
    a.rem(b)
}

/// A shift count of any integer type; a negative one panics.
pub trait ShiftCount: Copy {
    fn count(self) -> u64;
}
macro_rules! shift_signed {
    ($($t:ty),*) => { $(impl ShiftCount for $t { #[inline] fn count(self) -> u64 { crate::num::shift_count(self as i64) } })* };
}
macro_rules! shift_unsigned {
    ($($t:ty),*) => { $(impl ShiftCount for $t { #[inline] fn count(self) -> u64 { self as u64 } })* };
}
shift_signed!(i8, i16, i32, i64, isize);
shift_unsigned!(u8, u16, u32, u64, usize);

pub fn go_shl<T: GoInt, S: ShiftCount>(x: T, s: S) -> T {
    x.go_shl(s.count())
}

pub fn go_shr<T: GoInt, S: ShiftCount>(x: T, s: S) -> T {
    x.go_shr(s.count())
}

pub trait FloatToInt<I> {
    fn to_int(self) -> I;
}
macro_rules! float_to_int {
    ($f:ty, $to_i32:ident, $to_i64:ident, $to_u64:ident) => {
        float_to_int!($f, $to_i32 => i8, i16, i32, u8, u16);
        float_to_int!($f, $to_i64 => i64, isize, u32);
        float_to_int!($f, $to_u64 => u64, usize);
    };
    ($f:ty, $through:ident => $($i:ty),*) => {
        $(impl FloatToInt<$i> for $f {
            #[inline]
            fn to_int(self) -> $i {
                crate::num::$through(self) as $i
            }
        })*
    };
}
float_to_int!(f64, f64_to_i32, f64_to_i64, f64_to_u64);
float_to_int!(f32, f32_to_i32, f32_to_i64, f32_to_u64);

pub fn go_float_to_int<F: FloatToInt<I>, I>(v: F) -> I {
    v.to_int()
}

/// Go's min and max.
pub trait GoMinMax: PartialOrd + Clone {
    fn least(a: Self, b: Self) -> Self
    where
        Self: Sized,
    {
        if b < a { b } else { a }
    }
    fn greatest(a: Self, b: Self) -> Self
    where
        Self: Sized,
    {
        if b > a { b } else { a }
    }
}
impl GoMinMax for GoString {}
macro_rules! minmax_int {
    ($($t:ty),*) => { $(impl GoMinMax for $t {})* };
}
minmax_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
/// Floats that compare neither less nor greater are equal or have a NaN
/// among them. Equal ones differ only when they are zeros: -0 is less
/// than +0, so the sign is the bits' or for min and their and for max.
macro_rules! minmax_float {
    ($($t:ident, $nans:ident;)*) => { $(impl GoMinMax for $t {
        #[inline]
        fn least(a: $t, b: $t) -> $t {
            if b < a {
                b
            } else if a < b {
                a
            } else if a == b {
                $t::from_bits(a.to_bits() | b.to_bits())
            } else {
                crate::num::$nans::least(a, b)
            }
        }
        #[inline]
        fn greatest(a: $t, b: $t) -> $t {
            if b > a {
                b
            } else if a > b {
                a
            } else if a == b {
                $t::from_bits(a.to_bits() & b.to_bits())
            } else {
                crate::num::$nans::greatest(a, b)
            }
        }
    })* };
}
minmax_float!(f64, nans_of_f64; f32, nans_of_f32;);

pub fn go_min<T: GoMinMax>(a: T, b: T) -> T {
    T::least(a, b)
}

pub fn go_max<T: GoMinMax>(a: T, b: T) -> T {
    T::greatest(a, b)
}

/// An array index, checked as Go checks it.
/// Go's offset of the last of a struct's first fields, from each one's
/// size and alignment: unsafe.Offsetof where type arguments decide them.
pub fn go_offset(fields: &[(usize, usize)]) -> usize {
    let mut off: usize = 0;
    for (i, &(size, align)) in fields.iter().enumerate() {
        off = off.div_ceil(align) * align;
        if i + 1 < fields.len() {
            off += size;
        }
    }
    off
}

#[inline]
pub fn go_index(i: impl Index, len: usize) -> usize {
    if i.at() < 0 || i.at() as usize >= len {
        crate::panic::index_out_of_range(i, len as isize)
    }
    i.at() as usize
}

// ---- defer, panic, recover (3.12) and go (3.13).

pub use crate::panic::defer_scope;

/// The builtin print and println: to standard error.
pub fn go_print(args: &[&dyn crate::print::Printable], ln: bool) {
    crate::print::print(args, ln)
}

/// Runs a program: Go's main on a thread with a large stack, then exit.
pub use crate::run_main;

// ---- Slices (4.3, 4.10).

impl<T: Copy + Zero + 'static> From<Vec<T>> for Slice<T> {
    fn from(v: Vec<T>) -> Self {
        Slice::from_vec(v)
    }
}

impl<T> Slice<T> {
    pub fn nil() -> Self {
        Zero::zero()
    }

    /// A pointer to element i, bounds-checked.
    pub fn elem_ptr(&self, i: impl Index) -> Ptr<T> {
        self.index_addr(i)
    }
}

impl Slice<u8> {
    /// append(b, s...) of a string's bytes.
    pub fn append_str(&self, s: GoString) -> Slice<u8> {
        self.append(s.as_bytes())
    }
}

/// Whether values of a type hold pointers, which Go's allocator sizes by.
pub fn has_pointers(t: &Type) -> bool {
    match t.kind {
        Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 => false,
        Kind::Array => t.elem.map(|e| has_pointers(e())).unwrap_or(false),
        Kind::Struct => t.fields.iter().any(|f| has_pointers((f.typ)())),
        _ => true,
    }
}

impl<T: Copy> Slice<T> {
    /// The slice's elements in order, with the length fixed when ranging
    /// starts, as Go's range is.
    pub fn range(self) -> impl Iterator<Item = (isize, T)> {
        let n = self.len();
        (0..n).map(move |i| (i, self.get(i)))
    }
}

impl<T: 'static> Slice<T> {
    /// A slice of a whole array, sharing it.
    pub fn of_array<const N: usize>(p: Ptr<[T; N]>) -> Slice<T> {
        p.slice(None, None, None)
    }
}

// ---- Maps (4.3, 4.10).

impl<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero> Map<K, V> {
    pub fn new() -> Self {
        Map::make(0)
    }

    pub fn from(kvs: Vec<(K, V)>) -> Self {
        let m = Map::make(kvs.len() as isize);
        for (k, v) in kvs {
            m.set(k, v);
        }
        m
    }

    pub fn get_ok(&self, k: &K) -> (V, bool) {
        self.get2(k)
    }

    pub fn insert(&self, k: K, v: V) {
        self.set(k, v)
    }

    /// The map's entries, as Go's range visits them: an entry deleted
    /// before it is reached is not visited.
    pub fn range(&self) -> impl Iterator<Item = (K, V)> {
        let mut it = self.iter();
        std::iter::from_fn(move || {
            let (ok, k, v) = it.next();
            if ok {
                Some((k, v))
            } else {
                None
            }
        })
    }
}

// ---- Channels (3.9, 3.14).

impl<T: Clone + Zero + Send + 'static> Chan<T> {
    pub fn new(n: isize) -> Self {
        Chan::make(n)
    }
}

impl<T: Clone + Zero + Send + 'static, const D: u8> Chan<T, D> {
    pub fn recv_ok(&self) -> (T, bool) {
        self.recv2()
    }

    /// `<-ch`.
    pub fn recv(&self) -> T {
        self.recv2().0
    }

    /// One step of `for v := range ch`.
    pub fn recv_until_closed(&self) -> Option<T> {
        let (v, ok) = self.recv2();
        if ok {
            Some(v)
        } else {
            None
        }
    }

    pub fn send_case(&self, v: T) -> Box<dyn OwnedCase> {
        Box::new(crate::chan::SendCase::new(self.both(), v))
    }

    pub fn recv_case(&self) -> Box<dyn OwnedCase> {
        Box::new(crate::chan::RecvCase::new(self.both()))
    }
}

/// A received value, as select hands it to the case that received it.
pub struct Received(Option<Box<dyn Any + Send>>);

impl Received {
    pub fn downcast<T: Zero + 'static>(self) -> T {
        match self.0.and_then(|b| b.downcast::<T>().ok()) {
            Some(v) => *v,
            None => T::zero(),
        }
    }
}

/// A select case that owns its channel and value.
pub trait OwnedCase {
    fn case(&mut self) -> &mut dyn SelectCase;
    fn take(&mut self) -> Received;
}

impl<T: Clone + Zero + Send + 'static> OwnedCase for crate::chan::SendCase<T> {
    fn case(&mut self) -> &mut dyn SelectCase {
        self
    }
    fn take(&mut self) -> Received {
        Received(None)
    }
}

impl<T: Clone + Zero + Send + 'static> OwnedCase for crate::chan::RecvCase<T> {
    fn case(&mut self) -> &mut dyn SelectCase {
        self
    }
    fn take(&mut self) -> Received {
        Received(self.v.take().map(|v| Box::new(v) as Box<dyn Any + Send>))
    }
}

/// `select`: the index of the case chosen, and for a receive the value
/// and whether it came from a send; -1 for the default.
pub fn select(mut cases: Vec<Box<dyn OwnedCase>>, has_default: bool) -> (isize, (Received, bool)) {
    let (i, ok) = {
        let mut refs: Vec<&mut dyn SelectCase> = cases.iter_mut().map(|c| c.case()).collect();
        crate::chan::select(&mut refs, !has_default)
    };
    if i < 0 {
        return (-1, (Received(None), false));
    }
    let got = cases[i as usize].take();
    (i, (got, ok))
}

// ---- Strings (4.3, 4.8).

impl GoString {
    pub fn new() -> GoString {
        Zero::zero()
    }

    pub fn from_rune(r: i64) -> GoString {
        crate::string::from_rune(r)
    }

    pub fn from_runes(rs: &Slice<i32>) -> GoString {
        crate::string::from_runes(rs)
    }

    pub fn to_runes(&self) -> Slice<i32> {
        crate::string::to_runes(self)
    }

    /// The string's runes with their byte offsets, U+FFFD for each byte
    /// that does not begin a valid encoding, as Go's range gives them.
    pub fn runes(self) -> impl Iterator<Item = (isize, i32)> {
        let mut i = 0usize;
        std::iter::from_fn(move || {
            let b = self.as_bytes();
            if i >= b.len() {
                return None;
            }
            let (r, n) = crate::string::decode_rune(&b[i..]);
            let at = i as isize;
            i += n;
            Some((at, r))
        })
    }

    pub fn from_raw(p: Ptr<u8>, n: isize) -> GoString {
        crate::string::from_raw(p.raw(), n)
    }

    pub fn data(&self) -> Ptr<u8> {
        crate::string::data(self)
    }
}

impl std::ops::Add for GoString {
    type Output = GoString;
    fn add(self, o: GoString) -> GoString {
        self.concat(&o)
    }
}

impl std::ops::Add<&'static str> for GoString {
    type Output = GoString;
    #[inline]
    fn add(self, o: &'static str) -> GoString {
        self + GoString::lit(o)
    }
}

impl std::ops::Add<GoString> for &'static str {
    type Output = GoString;
    #[inline]
    fn add(self, o: GoString) -> GoString {
        GoString::lit(self) + o
    }
}

// ---- Declarations.

/// The parts of a struct declaration that follow from its fields: its
/// zero value, and for a comparable struct == and hashing over the fields
/// that are not blank.
#[macro_export]
macro_rules! go_struct {
    // The type parameters, written once in each expansion: a macro
    // cannot repeat them inside the optional compare part.
    ($name:ident <$($tp:ident),*> { $($f:ident),* } compare { $($c:ident : $ct:ty),* }) => {
        $crate::go_struct!(@zero $name [$($tp),*] { $($f),* });
        $crate::go_struct!(@compare $name [$($tp),*] { $($c : $ct),* });
    };
    ($name:ident <$($tp:ident),*> { $($f:ident),* }) => {
        $crate::go_struct!(@zero $name [$($tp),*] { $($f),* });
    };
    ($name:ident <$($tp:ident),*> parts { $($f:ident : $ft:ty),* } compare { $($c:ident : $ct:ty),* }) => {
        $crate::go_struct!(@parts $name [$($tp),*] { $($f : $ft),* });
        $crate::go_struct!(@compare $name [$($tp),*] { $($c : $ct),* });
    };
    ($name:ident <$($tp:ident),*> parts { $($f:ident : $ft:ty),* }) => {
        $crate::go_struct!(@parts $name [$($tp),*] { $($f : $ft),* });
    };
    ($name:ident { $($f:ident),* } $(compare { $($c:ident : $ct:ty),* })?) => {
        $crate::go_struct!(@zero $name [] { $($f),* });
        $($crate::go_struct!(@compare $name [] { $($c : $ct),* });)?
    };
    (@parts $name:ident [$($tp:ident),*] { $($f:ident : $ft:ty),* }) => {
        impl<$($tp),*> $crate::mem::Zero for $name<$($tp),*>
        where
            $($ft: $crate::mem::Zero),*
        {
            fn zero() -> Self {
                $crate::must_fit_a_frame!(Self);
                $name { $($f: $crate::mem::Zero::zero()),* }
            }
            unsafe fn zero_at(p_: *mut Self) {
                $(unsafe { $crate::mem::Zero::zero_at(&raw mut (*p_).$f) };)*
            }
            const NO_POINTERS: bool = true $(&& $crate::mem::no_pointers_in(|s_: &Self| &s_.$f))*;
            const COPIED_AS_A_BLOCK: bool = $crate::mem::more_fields_than_registers(&[$(stringify!($f)),*]) $(|| $crate::mem::copies_a_block_in(|s_: &Self| &s_.$f))*;
            const ONLY_POINTERS: bool = !<Self as $crate::mem::Zero>::NO_POINTERS $(&& $crate::mem::only_pointers_in(|s_: &Self| &s_.$f))*;
        }
    };
    (@zero $name:ident [$($tp:ident),*] { }) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $crate::must_fit_a_frame!(Self);
                $name {}
            }
            unsafe fn zero_at(_: *mut Self) {}
            const NO_POINTERS: bool = true;
            const COPIED_AS_A_BLOCK: bool = false;
            const ONLY_POINTERS: bool = false;
        }
    };
    (@zero $name:ident [$($tp:ident),*] { $($f:ident),* }) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $crate::must_fit_a_frame!(Self);
                $name { $($f: $crate::mem::Zero::zero()),* }
            }
            unsafe fn zero_at(p_: *mut Self) {
                $(unsafe { $crate::mem::Zero::zero_at(&raw mut (*p_).$f) };)*
            }
            const NO_POINTERS: bool = true $(&& $crate::mem::no_pointers_in(|s_: &Self| &s_.$f))*;
            const COPIED_AS_A_BLOCK: bool = $crate::mem::more_fields_than_registers(&[$(stringify!($f)),*]) $(|| $crate::mem::copies_a_block_in(|s_: &Self| &s_.$f))*;
            const ONLY_POINTERS: bool = !<Self as $crate::mem::Zero>::NO_POINTERS $(&& $crate::mem::only_pointers_in(|s_: &Self| &s_.$f))*;
        }
    };
    (@compare $name:ident [$($tp:ident),*] { }) => {
        impl<$($tp),*> std::cmp::PartialEq for $name<$($tp),*> {
            fn eq(&self, _: &Self) -> bool {
                true
            }
        }
        impl<$($tp),*> $crate::iface::GoHash for $name<$($tp),*> {
            fn go_hash(&self, _: &mut dyn std::hash::Hasher) {}
        }
    };
    // == and hashing go by the compared fields' types, not by bounds on
    // the type parameters: a struct of a *T and an int compares whatever
    // T is.
    (@compare $name:ident [$($tp:ident),*] { $($c:ident : $ct:ty),* }) => {
        impl<$($tp),*> std::cmp::PartialEq for $name<$($tp),*>
        where
            $($ct: std::cmp::PartialEq),*
        {
            fn eq(&self, o_: &Self) -> bool {
                true $(&& self.$c == o_.$c)*
            }
        }
        impl<$($tp),*> $crate::iface::GoHash for $name<$($tp),*>
        where
            $($ct: $crate::iface::GoHash),*
        {
            fn go_hash(&self, h_: &mut dyn std::hash::Hasher) {
                $($crate::iface::GoHash::go_hash(&self.$c, h_);)*
            }
        }
    };
}

/// The parts of a newtype declaration (a named type that is not a
/// struct): its zero value, and == and ordering when its underlying type
/// has them.
#[macro_export]
macro_rules! go_newtype {
    // A generic newtype whose underlying type leaves a type parameter
    // unused, `type ID[T any] int`, holds a PhantomData marker beside
    // the value.
    ($name:ident <$($tp:ident),*> marked, $u:ty $(, $flag:ident)*) => {
        $crate::go_newtype!(@zero $name [$($tp),*] $u, std::marker::PhantomData);
        $crate::go_newtype!(@flags $name [$($tp),*] $u; $($flag),*);
    };
    ($name:ident <$($tp:ident),*>, $u:ty $(, $flag:ident)*) => {
        $crate::go_newtype!(@zero $name [$($tp),*] $u);
        $crate::go_newtype!(@flags $name [$($tp),*] $u; $($flag),*);
    };
    ($name:ident, $u:ty $(, $flag:ident)*) => {
        $crate::go_newtype!(@zero $name [] $u);
        $crate::go_newtype!(@flags $name [] $u; $($flag),*);
    };
    // One flag at a time: a macro cannot repeat the type parameters
    // inside the repetition of the flags.
    (@flags $name:ident $tps:tt $u:ty; $flag:ident $(, $rest:ident)*) => {
        $crate::go_newtype!(@$flag $name $tps $u);
        $crate::go_newtype!(@flags $name $tps $u; $($rest),*);
    };
    (@flags $name:ident $tps:tt $u:ty;) => {};
    (@zero $name:ident [$($tp:ident),*] $u:ty $(, $marker:expr)?) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $crate::must_fit_a_frame!(Self);
                $name($crate::mem::Zero::zero() $(, $marker)?)
            }
            unsafe fn zero_at(p_: *mut Self) {
                unsafe { $crate::mem::Zero::zero_at(&raw mut (*p_).0) }
            }
            const NO_POINTERS: bool = <$u as $crate::mem::Zero>::NO_POINTERS;
            const COPIED_AS_A_BLOCK: bool = <$u as $crate::mem::Zero>::COPIED_AS_A_BLOCK;
            const ONLY_POINTERS: bool = <$u as $crate::mem::Zero>::ONLY_POINTERS;
        }
        impl<$($tp),*> $crate::go::GoUnder for $name<$($tp),*> {
            type Under = $u;
            fn under(self) -> $u {
                self.0
            }
            fn wrap(u_: $u) -> Self {
                $name(u_ $(, $marker)?)
            }
            fn under_mut(&mut self) -> &mut $u {
                &mut self.0
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::place::Named for $name<$($tp),*> {
            type Elements = $u;
            #[inline(always)]
            fn elements(&self) -> $u {
                self.0.clone()
            }
        }
        impl<$($tp),*> $crate::place::NamedVariable for $name<$($tp),*> {
            type Elements = $crate::Ptr<$u>;
            #[inline(always)]
            fn elements_in(variable_: $crate::Ptr<Self>) -> $crate::Ptr<$u> {
                // SAFETY: a named type is a repr(transparent) struct of its
                // underlying type.
                $crate::Ptr::from_raw($crate::place::Place::base(variable_).raw() as *mut $u)
            }
        }
    };
    (@add $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> std::ops::Add for $name<$($tp),*> {
            type Output = Self;
            fn add(self, b_: Self) -> Self {
                <Self as $crate::go::GoUnder>::wrap(self.0 + b_.0)
            }
        }
    };
    (@number $name:ident [$($tp:ident),*] $u:ty) => {
        $crate::go_newtype!(@add $name [$($tp),*] $u);
        impl<$($tp: $crate::go::GoValue),*> $crate::go::GoNum for $name<$($tp),*> {
            const IS_FLOAT: bool = <$u as $crate::go::GoNum>::IS_FLOAT;
            const IS_SIGNED: bool = <$u as $crate::go::GoNum>::IS_SIGNED;
            const IS_COMPLEX: bool = <$u as $crate::go::GoNum>::IS_COMPLEX;
            fn to_i64(self) -> i64 { self.0.to_i64() }
            fn to_u64(self) -> u64 { self.0.to_u64() }
            fn to_f64(self) -> f64 { self.0.to_f64() }
            fn from_i64(v_: i64) -> Self { <Self as $crate::go::GoUnder>::wrap(<$u as $crate::go::GoNum>::from_i64(v_)) }
            fn from_u64(v_: u64) -> Self { <Self as $crate::go::GoUnder>::wrap(<$u as $crate::go::GoNum>::from_u64(v_)) }
            fn from_f64(v_: f64) -> Self { <Self as $crate::go::GoUnder>::wrap(<$u as $crate::go::GoNum>::from_f64(v_)) }
            fn to_c128(self) -> $crate::num::C128 { self.0.to_c128() }
            fn from_c128(v_: $crate::num::C128) -> Self { <Self as $crate::go::GoUnder>::wrap(<$u as $crate::go::GoNum>::from_c128(v_)) }
            fn from_constant(wide_: $crate::num::C128, narrow_: $crate::num::C64) -> Self { <Self as $crate::go::GoUnder>::wrap(<$u as $crate::go::GoNum>::from_constant(wide_, narrow_)) }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::go::GoArith for $name<$($tp),*> {
            fn div(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap($crate::go::GoArith::div(self.0, b_.0)) }
            fn rem(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap($crate::go::GoArith::rem(self.0, b_.0)) }
        }
        impl<$($tp: $crate::go::GoValue),*> std::ops::Sub for $name<$($tp),*> { type Output = Self; fn sub(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0 - b_.0) } }
        impl<$($tp: $crate::go::GoValue),*> std::ops::Mul for $name<$($tp),*> { type Output = Self; fn mul(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0 * b_.0) } }
        impl<$($tp: $crate::go::GoValue),*> $crate::go::GoNeg for $name<$($tp),*> { fn go_neg(self) -> Self { <Self as $crate::go::GoUnder>::wrap($crate::go::go_neg(self.0)) } }
    };
    (@integer $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::num::GoInt for $name<$($tp),*> {
            fn go_div(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0.go_div(b_.0)) }
            fn go_rem(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0.go_rem(b_.0)) }
            fn go_shl(self, s_: u64) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0.go_shl(s_)) }
            fn go_shr(self, s_: u64) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0.go_shr(s_)) }
        }
        impl<$($tp: $crate::go::GoValue),*> std::ops::BitAnd for $name<$($tp),*> { type Output = Self; fn bitand(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0 & b_.0) } }
        impl<$($tp: $crate::go::GoValue),*> std::ops::BitOr for $name<$($tp),*> { type Output = Self; fn bitor(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0 | b_.0) } }
        impl<$($tp: $crate::go::GoValue),*> std::ops::BitXor for $name<$($tp),*> { type Output = Self; fn bitxor(self, b_: Self) -> Self { <Self as $crate::go::GoUnder>::wrap(self.0 ^ b_.0) } }
        impl<$($tp: $crate::go::GoValue),*> std::ops::Not for $name<$($tp),*> { type Output = Self; fn not(self) -> Self { <Self as $crate::go::GoUnder>::wrap(!self.0) } }
    };
    // == and hashing go by the underlying type, not by bounds on the type
    // parameters: `type ID[T any] int` compares whatever T is.
    (@compare $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> std::cmp::PartialEq for $name<$($tp),*>
        where
            $u: std::cmp::PartialEq,
        {
            #[inline]
            fn eq(&self, o_: &Self) -> bool {
                self.0 == o_.0
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::iface::GoHash for $name<$($tp),*>
        where
            $u: $crate::iface::GoHash,
        {
            fn go_hash(&self, h_: &mut dyn std::hash::Hasher) {
                $crate::iface::GoHash::go_hash(&self.0, h_)
            }
        }
    };
    // A slice, an array or a pointer to an array, which generic code over
    // a union of them indexes.
    (@array $name:ident [$($tp:ident),*] $u:ty) => {
        $crate::go_newtype!(@seq $name [$($tp),*] $u);
        impl<$($tp: $crate::go::GoValue),*> $crate::GoArray for $name<$($tp),*> {
            const LEN: usize = <$u as $crate::GoArray>::LEN;
        }
    };
    (@seq $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::GoSeq for $name<$($tp),*> {
            type Elem = <$u as $crate::GoSeq>::Elem;
            type Saved = <$u as $crate::GoSeq>::Saved;
            fn len(base_: $crate::Ptr<Self>) -> isize {
                $crate::GoSeq::len($crate::addr!(base_.0))
            }
            fn cap(base_: $crate::Ptr<Self>) -> isize {
                $crate::GoSeq::cap($crate::addr!(base_.0))
            }
            #[inline]
            fn save(base_: impl std::ops::FnOnce() -> $crate::Ptr<Self>) -> Self::Saved {
                <$u as $crate::GoSeq>::save(|| $crate::addr!((base_()).0))
            }
            #[inline]
            fn element(base_: impl std::ops::FnOnce() -> $crate::Ptr<Self>, saved_: Self::Saved, i_: impl $crate::slice::Index) -> $crate::Ptr<Self::Elem> {
                <$u as $crate::GoSeq>::element(|| $crate::addr!((base_()).0), saved_, i_)
            }
        }
    };
    (@order $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> std::cmp::PartialOrd for $name<$($tp),*>
        where
            $u: std::cmp::PartialOrd,
        {
            fn partial_cmp(&self, o_: &Self) -> std::option::Option<std::cmp::Ordering> {
                std::cmp::PartialOrd::partial_cmp(&self.0, &o_.0)
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::go::GoMinMax for $name<$($tp),*>
        where
            $u: $crate::go::GoMinMax,
        {
            fn least(a_: Self, b_: Self) -> Self {
                <Self as $crate::go::GoUnder>::wrap($crate::go::GoMinMax::least(a_.0, b_.0))
            }
            fn greatest(a_: Self, b_: Self) -> Self {
                <Self as $crate::go::GoUnder>::wrap($crate::go::GoMinMax::greatest(a_.0, b_.0))
            }
        }
    };
}

/// Everything translated code names unqualified.
/// Go's nil, of the type the Rust around it has.
#[inline(always)]
pub fn nil<T: Zero>() -> T {
    T::zero()
}

pub mod prelude {
    pub use super::{
        defer_scope, go_convert, go_div, go_float_to_int, go_index, go_max, go_min, go_print, go_rem, go_shl, go_shr, nil, select, error, go_neg, panic, GoBytes, GoEq, GoInteger, GoNeg, GoNum, GoNumber, GoNumeric, GoOrdered, GoRunes, GoType, GoUnder, GoValue, Variadic,     };
    pub use super::GoInterface;
    pub use crate::chan::{Chan, RecvChan, SendChan};
    pub use crate::func::go_spawn;
    // Field, Kind, Method, Type and Val, the descriptors' parts, are
    // not here: Go programs name their own types so (go/ast.Field,
    // reflect.Kind), and generated code writes gort::Field instead.
    pub use crate::iface::{GoHash, Iface, NonEmpty};
    pub use crate::mem::{Global, Ptr, UPtr, Zero};
    pub use crate::place::Place as _;
    pub use crate::num::{C128, C64};
    pub use super::Of as _;
    pub use crate::slice::copy_string;
    pub use crate::string::GoString;
    pub use crate::{addr, args, get, go_interface, go_metadata, go_struct, set, variadic};
}

/// Negation as Go's: wrapping for integers, unsigned ones included.
pub trait GoNeg {
    fn go_neg(self) -> Self;
}
macro_rules! go_neg_int {
    ($($t:ty),*) => { $(impl GoNeg for $t { fn go_neg(self) -> Self { self.wrapping_neg() } })* };
}
go_neg_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
impl GoNeg for f64 {
    fn go_neg(self) -> Self {
        -self
    }
}
impl GoNeg for f32 {
    fn go_neg(self) -> Self {
        -self
    }
}
impl GoNeg for C128 {
    fn go_neg(self) -> Self {
        self.neg()
    }
}
impl GoNeg for C64 {
    fn go_neg(self) -> Self {
        self.neg()
    }
}

pub fn go_neg<T: GoNeg>(v: T) -> T {
    v.go_neg()
}

/// A string or a byte slice, as generic code over both reads it.
pub trait GoBytes: Sized {
    fn len(&self) -> isize;
    fn byte_at(&self, i: impl Index) -> u8;
    fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Self;
    #[inline]
    fn part(&self, ends: impl crate::slice::Ends) -> Self {
        let (lo, hi) = ends.ends();
        self.slice(lo, hi, None)
    }
    fn to_go_string(&self) -> GoString;
    fn to_bytes(&self) -> Slice<u8>;
    fn from_go_string(s: GoString) -> Self;
    fn from_bytes(b: Slice<u8>) -> Self;
    fn convert<U: GoBytes>(&self) -> U;
}

impl<T: GoUnder<Under: ByteSeq> + Copy> GoBytes for T {
    fn len(&self) -> isize {
        ByteSeq::len(&self.under())
    }
    fn byte_at(&self, i: impl Index) -> u8 {
        ByteSeq::byte_at(&self.under(), i)
    }
    fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Self {
        Self::wrap(ByteSeq::slice(&self.under(), lo, hi, max))
    }
    fn to_go_string(&self) -> GoString {
        ByteSeq::to_go_string(&self.under())
    }
    fn to_bytes(&self) -> Slice<u8> {
        ByteSeq::to_bytes(&self.under())
    }
    fn from_go_string(s: GoString) -> Self {
        Self::wrap(ByteSeq::from_go_string(s))
    }
    fn from_bytes(b: Slice<u8>) -> Self {
        Self::wrap(ByteSeq::from_bytes(b))
    }
    fn convert<U: GoBytes>(&self) -> U {
        ByteSeq::convert(&self.under())
    }
}

pub trait ByteSeq: Sized {
    fn len(&self) -> isize;
    fn byte_at(&self, i: impl Index) -> u8;
    fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Self;
    fn to_go_string(&self) -> GoString;
    fn to_bytes(&self) -> Slice<u8>;
    fn from_go_string(s: GoString) -> Self;
    fn from_bytes(b: Slice<u8>) -> Self;
    fn convert<U: GoBytes>(&self) -> U;
}

impl ByteSeq for GoString {
    fn len(&self) -> isize {
        GoString::len(self)
    }
    fn byte_at(&self, i: impl Index) -> u8 {
        GoString::byte_at(self, i)
    }
    fn slice(&self, lo: impl Bound, hi: impl Bound, _max: impl Bound) -> Self {
        self.substr(lo, hi)
    }
    fn to_go_string(&self) -> GoString {
        self.clone()
    }
    fn to_bytes(&self) -> Slice<u8> {
        Slice::copy_of(self.as_bytes())
    }
    fn from_go_string(s: GoString) -> Self {
        s
    }
    fn from_bytes(b: Slice<u8>) -> Self {
        GoString::from_bytes(b.as_slice())
    }
    fn convert<U: GoBytes>(&self) -> U {
        U::from_go_string(*self)
    }
}

impl ByteSeq for Slice<u8> {
    fn len(&self) -> isize {
        Slice::len(self)
    }
    fn byte_at(&self, i: impl Index) -> u8 {
        self.get(i)
    }
    fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Self {
        Slice::slice(self, lo, hi, max)
    }
    fn to_go_string(&self) -> GoString {
        GoString::from_bytes(self.as_slice())
    }
    fn to_bytes(&self) -> Slice<u8> {
        *self
    }
    fn from_go_string(s: GoString) -> Self {
        Slice::copy_of(s.as_bytes())
    }
    fn from_bytes(b: Slice<u8>) -> Self {
        b
    }
    fn convert<U: GoBytes>(&self) -> U {
        U::from_bytes(*self)
    }
}

pub trait GoRunes: Sized {
    fn len(&self) -> isize;
    fn to_go_string(&self) -> GoString;
    fn to_runes(&self) -> Slice<i32>;
    fn from_go_string(s: GoString) -> Self;
    fn from_runes(rs: Slice<i32>) -> Self;
    fn convert<U: GoRunes>(&self) -> U;
}

impl<T: GoUnder<Under: RuneSeq> + Copy> GoRunes for T {
    fn len(&self) -> isize {
        RuneSeq::len(&self.under())
    }
    fn to_go_string(&self) -> GoString {
        RuneSeq::to_go_string(&self.under())
    }
    fn to_runes(&self) -> Slice<i32> {
        RuneSeq::to_runes(&self.under())
    }
    fn from_go_string(s: GoString) -> Self {
        Self::wrap(RuneSeq::from_go_string(s))
    }
    fn from_runes(rs: Slice<i32>) -> Self {
        Self::wrap(RuneSeq::from_runes(rs))
    }
    fn convert<U: GoRunes>(&self) -> U {
        RuneSeq::convert(&self.under())
    }
}

pub trait RuneSeq: Sized {
    fn len(&self) -> isize;
    fn to_go_string(&self) -> GoString;
    fn to_runes(&self) -> Slice<i32>;
    fn from_go_string(s: GoString) -> Self;
    fn from_runes(rs: Slice<i32>) -> Self;
    fn convert<U: GoRunes>(&self) -> U;
}

impl RuneSeq for GoString {
    fn len(&self) -> isize {
        GoString::len(self)
    }
    fn to_go_string(&self) -> GoString {
        *self
    }
    fn to_runes(&self) -> Slice<i32> {
        GoString::to_runes(self)
    }
    fn from_go_string(s: GoString) -> Self {
        s
    }
    fn from_runes(rs: Slice<i32>) -> Self {
        GoString::from_runes(&rs)
    }
    fn convert<U: GoRunes>(&self) -> U {
        U::from_go_string(*self)
    }
}

impl RuneSeq for Slice<i32> {
    fn len(&self) -> isize {
        Slice::len(self)
    }
    fn to_go_string(&self) -> GoString {
        GoString::from_runes(self)
    }
    fn to_runes(&self) -> Slice<i32> {
        *self
    }
    fn from_go_string(s: GoString) -> Self {
        s.to_runes()
    }
    fn from_runes(rs: Slice<i32>) -> Self {
        rs
    }
    fn convert<U: GoRunes>(&self) -> U {
        U::from_runes(*self)
    }
}

/// The predeclared error interface.
#[allow(non_camel_case_types)]
#[repr(transparent)]
pub struct error(pub crate::iface::NonEmpty);
crate::go_interface!(error: NonEmpty);

impl GoType for error {
    fn go_type() -> &'static Type {
        describe_interface::<Self>("error", "", &["Error() string"], || vec![<crate::func::Func<dyn Fn() -> GoString + Send + Sync> as GoType>::go_type])
    }
}

#[allow(non_snake_case)]
impl error {
    pub fn Error(&self) -> GoString {
        let f = self.0.method::<fn(Receiver) -> GoString>(0);
        f(self.0.receiver())
    }
}

/// The parts of a named interface type's declaration, a newtype of
/// Iface (`pub struct I(pub Iface);`, or for a generic interface
/// `pub struct I<T>(pub Iface, pub PhantomData<fn() -> (T,)>);`): copies,
/// ==, hashing and the zero value are the Iface's, and the value derefs
/// to its Iface, through which its methods are called.
#[macro_export]
macro_rules! go_interface {
    ($name:ident <$($tp:ident),*>) => {
        $crate::go_interface!(@impls $name [$($tp),*] Iface false (<$crate::iface::Iface as $crate::mem::Zero>::zero(), std::marker::PhantomData));
    };
    ($name:ident) => {
        $crate::go_interface!(@impls $name [] Iface false (<$crate::iface::Iface as $crate::mem::Zero>::zero()));
    };
    ($name:ident <$($tp:ident),*>: NonEmpty) => {
        $crate::go_interface!(@impls $name [$($tp),*] NonEmpty true (<$crate::iface::NonEmpty as $crate::mem::Zero>::zero(), std::marker::PhantomData));
    };
    ($name:ident: NonEmpty) => {
        $crate::go_interface!(@impls $name [] NonEmpty true (<$crate::iface::NonEmpty as $crate::mem::Zero>::zero()));
    };
    (@impls $name:ident [$($tp:ident),*] $inner:ident $itab:literal ($($zero:tt)*)) => {
        impl<$($tp),*> $crate::go::GoInterface for $name<$($tp),*> {
            const ITAB: bool = $itab;

            fn dynamic(&self) -> $crate::iface::Iface {
                self.0.to_any()
            }
        }
        impl<$($tp),*> std::marker::Copy for $name<$($tp),*> {}
        impl<$($tp),*> std::clone::Clone for $name<$($tp),*> {
            fn clone(&self) -> Self {
                let mut c_: Self = $crate::mem::Zero::zero();
                c_.0 = std::clone::Clone::clone(&self.0);
                c_
            }
        }
        impl<$($tp),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $name($($zero)*)
            }
        }
        impl<$($tp),*> std::cmp::PartialEq for $name<$($tp),*> {
            #[inline]
            fn eq(&self, o_: &Self) -> bool {
                self.0 == o_.0
            }
        }
        impl<$($tp),*> $crate::iface::GoHash for $name<$($tp),*> {
            fn go_hash(&self, h_: &mut dyn std::hash::Hasher) {
                $crate::iface::GoHash::go_hash(&self.0, h_)
            }
        }
        impl<$($tp),*> $crate::print::Printable for $name<$($tp),*> {
            fn print_to(&self, out_: &mut std::vec::Vec<u8>) {
                $crate::print::Printable::print_to(&self.0, out_)
            }
        }
        impl<$($tp),*> std::ops::Deref for $name<$($tp),*> {
            type Target = $crate::iface::$inner;
            fn deref(&self) -> &$crate::iface::$inner {
                &self.0
            }
        }
        impl<$($tp),*> std::ops::DerefMut for $name<$($tp),*> {
            fn deref_mut(&mut self) -> &mut $crate::iface::$inner {
                &mut self.0
            }
        }
    };
}

impl crate::mem::UPtr {
    pub fn is_nil(&self) -> bool {
        self.p.is_null()
    }

    /// unsafe.Add.
    pub fn add(&self, n: isize) -> crate::mem::UPtr {
        crate::mem::UPtr { p: self.p.wrapping_offset(n) }
    }
}

impl<T: Zero> Slice<T> {
    /// clear(s): every element zero.
    pub fn clear(&self) {
        for x in self.as_mut_slice() {
            *x = T::zero();
        }
    }
}

impl<T: 'static> Slice<T> {
    /// unsafe.Slice(p, n), with runtime.unsafeslice's checks: n not
    /// negative, and the n elements within the address space.
    pub fn from_raw_ptr(p: Ptr<T>, n: isize) -> Slice<T> {
        const NIL: &str = "unsafe.Slice: ptr is nil and len is not zero";
        const LEN: &str = "unsafe.Slice: len out of range";
        if n < 0 {
            crate::panic::runtime_error(LEN)
        }
        let size = std::mem::size_of::<T>();
        let addr = p.raw() as usize;
        if size == 0 && addr == 0 && n > 0 {
            crate::panic::runtime_error(NIL)
        }
        match size.checked_mul(n as usize) {
            Some(mem) if mem <= addr.wrapping_neg() || mem == 0 => {}
            _ if addr == 0 => crate::panic::runtime_error(NIL),
            _ => crate::panic::runtime_error(LEN),
        }
        if p.is_nil() {
            return Zero::zero();
        }
        Slice::from_raw(p.raw(), n as usize, n as usize)
    }
}

#[cfg(test)]
mod tests {
    use crate::mem::Ptr;
    use crate::place::stores_a_number_first;

    struct FourNumbers {
        a: isize,
        b: isize,
        c: isize,
        d: isize,
    }
    crate::go_struct!(FourNumbers<> { a, b, c, d });
    struct FiveBytes {
        a: u8,
        b: u8,
        c: u8,
        d: u8,
        e: u8,
    }
    crate::go_struct!(FiveBytes<> { a, b, c, d, e });
    struct PointerAndNumber {
        p: Ptr<isize>,
        n: isize,
    }
    crate::go_struct!(PointerAndNumber<> { p, n });
    struct OnePointer {
        p: Ptr<isize>,
    }
    crate::go_struct!(OnePointer<> { p });
    struct TwoPointers {
        p: Ptr<isize>,
        q: OnePointer,
    }
    crate::go_struct!(TwoPointers<> { p, q });
    struct HoldsPointers {
        a: [Ptr<isize>; 2],
    }
    crate::go_struct!(HoldsPointers<> { a });

    #[test]
    fn a_store_through_nil_reads_or_writes_as_go_does() {
        const ON_ARM: bool = cfg!(target_arch = "aarch64");
        assert!(stores_a_number_first::<isize>());
        assert!(stores_a_number_first::<FourNumbers>());
        assert!(stores_a_number_first::<FiveBytes>());
        assert!(stores_a_number_first::<PointerAndNumber>());
        assert!(stores_a_number_first::<crate::GoString>());
        assert!(stores_a_number_first::<[isize; 2]>());
        assert_eq!(stores_a_number_first::<[isize; 3]>(), ON_ARM);
        assert_eq!(stores_a_number_first::<[u8; 17]>(), ON_ARM);
        assert_eq!(stores_a_number_first::<[isize; 8]>(), ON_ARM);
        assert!(!stores_a_number_first::<[isize; 9]>());
        assert!(!stores_a_number_first::<Ptr<isize>>());
        assert!(!stores_a_number_first::<OnePointer>());
        assert!(!stores_a_number_first::<TwoPointers>());
        assert!(!stores_a_number_first::<[OnePointer; 1]>());
        assert!(!stores_a_number_first::<[Ptr<isize>; 2]>());
        assert!(!stores_a_number_first::<HoldsPointers>());
    }
}
