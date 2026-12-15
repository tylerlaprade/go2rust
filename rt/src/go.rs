//! What translated code calls: the operations docs/translation_rules.md
//! names, over the runtime's value types.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::mem::Gc;

use crate::chan::{Chan, SelectCase};
use crate::func::Framed;
use crate::iface::{box_erased, copy_erased, eq_erased, hash_erased, new_erased, zero_erased, Field, GoHash, Iface, Kind, Method, Ops, PtrTo, Type, Val};
use crate::map::Map;
use crate::mem::{Ptr, UPtr, Zero};
use crate::num::{GoInt, C128, C64};
use crate::slice::Slice;
use crate::string::GoString;

// ---- Types at run time (translation_rules.md 4.6).

/// A Go type the runtime can describe: what an interface value holding
/// one carries.
pub trait GoType: Copy + Send + Sync + 'static {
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

impl<T: GoType + Zero> GoType for Variadic<T> {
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
        Parts::Map(K::go_type, V::go_type, Ops::Map { len: map_len::<K, V>, entries: map_entries::<K, V>, index: map_index::<K, V>, clone: map_clone::<K, V>, make: |n| crate::mem::boxed(Map::<K, V>::make(n)), set: map_set::<K, V>, clear: map_clear::<K, V>, begin_range: map_begin_range::<K, V>, slot: map_slot::<K, V>, end_range: map_end_range::<K, V> })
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
    /// A method entry: `f` is the method's wrapper, a fn pointer whose
    /// first parameter is the receiver as `&Val`.
    pub fn new<F: MethodFn>(name: &'static str, f: F) -> Method {
        Method { name, f: Box::leak(Box::new(f)), typ: F::func_type, bind: bind_erased::<F>, expr: None }
    }

    /// A method entry whose wrapper has more parameters or results than
    /// function types go to (MethodFn's twelve): interfaces call it, and
    /// reflect's method values and expressions of it panic.
    pub fn opaque<F: Copy + Any + Send + Sync>(name: &'static str, f: F) -> Method {
        fn no_type() -> &'static Type {
            crate::panic::go_panic(Iface::new(GoString::from_str("go2rust: reflect of a method with more than twelve parameters or results is not supported")))
        }
        fn no_bind(_: &'static (dyn Any + Send + Sync), _: Gc<Val>) -> Gc<Val> {
            no_type();
            unreachable!()
        }
        Method { name, f: Box::leak(Box::new(f)), typ: no_type, bind: no_bind, expr: None }
    }

    /// A method entry of the receiver type Rv, with its method
    /// expression for reflect's Type.Method.
    pub fn of<Rv: GoType, F: MethodFn>(name: &'static str, f: F) -> Method {
        Method { name, f: Box::leak(Box::new(f)), typ: F::func_type, bind: bind_erased::<F>, expr: Some((F::expr_type::<Rv>, expr_erased::<Rv, F>)) }
    }
}

/// A method's wrapper, `fn(&Val, A…) -> R`, as reflect sees the method:
/// the function type of its method values, `func(A…) R`, and the method
/// value of one receiver, a function of that type.
pub trait MethodFn: Copy + Send + Sync + 'static {
    fn func_type() -> &'static Type;
    fn bind(self, recv: Gc<Val>) -> Gc<Val>;
    /// The method expression's function type, func(Rv, A…) R, for a
    /// receiver of type Rv.
    fn expr_type<Rv: GoType>() -> &'static Type;
    /// The method expression: a function of that type that calls the
    /// method on its first argument.
    fn expr<Rv: GoType>(self) -> Gc<Val>;
}

/// MethodFn::expr for a Method's wrapper, kept as Any.
pub fn expr_erased<Rv: GoType, F: MethodFn>(f: &'static (dyn Any + Send + Sync)) -> Gc<Val> {
    f.downcast_ref::<F>().expect("go2rust: a method wrapper of another type").expr::<Rv>()
}

/// MethodFn::bind for a Method's wrapper, kept as Any.
pub fn bind_erased<F: MethodFn>(f: &'static (dyn Any + Send + Sync), recv: Gc<Val>) -> Gc<Val> {
    f.downcast_ref::<F>().expect("go2rust: a method wrapper of another type").bind(recv)
}

macro_rules! method_fns {
    ($($p:ident),*) => {
        method_fns!(@impl [$($p),*] R; R);
        method_fns!(@impl [$($p),*] R1, R2; (R1, R2));
        method_fns!(@impl [$($p),*] R1, R2, R3; (R1, R2, R3));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4; (R1, R2, R3, R4));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5; (R1, R2, R3, R4, R5));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6; (R1, R2, R3, R4, R5, R6));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7; (R1, R2, R3, R4, R5, R6, R7));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7, R8; (R1, R2, R3, R4, R5, R6, R7, R8));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7, R8, R9; (R1, R2, R3, R4, R5, R6, R7, R8, R9));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7, R8, R9, R10; (R1, R2, R3, R4, R5, R6, R7, R8, R9, R10));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11; (R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11));
        method_fns!(@impl [$($p),*] R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12; (R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12));
    };
    // One result type (`()` for none), or a tuple of several.
    (@impl [$($p:ident),*] $($r:ident),*; $res:ty) => {
        #[allow(non_snake_case)]
        impl<$($p: GoType,)* $($r: GoType),*> MethodFn for fn(&Val $(, $p)*) -> $res {
            fn func_type() -> &'static Type {
                <crate::func::Func<dyn Fn($($p),*) -> $res + Send + Sync> as GoType>::go_type()
            }
            fn bind(self, recv: Gc<Val>) -> Gc<Val> {
                crate::mem::boxed(crate::func::Func::<dyn Fn($($p),*) -> $res + Send + Sync>::method(move |$($p: $p),*| -> $res { self(&*recv $(, $p)*) }))
            }
            fn expr_type<Rv: GoType>() -> &'static Type {
                <crate::func::Func<dyn Fn(Rv $(, $p)*) -> $res + Send + Sync> as GoType>::go_type()
            }
            fn expr<Rv: GoType>(self) -> Gc<Val> {
                crate::mem::boxed(crate::func::Func::<dyn Fn(Rv $(, $p)*) -> $res + Send + Sync>::method(move |rv: Rv $(, $p: $p)*| -> $res { self(&rv $(, $p)*) }))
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
    pub fn new<F: GoType>(name: &'static str, offset: usize, exported: bool, embedded: bool, tag: &'static str) -> Field {
        Field { name, typ: F::go_type, offset, embedded, exported, tag }
    }
}

/// Every descriptor made so far, by its Rust type: one per type, shared
/// by all threads.
static DESCRIBED: Mutex<Option<HashMap<TypeId, &'static Type>>> = Mutex::new(None);

thread_local! {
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

fn sorted(mut ms: Vec<Method>) -> (&'static [Method], &'static [&'static str]) {
    ms.sort_by(|a, b| a.name.cmp(b.name));
    let names: Vec<&'static str> = ms.iter().map(|m| m.name).collect();
    (leak(ms), leak(names))
}

/// Go's Type.Name(): a defined type's name without its package
/// ("Pair[int,main.T]" for main.Pair[int,main.T]); "" for a type
/// literal, which has no package.
fn type_name(name: &'static str, pkg_path: &str) -> &'static str {
    if pkg_path.is_empty() {
        return "";
    }
    let head = name.find('[').unwrap_or(name.len());
    match name[..head].rfind('.') {
        Some(i) => &name[i + 1..],
        None => name,
    }
}

/// `*T` and `new(T)` for T's descriptor.
fn ptr_of<T: GoType + Zero>() -> Option<PtrTo> {
    Some(PtrTo { typ: <Ptr<T> as GoType>::go_type, new: new_erased::<T> })
}

/// The descriptor of `**T`, the pointer type of `*T`'s descriptor. It
/// has no pointer type of its own, unlike every other descriptor: each
/// would need the next, without end.
fn ptr_ptr<T: GoType + Zero>() -> &'static Type {
    let id = TypeId::of::<Ptr<Ptr<T>>>();
    if let Some(t) = cached(id) {
        return t;
    }
    let e = <Ptr<T> as GoType>::go_type();
    let t = build::<Ptr<Ptr<T>>>(format!("*{}", e.name), "", Kind::Pointer, 8, Vec::new(), Parts::Elem(<Ptr<T> as GoType>::go_type), Some(eq_erased::<Ptr<Ptr<T>>>), Some(hash_erased::<Ptr<Ptr<T>>>), None);
    cache(id, t)
}

/// The size a generic struct or array type's descriptor is given: its
/// type arguments decide its Go size, which its parts give.
pub const SIZE_FROM_PARTS: usize = usize::MAX;

fn build<T: GoType + Zero>(name: String, pkg_path: &'static str, kind: Kind, size: usize, methods: Vec<Method>, parts: Parts, eq: Option<fn(&Val, &Val) -> bool>, hash: Option<fn(&Val) -> u64>, ptr: Option<PtrTo>) -> Type {
    let name: &'static str = Box::leak(name.into_boxed_str());
    let named = type_name(name, pkg_path);
    let (methods, mnames) = sorted(methods);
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
    let size = match (size, kind) {
        (SIZE_FROM_PARTS, Kind::Struct) => go_struct_size(fields),
        (SIZE_FROM_PARTS, Kind::Array) => len * (elem.expect("array descriptor without element"))().size,
        _ => size,
    };
    Type {
        name,
        named,
        pkg_path,
        kind,
        size,
        methods,
        mnames,
        eq,
        hash,
        zero: zero_erased::<T>,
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
        rsize: std::mem::size_of::<T>(),
        copy: copy_erased::<T>,
        boxv: box_erased::<T>,
        as_val: crate::iface::as_val_erased::<T>,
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
    cache(id, build::<T>(name.type_name(), pkg_path, kind, size, methods(), parts, None, None, ptr_of::<T>()))
}

/// The descriptor of a named type Go can compare.
pub fn describe_comparable<T: GoType + Zero + PartialEq + GoHash>(name: impl TypeName, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    cache(id, build::<T>(name.type_name(), pkg_path, kind, size, methods(), parts, Some(eq_erased::<T>), Some(hash_erased::<T>), ptr_of::<T>()))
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
    type Eq = Option<fn(&Val, &Val) -> bool>;
    type Hash = Option<fn(&Val) -> u64>;
    let (eq, hash): (Eq, Hash) = match &parts {
        Parts::Struct(fields) if fields().iter().all(|f| (f.typ)().eq.is_some()) => (Some(eq_fields::<T>), Some(hash_fields::<T>)),
        Parts::Array(elem, _, _) if elem().eq.is_some() => (Some(eq_elems::<T>), Some(hash_elems::<T>)),
        _ => (None, None),
    };
    cache(id, build::<T>(name.type_name(), pkg_path, kind, size, methods(), parts, eq, hash, ptr_of::<T>()))
}

/// The elements of a value of an array type, as its element type boxes
/// them.
fn elems<T: GoType>(a: &Val) -> Option<Vec<Gc<Val>>> {
    let x = a.downcast_ref::<T>()?;
    let t = T::go_type();
    let e = (t.elem?)();
    let stride = std::mem::size_of::<T>() / t.len.max(1);
    let p = x as *const T as *const u8;
    // SAFETY: the array holds t.len elements, stride bytes apart.
    Some((0..t.len).map(|i| unsafe { (e.boxv)(p.add(i * stride)) }).collect())
}

/// == of two values of an array type, element by element.
fn eq_elems<T: GoType>(a: &Val, b: &Val) -> bool {
    let (Some(xs), Some(ys)) = (elems::<T>(a), elems::<T>(b)) else { return false };
    let eq = (T::go_type().elem.expect("an array's element"))().eq.expect("an element of a comparable array");
    xs.iter().zip(ys.iter()).all(|(x, y)| eq(&**x, &**y))
}

/// The hash of a value of an array type, from its elements'.
fn hash_elems<T: GoType>(a: &Val) -> u64 {
    use std::hash::Hasher;
    let Some(xs) = elems::<T>(a) else { return 0 };
    let hash = (T::go_type().elem.expect("an array's element"))().hash.expect("an element of a hashable array");
    let mut h = crate::map::FastHasher::new();
    for x in &xs {
        h.write_u64(hash(&**x));
    }
    h.finish()
}

/// The descriptor of an unnamed struct type, which is generic over its
/// fields' types: its name, as %T prints it, and Go's size come from the
/// instance's fields, and == and hashing go field by field (blank ones
/// left out), when every field's type has them. `methods` are those
/// promoted from its embedded fields.
pub fn describe_struct<T: GoType + Zero>(name: impl TypeName, methods: fn() -> Vec<Method>, fields: fn() -> Vec<Field>) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    let fs = fields();
    let comparable = fs.iter().all(|f| (f.typ)().eq.is_some());
    let (eq, hash): (Option<fn(&Val, &Val) -> bool>, Option<fn(&Val) -> u64>) = if comparable { (Some(eq_fields::<T>), Some(hash_fields::<T>)) } else { (None, None) };
    let size = go_struct_size(&fs);
    cache(id, build::<T>(name.type_name(), "", Kind::Struct, size, methods(), Parts::Struct(fields), eq, hash, ptr_of::<T>()))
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
        last = ft.size;
        off += ft.size;
    }
    if off > 0 && last == 0 {
        off += 1;
    }
    (off + align - 1) / align * align
}

/// == of two values of an unnamed struct type, field by field.
fn eq_fields<T: GoType>(a: &Val, b: &Val) -> bool {
    let (Some(x), Some(y)) = (a.downcast_ref::<T>(), b.downcast_ref::<T>()) else { return false };
    let (px, py) = (x as *const T as *const u8, y as *const T as *const u8);
    T::go_type().fields.iter().filter(|f| f.name != "_").all(|f| {
        let ft = (f.typ)();
        let (fx, fy) = unsafe { ((ft.boxv)(px.add(f.offset)), (ft.boxv)(py.add(f.offset))) };
        (ft.eq.expect("a field of a comparable struct"))(&*fx, &*fy)
    })
}

/// The hash of a value of an unnamed struct type, from its fields'.
fn hash_fields<T: GoType>(a: &Val) -> u64 {
    use std::hash::Hasher;
    let Some(x) = a.downcast_ref::<T>() else { return 0 };
    let px = x as *const T as *const u8;
    let mut h = crate::map::FastHasher::new();
    for f in T::go_type().fields.iter().filter(|f| f.name != "_") {
        let ft = (f.typ)();
        let fx = unsafe { (ft.boxv)(px.add(f.offset)) };
        h.write_u64((ft.hash.expect("a field of a hashable struct"))(&*fx));
    }
    h.finish()
}

/// The descriptor of a named interface type: Go compares and hashes its
/// values by their dynamic values. `imethods` are the interface's method
/// keys, sorted.
pub fn describe_interface<T: GoType + Zero + PartialEq + GoHash + GoInterface>(name: impl TypeName, pkg_path: &'static str, imethods: &'static [&'static str], itypes: fn() -> Vec<fn() -> &'static Type>) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    let mut t = build::<T>(name.type_name(), pkg_path, Kind::Interface, 16, Vec::new(), Parts::None, Some(eq_erased::<T>), Some(hash_erased::<T>), ptr_of::<T>());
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
basic_go_type!(bool => BOOL, i8 => INT8, i16 => INT16, i32 => INT32, isize => INT, i64 => INT64, u8 => UINT8, u16 => UINT16, u32 => UINT32, usize => UINT, u64 => UINT64, f32 => FLOAT32, f64 => FLOAT64, C64 => COMPLEX64, C128 => COMPLEX128, GoString => STRING, UPtr => UNSAFE_POINTER);

impl<T: GoType + Zero> GoType for Ptr<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let e = T::go_type();
        let t = build::<Self>(format!("*{}", e.name), "", Kind::Pointer, 8, T::ptr_methods(), Parts::Elem(T::go_type), Some(eq_erased::<Self>), Some(hash_erased::<Self>), Some(PtrTo { typ: ptr_ptr::<T>, new: new_erased::<Self> }));
        cache(id, t)
    }
}

impl<T: GoType + Zero> GoType for Slice<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>(format!("[]{}", T::go_type().name), "", Kind::Slice, 24, Vec::new(), Parts::slice::<T>(), None, None, ptr_of::<Self>());
        cache(id, t)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero> GoType for Map<K, V> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>(format!("map[{}]{}", K::go_type().name, V::go_type().name), "", Kind::Map, 8, Vec::new(), Parts::map::<K, V>(), None, None, ptr_of::<Self>());
        cache(id, t)
    }
}

impl<T: GoType + Zero, const N: usize> GoType for [T; N] {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let e = T::go_type();
        let eq = e.eq.map(|_| array_eq::<T, N> as fn(&Val, &Val) -> bool);
        let hash = e.hash.map(|_| array_hash::<T, N> as fn(&Val) -> u64);
        let t = build::<Self>(format!("[{}]{}", N, e.name), "", Kind::Array, N * e.size, Vec::new(), Parts::array::<T, N>(), eq, hash, ptr_of::<Self>());
        cache(id, t)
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

unsafe fn map_begin_range<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) -> std::ops::Range<usize> {
    (*(p as *const Map<K, V>)).begin_range()
}

unsafe fn map_end_range<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8) {
    (*(p as *const Map<K, V>)).end_range()
}

unsafe fn map_slot<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero>(p: *const u8, i: usize, key: *mut u8, elem: *mut u8) -> bool {
    let Some((k, v)) = (*(p as *const Map<K, V>)).slot(i) else { return false };
    *(key as *mut K) = k;
    *(elem as *mut V) = v;
    true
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

/// The hash of an array, of its elements' hashes through the element's
/// descriptor: an array of a hashable type is a map key.
fn array_hash<T: GoType, const N: usize>(a: &Val) -> u64 {
    use std::hash::Hasher;
    let mut h = crate::map::FastHasher::new();
    if let Some(x) = a.downcast_ref::<[T; N]>() {
        let hash = T::go_type().hash.expect("array of unhashable elements");
        for p in x.iter() {
            h.write_u64(hash(&p.clone() as &Val));
        }
    }
    h.finish()
}

/// == of arrays, element by element through the element's descriptor.
fn array_eq<T: GoType, const N: usize>(a: &Val, b: &Val) -> bool {
    let (Some(x), Some(y)) = (a.downcast_ref::<[T; N]>(), b.downcast_ref::<[T; N]>()) else { return false };
    let eq = T::go_type().eq.expect("array of uncomparable elements");
    x.iter().zip(y.iter()).all(|(p, q)| eq(&p.clone() as &Val, &q.clone() as &Val))
}

impl<T: GoType + Zero + Clone + Send + 'static, const D: u8> GoType for Chan<T, D> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let dir = match D {
            crate::chan::RECV => "<-chan ",
            crate::chan::SEND => "chan<- ",
            _ => "chan ",
        };
        let t = build::<Self>(format!("{dir}{}", T::go_type().name), "", Kind::Chan, 8, Vec::new(), Parts::chan_of::<T>(D), Some(eq_erased::<Self>), Some(hash_erased::<Self>), ptr_of::<Self>());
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
    let id = TypeId::of::<crate::func::Func<F>>();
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
    let mut t = build::<crate::func::Func<F>>(name, "", Kind::Func, 8, Vec::new(), Parts::None, None, None, ptr_of::<crate::func::Func<F>>());
    t.params = leak(params);
    t.results = leak(results);
    t.variadic = variadic;
    t.ops = ops;
    cache(id, t)
}

/// A function's single result in interfaces: none for `()`.
fn result_ifaces<R: GoType>(r: R) -> Vec<Iface> {
    if TypeId::of::<R>() == TypeId::of::<()>() {
        Vec::new()
    } else {
        vec![Iface::new(r)]
    }
}

/// A function's single result from interfaces, as MakeFunc's function
/// returned them.
fn result_from<R: GoType>(out: Vec<Iface>) -> R {
    if TypeId::of::<R>() == TypeId::of::<()>() {
        return Iface::new(()).assert::<R>();
    }
    R::from_arg(out.into_iter().next().expect("reflect: wrong return count from function created by MakeFunc"))
}

/// A single result's descriptor; `()` is no result. (So `func() struct{}`
/// is described as `func()`: the one Go result type that is `()`.)
fn result_types<R: GoType>() -> Vec<&'static Type> {
    if TypeId::of::<R>() == TypeId::of::<()>() {
        Vec::new()
    } else {
        vec![R::go_type()]
    }
}

macro_rules! func_go_types {
    ($($p:ident),*) => {
        #[allow(non_snake_case, unused_mut, unused_variables)]
        impl<$($p: GoType,)* R: GoType> GoType for crate::func::Func<dyn Fn($($p),*) -> R + Send + Sync> {
            fn go_type() -> &'static Type {
                type F<$($p,)* R> = dyn Fn($($p),*) -> R + Send + Sync;
                let ops = Ops::Func {
                    call: |f, args| {
                        // SAFETY: the caller's word is a function value of this type.
                        let f = unsafe { &*(f as *const crate::func::Func<F<$($p,)* R>>) };
                        let mut it = args.into_iter();
                        result_ifaces::<R>((f.get())($(<$p as GoType>::from_arg(it.next().expect("reflect: too few arguments"))),*))
                    },
                    make: |imp, frame| crate::mem::boxed(crate::func::Func::<F<$($p,)* R>>::framed(frame, move |$($p: $p),*| -> R { result_from::<R>(imp(vec![$($p.to_arg()),*])) })),
                };
                let variadic = [false $(, <$p as GoType>::VARIADIC)*].last().copied().unwrap_or(false);
                func_type::<F<$($p,)* R>>(vec![$($p::go_type()),*], variadic, result_types::<R>(), ops)
            }
        }
        func_go_types!(@results [$($p),*] R1 R2);
        func_go_types!(@results [$($p),*] R1 R2 R3);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7 R8);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7 R8 R9);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7 R8 R9 R10);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7 R8 R9 R10 R11);
        func_go_types!(@results [$($p),*] R1 R2 R3 R4 R5 R6 R7 R8 R9 R10 R11 R12);
    };
    (@results [$($p:ident),*] $($r:ident)*) => {
        #[allow(non_snake_case, unused_mut, unused_variables)]
        impl<$($p: GoType,)* $($r: GoType),*> GoType for crate::func::Func<dyn Fn($($p),*) -> ($($r),*) + Send + Sync> {
            fn go_type() -> &'static Type {
                type F<$($p,)* $($r),*> = dyn Fn($($p),*) -> ($($r),*) + Send + Sync;
                let ops = Ops::Func {
                    call: |f, args| {
                        // SAFETY: the caller's word is a function value of this type.
                        let f = unsafe { &*(f as *const crate::func::Func<F<$($p,)* $($r),*>>) };
                        let mut it = args.into_iter();
                        let ($($r),*) = (f.get())($(<$p as GoType>::from_arg(it.next().expect("reflect: too few arguments"))),*);
                        vec![$(Iface::new($r)),*]
                    },
                    make: |imp, frame| crate::mem::boxed(crate::func::Func::<F<$($p,)* $($r),*>>::framed(frame, move |$($p: $p),*| -> ($($r),*) {
                        let mut out = imp(vec![$($p.to_arg()),*]).into_iter();
                        ($(<$r as GoType>::from_arg(out.next().expect("reflect: wrong return count from function created by MakeFunc"))),*)
                    })),
                };
                let variadic = [false $(, <$p as GoType>::VARIADIC)*].last().copied().unwrap_or(false);
                func_type::<F<$($p,)* $($r),*>>(vec![$($p::go_type()),*], variadic, vec![$($r::go_type()),*], ops)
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
        let t = build::<Self>("interface {}".to_string(), "", Kind::Interface, 16, Vec::new(), Parts::None, Some(eq_erased::<Self>), Some(hash_erased::<Self>), ptr_of::<Self>());
        cache(id, t)
    }
}

// ---- Interface values (4.6).

/// An interface type's Rust type: Iface, or a transparent newtype of
/// Iface or of NonEmpty (go_interface!), which says which.
pub trait GoInterface {
    /// Whether its values hold an itab (NonEmpty).
    const ITAB: bool;
}

impl GoInterface for Iface {
    const ITAB: bool = false;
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

impl Iface {
    /// A concrete value boxed into an interface.
    pub fn new<T: GoType>(v: T) -> Iface {
        let t = T::go_type();
        // An interface value converted to an interface keeps its dynamic
        // type: generic code boxes a T that may be an interface. Every
        // interface type is Iface or a transparent newtype of it
        // (go_interface!).
        if t.kind == Kind::Interface {
            return to_any(v);
        }
        let i = Iface::with_type(t, v);
        if t.kind == Kind::Func && !i.w.is_null() {
            // A function value Go code may ask the code of (Value.Pointer,
            // %p) and pass to runtime.FuncForPC, which looks it up.
            // SAFETY: a function value is direct: the word is its object,
            // which starts with its code word.
            crate::func::note_code(unsafe { *(i.w as *const usize) });
        }
        i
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
        match self.downcast::<T>() {
            Some(v) => v,
            None => crate::panic::type_assertion_to("interface {}", self.ty(), T::go_type()),
        }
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

    /// `x.(I)` for an interface I that needs these methods.
    pub fn assert_iface(&self, needs: impl crate::iface::Needs, to: &str) -> Iface {
        if self.implements(needs) {
            return self.clone();
        }
        let missing = self.t.and_then(|t| needs.missing(t));
        crate::panic::type_assertion(if self.t.is_none() { "interface" } else { "interface {}" }, self.ty(), to, missing.as_deref())
    }

    /// `v, ok := x.(I)`.
    pub fn assert_iface_ok(&self, needs: impl crate::iface::Needs) -> (Iface, bool) {
        if self.implements(needs) {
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

    pub fn implements(&self, needs: impl crate::iface::Needs) -> bool {
        self.to_any().implements(needs)
    }

    pub fn assert_iface(&self, needs: impl crate::iface::Needs, to: &str) -> Iface {
        self.to_any().assert_iface(needs, to)
    }

    pub fn assert_iface_ok(&self, needs: impl crate::iface::Needs) -> (Iface, bool) {
        self.to_any().assert_iface_ok(needs)
    }

    pub fn assert_iface_named(&self, needs: impl crate::iface::Needs, from: &str, to: &str) -> Iface {
        self.to_any().assert_iface_named(needs, from, to)
    }

    pub fn get<T: Clone + 'static>(&self, t: &'static Type) -> Option<T> {
        self.to_any().get::<T>(t)
    }

    pub fn assert_type<T: Clone + 'static>(&self, t: &'static Type, iface_name: &str) -> T {
        self.to_any().assert_type::<T>(t, iface_name)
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
            fn div(self, b: Self) -> Self { GoInt::go_div(self, b) }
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
    ($($t:ty),*) => { $(impl ShiftCount for $t { fn count(self) -> u64 { crate::num::shift_count(self as i64) } })* };
}
macro_rules! shift_unsigned {
    ($($t:ty),*) => { $(impl ShiftCount for $t { fn count(self) -> u64 { self as u64 } })* };
}
shift_signed!(i8, i16, i32, i64, isize);
shift_unsigned!(u8, u16, u32, u64, usize);

pub fn go_shl<T: GoInt, S: ShiftCount>(x: T, s: S) -> T {
    x.go_shl(s.count())
}

pub fn go_shr<T: GoInt, S: ShiftCount>(x: T, s: S) -> T {
    x.go_shr(s.count())
}

/// A float converted to an integer as Go on amd64 converts it: truncated,
/// with a value out of range giving the integer type's minimum.
pub trait FloatToInt<I> {
    fn to_int(self) -> I;
}
/// Go on amd64 truncates toward zero into a 64-bit register, giving the
/// minimum int64 for a value out of its range, then keeps the low bits.
fn to_i64(f: f64) -> i64 {
    let t = f.trunc();
    if t.is_nan() || t < -9223372036854775808.0 || t >= 9223372036854775808.0 {
        i64::MIN
    } else {
        t as i64
    }
}
macro_rules! float_to_int {
    ($f:ty => $($i:ty),*) => {
        $(impl FloatToInt<$i> for $f {
            fn to_int(self) -> $i {
                to_i64(self as f64) as $i
            }
        })*
    };
}
float_to_int!(f64 => i8, i16, i32, i64, isize, u8, u16, u32);
float_to_int!(f32 => i8, i16, i32, i64, isize, u8, u16, u32);
impl FloatToInt<u64> for f64 {
    fn to_int(self) -> u64 {
        if self < 9223372036854775808.0 {
            to_i64(self) as u64
        } else {
            (to_i64(self - 9223372036854775808.0) as u64) ^ 0x8000_0000_0000_0000
        }
    }
}
impl FloatToInt<u64> for f32 {
    fn to_int(self) -> u64 {
        (self as f64).to_int()
    }
}
impl FloatToInt<usize> for f64 {
    fn to_int(self) -> usize {
        FloatToInt::<u64>::to_int(self) as usize
    }
}
impl FloatToInt<usize> for f32 {
    fn to_int(self) -> usize {
        FloatToInt::<u64>::to_int(self as f64) as usize
    }
}

pub fn go_float_to_int<F: FloatToInt<I>, I>(v: F) -> I {
    v.to_int()
}

/// Go's min and max: a NaN wins, and -0 is less than +0.
pub trait GoMinMax: PartialOrd + Clone {
    fn is_nan_(&self) -> bool {
        false
    }
    /// Negative zero, which min and max order below positive zero.
    fn is_neg_zero_(&self) -> bool {
        false
    }
}
impl GoMinMax for GoString {}
macro_rules! minmax_int {
    ($($t:ty),*) => { $(impl GoMinMax for $t {})* };
}
minmax_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
impl GoMinMax for f64 {
    fn is_nan_(&self) -> bool {
        self.is_nan()
    }
    fn is_neg_zero_(&self) -> bool {
        *self == 0.0 && self.is_sign_negative()
    }
}
impl GoMinMax for f32 {
    fn is_nan_(&self) -> bool {
        self.is_nan()
    }
    fn is_neg_zero_(&self) -> bool {
        *self == 0.0 && self.is_sign_negative()
    }
}

pub fn go_min<T: GoMinMax>(a: T, b: T) -> T {
    if a.is_nan_() {
        return a;
    }
    if b.is_nan_() {
        return b;
    }
    if b < a || (b == a && b.is_neg_zero_()) {
        b
    } else {
        a
    }
}

pub fn go_max<T: GoMinMax>(a: T, b: T) -> T {
    if a.is_nan_() {
        return a;
    }
    if b.is_nan_() {
        return b;
    }
    if b > a || (b == a && a.is_neg_zero_()) {
        b
    } else {
        a
    }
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

pub fn go_index(i: isize, len: usize) -> usize {
    if i < 0 || i as usize >= len {
        crate::panic::index_out_of_range(i, len as isize)
    }
    i as usize
}

// ---- defer, panic, recover (3.12) and go (3.13).

/// Runs a function body that defers calls: the deferred calls run when
/// the body returns, or while a panic unwinds through it, last first. A
/// recovered panic ends here, and the function returns normally.
pub fn defer_scope(body: impl FnOnce(&mut crate::panic::Defers)) {
    let mut d: crate::panic::Defers = Vec::new();
    let r = crate::panic::catch(|| body(&mut d));
    match r {
        Ok(()) => crate::panic::run_defers(&mut d),
        Err(p) => {
            crate::panic::run_defers_panicking(&mut d, p);
        }
    }
}

/// The builtin print and println: to standard error.
pub fn go_print(args: &[&dyn crate::print::Printable], ln: bool) {
    crate::print::print(args, ln)
}

/// Runs a program: Go's main on a thread with a large stack, then exit.
pub use crate::run_main;

// ---- Pointers (2).

impl<T> Ptr<T> {
    /// A pointer to part of the value this one points to.
    pub fn project<U>(&self, f: impl FnOnce(&mut T) -> &mut U) -> Ptr<U> {
        self.field(|p| unsafe { f(&mut *p) as *mut U })
    }
}

// ---- Slices (4.3, 4.10).

impl<T: Clone + Zero + 'static> From<Vec<T>> for Slice<T> {
    fn from(v: Vec<T>) -> Self {
        Slice::from_vec(v)
    }
}

impl<T> Slice<T> {
    pub fn nil() -> Self {
        Zero::zero()
    }

    /// A pointer to element i, bounds-checked.
    pub fn elem_ptr(&self, i: isize) -> Ptr<T> {
        self.index_addr(i)
    }
}

impl<T: GoValue> Slice<T> {
    /// append(s, vs...), growing as Go's runtime grows a slice.
    pub fn append(&self, vs: &[T]) -> Slice<T> {
        let t = T::go_type();
        Slice::append_vals(self, vs, t.size, !has_pointers(t))
    }

    pub fn append_slice(&self, more: &Slice<T>) -> Slice<T> {
        let t = T::go_type();
        Slice::append_more(self, more, t.size, !has_pointers(t))
    }
}

impl Slice<u8> {
    /// append(b, s...) of a string's bytes.
    pub fn append_str(&self, s: GoString) -> Slice<u8> {
        Slice::append_vals(self, s.as_bytes(), 1, true)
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

impl<T: Clone> Slice<T> {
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

impl<K: GoHash + PartialEq + Clone + Zero, V: Clone + Zero> Map<K, V> {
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
    ($name:ident { $($f:ident),* } $(compare { $($c:ident : $ct:ty),* })?) => {
        $crate::go_struct!(@zero $name [] { $($f),* });
        $($crate::go_struct!(@compare $name [] { $($c : $ct),* });)?
    };
    (@zero $name:ident [$($tp:ident),*] { $($f:ident),* }) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $name { $($f: $crate::mem::Zero::zero()),* }
            }
            const NO_POINTERS: bool = true $(&& $crate::mem::no_pointers_in(|s: &Self| &s.$f))*;
        }
    };
    // == and hashing go by the compared fields' types, not by bounds on
    // the type parameters: a struct of a *T and an int compares whatever
    // T is.
    (@compare $name:ident [$($tp:ident),*] { $($c:ident : $ct:ty),* }) => {
        impl<$($tp: $crate::go::GoValue),*> PartialEq for $name<$($tp),*>
        where
            $($ct: PartialEq),*
        {
            fn eq(&self, __o: &Self) -> bool {
                true $(&& self.$c == __o.$c)*
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::iface::GoHash for $name<$($tp),*>
        where
            $($ct: $crate::iface::GoHash),*
        {
            fn go_hash(&self, __h: &mut dyn std::hash::Hasher) {
                $($crate::iface::GoHash::go_hash(&self.$c, __h);)*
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
                $name($crate::mem::Zero::zero() $(, $marker)?)
            }
            const NO_POINTERS: bool = <$u as $crate::mem::Zero>::NO_POINTERS;
        }
        impl<$($tp),*> $crate::go::GoUnder for $name<$($tp),*> {
            type Under = $u;
            fn under(self) -> $u {
                self.0
            }
            fn wrap(__u: $u) -> Self {
                $name(__u $(, $marker)?)
            }
            fn under_mut(&mut self) -> &mut $u {
                &mut self.0
            }
        }
    };
    (@number $name:ident [$($tp:ident),*] $u:ty) => {
        impl $crate::go::GoNum for $name {
            const IS_FLOAT: bool = <$u as $crate::go::GoNum>::IS_FLOAT;
            const IS_SIGNED: bool = <$u as $crate::go::GoNum>::IS_SIGNED;
            const IS_COMPLEX: bool = <$u as $crate::go::GoNum>::IS_COMPLEX;
            fn to_i64(self) -> i64 { self.0.to_i64() }
            fn to_u64(self) -> u64 { self.0.to_u64() }
            fn to_f64(self) -> f64 { self.0.to_f64() }
            fn from_i64(__v: i64) -> Self { $name(<$u as $crate::go::GoNum>::from_i64(__v)) }
            fn from_u64(__v: u64) -> Self { $name(<$u as $crate::go::GoNum>::from_u64(__v)) }
            fn from_f64(__v: f64) -> Self { $name(<$u as $crate::go::GoNum>::from_f64(__v)) }
            fn to_c128(self) -> $crate::num::C128 { self.0.to_c128() }
            fn from_c128(__v: $crate::num::C128) -> Self { $name(<$u as $crate::go::GoNum>::from_c128(__v)) }
        }
        impl $crate::go::GoArith for $name {
            fn div(self, __b: Self) -> Self { $name($crate::go::GoArith::div(self.0, __b.0)) }
            fn rem(self, __b: Self) -> Self { $name($crate::go::GoArith::rem(self.0, __b.0)) }
        }
        impl std::ops::Add for $name { type Output = Self; fn add(self, __b: Self) -> Self { $name(self.0 + __b.0) } }
        impl std::ops::Sub for $name { type Output = Self; fn sub(self, __b: Self) -> Self { $name(self.0 - __b.0) } }
        impl std::ops::Mul for $name { type Output = Self; fn mul(self, __b: Self) -> Self { $name(self.0 * __b.0) } }
        impl $crate::go::GoNeg for $name { fn go_neg(self) -> Self { $name($crate::go::go_neg(self.0)) } }
    };
    (@integer $name:ident [$($tp:ident),*] $u:ty) => {
        impl $crate::num::GoInt for $name {
            fn go_div(self, __b: Self) -> Self { $name(self.0.go_div(__b.0)) }
            fn go_rem(self, __b: Self) -> Self { $name(self.0.go_rem(__b.0)) }
            fn go_shl(self, __s: u64) -> Self { $name(self.0.go_shl(__s)) }
            fn go_shr(self, __s: u64) -> Self { $name(self.0.go_shr(__s)) }
        }
        impl std::ops::BitAnd for $name { type Output = Self; fn bitand(self, __b: Self) -> Self { $name(self.0 & __b.0) } }
        impl std::ops::BitOr for $name { type Output = Self; fn bitor(self, __b: Self) -> Self { $name(self.0 | __b.0) } }
        impl std::ops::BitXor for $name { type Output = Self; fn bitxor(self, __b: Self) -> Self { $name(self.0 ^ __b.0) } }
        impl std::ops::Not for $name { type Output = Self; fn not(self) -> Self { $name(!self.0) } }
    };
    // == and hashing go by the underlying type, not by bounds on the type
    // parameters: `type ID[T any] int` compares whatever T is.
    (@compare $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> PartialEq for $name<$($tp),*>
        where
            $u: PartialEq,
        {
            fn eq(&self, __o: &Self) -> bool {
                self.0 == __o.0
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::iface::GoHash for $name<$($tp),*>
        where
            $u: $crate::iface::GoHash,
        {
            fn go_hash(&self, __h: &mut dyn std::hash::Hasher) {
                $crate::iface::GoHash::go_hash(&self.0, __h)
            }
        }
    };
    // A slice, an array or a pointer to an array, which generic code over
    // a union of them indexes.
    (@seq $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> std::ops::Index<$crate::At> for $name<$($tp),*> {
            type Output = <$u as $crate::GoSeq>::Elem;
            fn index(&self, __i: $crate::At) -> &Self::Output {
                &self.0[__i]
            }
        }
        impl<$($tp: $crate::go::GoValue),*> std::ops::IndexMut<$crate::At> for $name<$($tp),*> {
            fn index_mut(&mut self, __i: $crate::At) -> &mut Self::Output {
                &mut self.0[__i]
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::GoSeq for $name<$($tp),*> {
            type Elem = <$u as $crate::GoSeq>::Elem;
            fn len(&self) -> isize {
                $crate::GoSeq::len(&self.0)
            }
        }
    };
    (@order $name:ident [$($tp:ident),*] $u:ty) => {
        impl<$($tp: $crate::go::GoValue),*> PartialOrd for $name<$($tp),*>
        where
            $u: PartialOrd,
        {
            fn partial_cmp(&self, __o: &Self) -> Option<std::cmp::Ordering> {
                self.0.partial_cmp(&__o.0)
            }
        }
        impl<$($tp: $crate::go::GoValue),*> $crate::go::GoMinMax for $name<$($tp),*>
        where
            $u: $crate::go::GoMinMax,
        {
            fn is_nan_(&self) -> bool { $crate::go::GoMinMax::is_nan_(&self.0) }
            fn is_neg_zero_(&self) -> bool { $crate::go::GoMinMax::is_neg_zero_(&self.0) }
        }
    };
}

/// Everything translated code names unqualified.
pub mod prelude {
    pub use super::{
        defer_scope, go_convert, go_div, go_float_to_int, go_index, go_max, go_min, go_print, go_rem, go_shl, go_shr, select, error, go_neg, GoBytes, GoEq, GoInteger, GoNeg, GoNum, GoNumber, GoNumeric, GoOrdered, GoType, GoUnder, GoValue, Variadic,
    };
    pub use crate::chan::{Chan, RecvChan, SendChan};
    pub use crate::func::{go_spawn, Func};
    // Field, Kind, Method, Type and Val, the descriptors' parts, are
    // not here: Go programs name their own types so (go/ast.Field,
    // reflect.Kind), and generated code writes gort::Field instead.
    pub use crate::iface::{GoHash, Iface, NonEmpty};
    pub use crate::map::Map;
    pub use crate::mem::{Ptr, UPtr, Zero};
    pub use crate::num::{C128, C64};
    pub use crate::panic::{go_panic, recover};
    pub use crate::slice::{copy, copy_string, Slice};
    pub use crate::string::GoString;
    pub use crate::{go_interface, go_newtype, go_struct};
    pub use std::sync::Arc;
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
    fn byte_at(&self, i: isize) -> u8;
    fn slice(&self, lo: Option<isize>, hi: Option<isize>, max: Option<isize>) -> Self;
    fn to_go_string(&self) -> GoString;
    fn to_bytes(&self) -> Slice<u8>;
    fn from_go_string(s: GoString) -> Self;
    fn from_bytes(b: Slice<u8>) -> Self;
}

impl GoBytes for GoString {
    fn len(&self) -> isize {
        GoString::len(self)
    }
    fn byte_at(&self, i: isize) -> u8 {
        GoString::byte_at(self, i)
    }
    fn slice(&self, lo: Option<isize>, hi: Option<isize>, _max: Option<isize>) -> Self {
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
}

impl GoBytes for Slice<u8> {
    fn len(&self) -> isize {
        Slice::len(self)
    }
    fn byte_at(&self, i: isize) -> u8 {
        self.get(i)
    }
    fn slice(&self, lo: Option<isize>, hi: Option<isize>, max: Option<isize>) -> Self {
        Slice::slice(self, lo, hi, max)
    }
    fn to_go_string(&self) -> GoString {
        GoString::from_bytes(self.as_slice())
    }
    fn to_bytes(&self) -> Slice<u8> {
        Slice::copy_of(self.as_slice())
    }
    fn from_go_string(s: GoString) -> Self {
        Slice::copy_of(s.as_bytes())
    }
    fn from_bytes(b: Slice<u8>) -> Self {
        Slice::copy_of(b.as_slice())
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
    pub fn Error(i: &crate::iface::NonEmpty) -> GoString {
        let f = i.method::<fn(&Val) -> GoString>(0);
        f(i.val())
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
        }
        impl<$($tp),*> Copy for $name<$($tp),*> {}
        impl<$($tp),*> Clone for $name<$($tp),*> {
            fn clone(&self) -> Self {
                let mut c: Self = $crate::mem::Zero::zero();
                c.0 = self.0.clone();
                c
            }
        }
        impl<$($tp),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $name($($zero)*)
            }
        }
        impl<$($tp),*> PartialEq for $name<$($tp),*> {
            fn eq(&self, __o: &Self) -> bool {
                self.0 == __o.0
            }
        }
        impl<$($tp),*> $crate::iface::GoHash for $name<$($tp),*> {
            fn go_hash(&self, __h: &mut dyn std::hash::Hasher) {
                $crate::iface::GoHash::go_hash(&self.0, __h)
            }
        }
        impl<$($tp),*> $crate::print::Printable for $name<$($tp),*> {
            fn print_to(&self, __out: &mut Vec<u8>) {
                $crate::print::Printable::print_to(&self.0, __out)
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
