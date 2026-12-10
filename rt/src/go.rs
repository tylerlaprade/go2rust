//! What translated code calls: the operations docs/translation_rules.md
//! names, over the runtime's value types.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Mutex;

use crate::chan::{Chan, SelectCase};
use crate::iface::{box_erased, copy_erased, eq_erased, hash_erased, zero_erased, Field, GoHash, Iface, Kind, Method, Type, Val};
use crate::map::Map;
use crate::mem::{Ptr, UPtr, Zero};
use crate::num::{GoInt, C128, C64};
use crate::slice::Slice;
use crate::string::GoString;

// ---- Types at run time (translation_rules.md 4.6).

/// A Go type the runtime can describe: what an interface value holding
/// one carries.
pub trait GoType: Clone + Send + Sync + 'static {
    fn go_type() -> &'static Type;
    /// The methods of a pointer to this type, for `*T` in an interface.
    fn ptr_methods() -> Vec<Method> {
        Vec::new()
    }
}

/// What every Go value is: describable, copyable, with a zero value.
pub trait GoValue: GoType + Zero {}
impl<T: GoType + Zero> GoValue for T {}

/// Go's comparable: == and hashing for map keys.
pub trait GoEq: PartialEq + GoHash {}
impl<T: PartialEq + GoHash> GoEq for T {}

/// The operations a union of numbers and strings allows: ordering and +.
pub trait GoBasic: PartialOrd + std::ops::Add<Output = Self> + Sized {}
impl<T: PartialOrd + std::ops::Add<Output = T>> GoBasic for T {}

/// The parts of a type that reflect reads.
pub enum Parts {
    None,
    Elem(fn() -> &'static Type),
    Array(fn() -> &'static Type, usize),
    Map(fn() -> &'static Type, fn() -> &'static Type),
    Struct(fn() -> Vec<Field>),
}

impl Method {
    /// A method entry: `f` is the method's wrapper, any fn pointer whose
    /// first parameter is the receiver as `&Val`.
    pub fn new<F: Copy>(name: &'static str, f: F) -> Method {
        assert_eq!(std::mem::size_of::<F>(), std::mem::size_of::<unsafe fn()>());
        Method { name, f: unsafe { std::mem::transmute_copy::<F, unsafe fn()>(&f) } }
    }
}

impl Field {
    pub fn new<F: GoType>(name: &'static str, offset: usize, exported: bool, embedded: bool, tag: &'static str) -> Field {
        Field { name, typ: F::go_type, offset, embedded, exported, tag }
    }
}

static DESCRIBED: Mutex<Option<HashMap<TypeId, &'static Type>>> = Mutex::new(None);

fn cached(id: TypeId) -> Option<&'static Type> {
    DESCRIBED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&id).copied())
}

fn cache(id: TypeId, t: Type) -> &'static Type {
    let mut g = DESCRIBED.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(HashMap::new).entry(id).or_insert_with(|| Box::leak(Box::new(t)))
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn sorted(mut ms: Vec<Method>) -> (&'static [Method], &'static [&'static str]) {
    ms.sort_by(|a, b| a.name.cmp(b.name));
    let names: Vec<&'static str> = ms.iter().map(|m| m.name).collect();
    (leak(ms), leak(names))
}

fn build<T: GoType + Zero>(name: String, pkg_path: &'static str, kind: Kind, size: usize, methods: Vec<Method>, parts: Parts, eq: Option<fn(&Val, &Val) -> bool>, hash: Option<fn(&Val) -> u64>) -> Type {
    let name: &'static str = Box::leak(name.into_boxed_str());
    let named = if pkg_path.is_empty() && !name.contains('.') { name } else { name.rsplit('.').next().unwrap_or(name) };
    let (methods, mnames) = sorted(methods);
    let (mut elem, mut key, mut len, mut fields) = (None, None, 0, &[][..]);
    match parts {
        Parts::None => {}
        Parts::Elem(e) => elem = Some(e),
        Parts::Array(e, n) => {
            elem = Some(e);
            len = n;
        }
        Parts::Map(k, e) => {
            key = Some(k);
            elem = Some(e);
        }
        Parts::Struct(f) => fields = leak(f()),
    }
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
        chan_dir: 3,
        imethods: &[],
        rsize: std::mem::size_of::<T>(),
        copy: copy_erased::<T>,
        boxv: box_erased::<T>,
    }
}

/// The descriptor of a named type whose values Go cannot compare.
pub fn describe<T: GoType + Zero>(name: &str, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    cache(id, build::<T>(name.to_string(), pkg_path, kind, size, methods(), parts, None, None))
}

/// The descriptor of a named type Go can compare.
pub fn describe_comparable<T: GoType + Zero + PartialEq + GoHash>(name: &str, pkg_path: &'static str, kind: Kind, size: usize, methods: fn() -> Vec<Method>, parts: Parts) -> &'static Type {
    let id = TypeId::of::<T>();
    if let Some(t) = cached(id) {
        return t;
    }
    cache(id, build::<T>(name.to_string(), pkg_path, kind, size, methods(), parts, Some(eq_erased::<T>), Some(hash_erased::<T>)))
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
basic_go_type!(bool => BOOL, i8 => INT8, i16 => INT16, i32 => INT32, i64 => INT, u8 => UINT8, u16 => UINT16, u32 => UINT32, u64 => UINT, f32 => FLOAT32, f64 => FLOAT64, C64 => COMPLEX64, C128 => COMPLEX128, GoString => STRING, UPtr => UNSAFE_POINTER);

impl<T: GoType + Zero> GoType for Ptr<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let e = T::go_type();
        let t = build::<Self>(format!("*{}", e.name), "", Kind::Pointer, 8, T::ptr_methods(), Parts::Elem(T::go_type), Some(eq_erased::<Self>), Some(hash_erased::<Self>));
        cache(id, t)
    }
}

impl<T: GoType + Zero> GoType for Slice<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>(format!("[]{}", T::go_type().name), "", Kind::Slice, 24, Vec::new(), Parts::Elem(T::go_type), None, None);
        cache(id, t)
    }
}

impl<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero> GoType for Map<K, V> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>(format!("map[{}]{}", K::go_type().name, V::go_type().name), "", Kind::Map, 8, Vec::new(), Parts::Map(K::go_type, V::go_type), None, None);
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
        let t = build::<Self>(format!("[{}]{}", N, e.name), "", Kind::Array, N * e.size, Vec::new(), Parts::Array(T::go_type, N), eq, None);
        cache(id, t)
    }
}

/// == of arrays, element by element through the element's descriptor.
fn array_eq<T: GoType, const N: usize>(a: &Val, b: &Val) -> bool {
    let (Some(x), Some(y)) = (a.downcast_ref::<[T; N]>(), b.downcast_ref::<[T; N]>()) else { return false };
    let eq = T::go_type().eq.expect("array of uncomparable elements");
    x.iter().zip(y.iter()).all(|(p, q)| eq(&p.clone() as &Val, &q.clone() as &Val))
}

impl<T: GoType + Zero + Clone + Send + 'static> GoType for Chan<T> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>(format!("chan {}", T::go_type().name), "", Kind::Chan, 8, Vec::new(), Parts::Elem(T::go_type), Some(eq_erased::<Self>), Some(hash_erased::<Self>));
        cache(id, t)
    }
}

impl<F: ?Sized + Send + Sync + 'static> GoType for crate::func::Func<F> {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        // The descriptor names no signature: the Rust type of a function
        // value does not carry Go's parameter names and types.
        let t = build::<Self>("func".to_string(), "", Kind::Func, 8, Vec::new(), Parts::None, None, None);
        cache(id, t)
    }
}

impl GoType for Iface {
    fn go_type() -> &'static Type {
        let id = TypeId::of::<Self>();
        if let Some(t) = cached(id) {
            return t;
        }
        let t = build::<Self>("interface {}".to_string(), "", Kind::Interface, 16, Vec::new(), Parts::None, Some(eq_erased::<Self>), Some(hash_erased::<Self>));
        cache(id, t)
    }
}

// ---- Interface values (4.6).

impl Iface {
    /// A concrete value boxed into an interface.
    pub fn new<T: GoType>(v: T) -> Iface {
        Iface::with_type(T::go_type(), v)
    }

    /// Whether the dynamic type is T.
    pub fn is<T: GoType>(&self) -> bool {
        match self.t {
            Some(t) => crate::iface::same(t, T::go_type()),
            None => false,
        }
    }

    /// `x.(T)`, panicking as Go does.
    pub fn assert<T: GoType>(&self) -> T {
        match self.downcast::<T>() {
            Some(v) => v,
            None => crate::panic::type_assertion("interface {}", self.t, T::go_type().name, None),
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
        self.v.as_ref().and_then(|v| v.downcast_ref::<T>()).cloned()
    }

    /// `x.(I)` for an interface I with these methods.
    pub fn assert_iface(&self, methods: &[&str], to: &str) -> Iface {
        if self.implements(methods) {
            return self.clone();
        }
        let missing = self.t.and_then(|t| methods.iter().find(|m| !t.has_method(m)).copied());
        crate::panic::type_assertion("interface {}", self.t, to, missing)
    }

    /// `v, ok := x.(I)`.
    pub fn assert_iface_ok(&self, methods: &[&str]) -> (Iface, bool) {
        if self.implements(methods) {
            (self.clone(), true)
        } else {
            (Iface::zero(), false)
        }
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
arith_int!(i8, i16, i32, i64, u8, u16, u32, u64);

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
shift_signed!(i8, i16, i32, i64);
shift_unsigned!(u8, u16, u32, u64);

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
float_to_int!(f64 => i8, i16, i32, i64, u8, u16, u32);
float_to_int!(f32 => i8, i16, i32, i64, u8, u16, u32);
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

pub fn go_float_to_int<F: FloatToInt<I>, I>(v: F) -> I {
    v.to_int()
}

/// Go's min and max: a NaN wins, and -0 is less than +0.
pub trait GoMinMax: PartialOrd + Copy {
    fn is_nan_(self) -> bool {
        false
    }
}
macro_rules! minmax_int {
    ($($t:ty),*) => { $(impl GoMinMax for $t {})* };
}
minmax_int!(i8, i16, i32, i64, u8, u16, u32, u64);
impl GoMinMax for f64 {
    fn is_nan_(self) -> bool {
        self.is_nan()
    }
}
impl GoMinMax for f32 {
    fn is_nan_(self) -> bool {
        self.is_nan()
    }
}

pub fn go_min<T: GoMinMax>(a: T, b: T) -> T {
    if a.is_nan_() {
        return a;
    }
    if b.is_nan_() {
        return b;
    }
    if b < a {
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
    if b > a {
        b
    } else {
        a
    }
}

/// An array index, checked as Go checks it.
pub fn go_index(i: i64, len: usize) -> usize {
    if i < 0 || i as usize >= len {
        crate::panic::index_out_of_range(i, len as i64)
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
    pub fn elem_ptr(&self, i: i64) -> Ptr<T> {
        self.index_addr(i)
    }
}

impl<T: GoValue> Slice<T> {
    /// append(s, vs...), growing as Go's runtime grows a slice.
    pub fn append(&self, vs: Vec<T>) -> Slice<T> {
        let t = T::go_type();
        Slice::append_vals(self, &vs, t.size, !has_pointers(t))
    }

    pub fn append_slice(&self, more: &Slice<T>) -> Slice<T> {
        let t = T::go_type();
        Slice::append_more(self, more, t.size, !has_pointers(t))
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
    pub fn range(&self) -> impl Iterator<Item = (i64, T)> + '_ {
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
        let m = Map::make(kvs.len() as i64);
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
    pub fn new(n: i64) -> Self {
        Chan::make(n)
    }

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
        Box::new(crate::chan::SendCase { ch: self.clone(), v: Some(v) })
    }

    pub fn recv_case(&self) -> Box<dyn OwnedCase> {
        Box::new(crate::chan::RecvCase { ch: self.clone(), v: None })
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
pub fn select(mut cases: Vec<Box<dyn OwnedCase>>, has_default: bool) -> (i64, (Received, bool)) {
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
    pub fn runes(&self) -> impl Iterator<Item = (i64, i32)> + '_ {
        let b = self.as_bytes();
        let mut i = 0usize;
        std::iter::from_fn(move || {
            if i >= b.len() {
                return None;
            }
            let (r, n) = crate::string::decode_rune(&b[i..]);
            let at = i as i64;
            i += n;
            Some((at, r))
        })
    }

    pub fn from_raw(p: Ptr<u8>, n: i64) -> GoString {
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
    ($name:ident <$($tp:ident),*> { $($f:ident),* } $(compare { $($c:ident),* })?) => {
        $crate::go_struct!(@zero $name [$($tp),*] { $($f),* });
        $($crate::go_struct!(@compare $name [$($tp),*] { $($c),* });)?
    };
    ($name:ident { $($f:ident),* } $(compare { $($c:ident),* })?) => {
        $crate::go_struct!(@zero $name [] { $($f),* });
        $($crate::go_struct!(@compare $name [] { $($c),* });)?
    };
    (@zero $name:ident [$($tp:ident),*] { $($f:ident),* }) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $name { $($f: $crate::mem::Zero::zero()),* }
            }
        }
    };
    (@compare $name:ident [$($tp:ident),*] { $($c:ident),* }) => {
        impl<$($tp: $crate::go::GoValue + $crate::go::GoEq),*> PartialEq for $name<$($tp),*> {
            fn eq(&self, o: &Self) -> bool {
                true $(&& self.$c == o.$c)*
            }
        }
        impl<$($tp: $crate::go::GoValue + $crate::go::GoEq),*> $crate::iface::GoHash for $name<$($tp),*> {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                $($crate::iface::GoHash::go_hash(&self.$c, h);)*
            }
        }
    };
}

/// The parts of a newtype declaration (a named type that is not a
/// struct): its zero value, and == and ordering when its underlying type
/// has them.
#[macro_export]
macro_rules! go_newtype {
    ($name:ident <$($tp:ident),*>, $u:ty $(, $flag:ident)*) => {
        $crate::go_newtype!(@zero $name [$($tp),*]);
        $($crate::go_newtype!(@$flag $name [$($tp),*]);)*
    };
    ($name:ident, $u:ty $(, $flag:ident)*) => {
        $crate::go_newtype!(@zero $name []);
        $($crate::go_newtype!(@$flag $name []);)*
    };
    (@zero $name:ident [$($tp:ident),*]) => {
        impl<$($tp: $crate::go::GoValue),*> $crate::mem::Zero for $name<$($tp),*> {
            fn zero() -> Self {
                $name($crate::mem::Zero::zero())
            }
        }
    };
    (@compare $name:ident [$($tp:ident),*]) => {
        impl<$($tp: $crate::go::GoValue + $crate::go::GoEq),*> PartialEq for $name<$($tp),*> {
            fn eq(&self, o: &Self) -> bool {
                self.0 == o.0
            }
        }
        impl<$($tp: $crate::go::GoValue + $crate::go::GoEq),*> $crate::iface::GoHash for $name<$($tp),*> {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                $crate::iface::GoHash::go_hash(&self.0, h)
            }
        }
    };
    (@order $name:ident [$($tp:ident),*]) => {
        impl<$($tp: $crate::go::GoValue + PartialOrd),*> PartialOrd for $name<$($tp),*> {
            fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
                self.0.partial_cmp(&o.0)
            }
        }
    };
}

/// Everything translated code names unqualified.
pub mod prelude {
    pub use super::{
        defer_scope, describe, describe_comparable, go_div, go_float_to_int, go_index, go_max, go_min, go_print, go_rem, go_shl, go_shr, select, GoBasic, GoEq, GoType, GoValue, Parts,
    };
    pub use crate::chan::Chan;
    pub use crate::func::{go_spawn, Func};
    pub use crate::iface::{Field, GoHash, Iface, Kind, Method, Type, Val};
    pub use crate::map::Map;
    pub use crate::mem::{Ptr, UPtr, Zero};
    pub use crate::num::{C128, C64};
    pub use crate::panic::{go_panic, recover};
    pub use crate::print::Printable;
    pub use crate::slice::{copy, copy_string, Slice};
    pub use crate::string::GoString;
    pub use crate::{go_newtype, go_struct};
    pub use std::sync::Arc;
}
