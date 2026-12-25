//! Interface values and the type descriptors they carry.

use std::any::Any;
use std::hash::Hasher;
use std::sync::Arc;

use crate::mem::{boxed, Gc, Ptr, Zero};

/// What an interface holds: any Go value, boxed.
pub type Val = dyn Any + Send + Sync;
pub type EqualAt = unsafe fn(*const u8, *const u8) -> bool;
pub type HashAt = unsafe fn(*const u8, usize) -> usize;

/// reflect.Kind, numbered as Go numbers it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kind {
    Invalid = 0,
    Bool,
    Int,
    Int8,
    Int16,
    Int32,
    Int64,
    Uint,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Uintptr,
    Float32,
    Float64,
    Complex64,
    Complex128,
    Array,
    Chan,
    Func,
    Interface,
    Map,
    Pointer,
    Slice,
    String,
    Struct,
    UnsafePointer,
}

pub struct Method {
    /// The method's key: its name, qualified by its package path when
    /// unexported, and its signature, as in "Unwrap() []error". Go's
    /// interfaces match a method by both.
    pub name: &'static str,
    pub f: Wrapper,
    /// The function type of the method's values (crate::go::MethodFn).
    pub typ: fn() -> &'static Type,
    /// The method value of a receiver, boxed as `typ`, from `f`.
    pub bind: fn(Wrapper, &'static Type, Gc<Val>) -> Gc<Val>,
}

impl Method {
    /// Whether an interface's method with this key and function type is
    /// this one (Type::method_for).
    fn is(&self, key: &str, typ: fn() -> &'static Type) -> bool {
        let spelled = |k: &str| method_name(k).len() < k.len();
        if spelled(self.name) && spelled(key) {
            return self.name == key;
        }
        method_name(self.name) == method_name(key) && same((self.typ)(), typ())
    }
}

#[derive(Clone, Copy)]
pub struct Wrapper {
    f: &'static (dyn std::any::Any + Send + Sync),
    signature: std::any::TypeId,
}

impl Wrapper {
    pub const fn new<F: Copy + Send + Sync + 'static>(f: &'static F) -> Wrapper {
        Wrapper { f, signature: std::any::TypeId::of::<F>() }
    }

    #[inline]
    pub fn get<F: Copy + 'static>(self) -> Option<F> {
        (self.signature == std::any::TypeId::of::<F>()).then(|| unsafe { *std::ptr::from_ref(self.f).cast::<F>() })
    }
}

#[derive(Clone, Copy)]
pub struct Receiver<'a> {
    at: *const u8,
    rust: &'static std::any::TypeId,
    lives: std::marker::PhantomData<&'a ()>,
}

impl<'a> Receiver<'a> {
    pub fn new<T: 'static>(v: &'a T) -> Self {
        Receiver { at: std::ptr::from_ref(v).cast(), rust: const { &std::any::TypeId::of::<T>() }, lives: std::marker::PhantomData }
    }

    pub fn boxed(t: &'static Type, v: &'a Val) -> Self {
        t.holds(v.type_id());
        Receiver { at: std::ptr::from_ref(v).cast(), rust: &t.rust, lives: std::marker::PhantomData }
    }

    #[inline]
    pub fn get<T: 'static>(self) -> &'a T {
        if *self.rust != std::any::TypeId::of::<T>() {
            wrong_receiver(std::any::type_name::<T>())
        }
        unsafe { &*self.at.cast::<T>() }
    }
}

#[cold]
fn wrong_receiver(want: &str) -> ! {
    panic!("go2rust: a method of {want} called on a value of another type")
}

/// A field of a struct type.
#[derive(Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    /// The field's type, found when first asked for: a struct may contain
    /// a pointer to itself.
    pub typ: fn() -> &'static Type,
    /// The field's offset in the Rust struct.
    pub offset: usize,
    pub embedded: bool,
    /// The path of the package an unexported field's name belongs to;
    /// empty for an exported one.
    pub pkg: &'static str,
    pub tag: &'static str,
}

/// A Go type at run time: what an interface value carries, and what
/// reflect reads.
pub struct Type {
    /// The type as `%T` prints it: `int`, `main.P`, `*main.P`, `[]string`.
    pub name: &'static str,
    /// The type's own name when it is a defined type, and its package's
    /// path.
    pub named: &'static str,
    pub pkg_path: &'static str,
    /// A type declared in a function: gc's number of it, "·3", which its
    /// link name ends with (link_name).
    pub number: &'static str,
    pub kind: Kind,
    pub given_size: usize,
    /// The methods called through interfaces, sorted by name.
    pub methods: &'static [Method],
    pub given_eq: Option<EqualAt>,
    pub given_hash: Option<HashAt>,
    pub from_parts: std::sync::OnceLock<FromParts>,
    pub comparable_by_parts: bool,
    /// A boxed zero value.
    pub zero: fn() -> Gc<Val>,
    /// The element type of a pointer, slice, array, channel or map.
    pub elem: Option<fn() -> &'static Type>,
    pub key: Option<fn() -> &'static Type>,
    /// An array's length.
    pub len: usize,
    pub fields: &'static [Field],
    /// Parameter and result types of a function type.
    pub params: &'static [&'static Type],
    pub results: &'static [&'static Type],
    pub variadic: bool,
    /// Whether values of this interface type hold an itab (NonEmpty)
    /// rather than their dynamic type (Iface).
    pub itab: bool,
    /// A named func type's signature: the unnamed func type it is a name
    /// for, whose parameters, results and operations it has (Type::sig).
    pub sig: Option<fn() -> &'static Type>,
    /// A channel's direction: 1 receive, 2 send, 3 both.
    pub chan_dir: u8,
    /// The method keys of an interface type.
    pub imethods: &'static [&'static str],
    /// An interface type's methods' function types, in imethods' order,
    /// for reflect's Type.Method; empty for the runtime's own interfaces.
    pub itypes: &'static [fn() -> &'static Type],
    /// The Rust size of a value, the stride of an array or slice of it.
    pub rsize: usize,
    /// Stores a copy of the value at `src` into `dst`, as Go's
    /// assignment does: `dst` holds a valid value, which is replaced.
    pub copy: unsafe fn(dst: *mut u8, src: *const u8),
    /// A copy of the value at an address, boxed for an interface.
    pub boxv: unsafe fn(src: *const u8) -> Gc<Val>,
    /// The value at an address as a Val: what an interface's data word
    /// points to, seen as its type.
    pub as_val: unsafe fn(p: *const u8) -> &'static Val,
    pub(crate) rust: std::any::TypeId,
    /// What reflect does to a slice, map or channel of the type.
    pub ops: Ops,
    /// `*T` and `new(T)`, for reflect.PointerTo, New and Addr.
    pub ptr: Option<PtrTo>,
    /// An array type's slice type of its element.
    pub slice_of: Option<fn() -> &'static Type>,
    /// Go's KindDirectIface: a value of the type is one pointer, which an
    /// interface's data word holds itself, unboxed.
    pub direct: bool,
    /// Go's abi data of the type, made when first asked for (crate::abi).
    pub abi: crate::abi::AbiSlot,
}

pub struct FromParts {
    pub size: usize,
    pub comparable: bool,
}

impl Type {
    /// Go's size of the type, as unsafe.Sizeof gives it.
    pub fn size(&self) -> usize {
        match self.given_size {
            crate::go::SIZE_FROM_PARTS => self.from_parts().size,
            size => size,
        }
    }

    /// `==` on two values of the type; None when it is not comparable.
    pub fn eq(&self) -> Option<EqualAt> {
        self.given_eq.filter(|_| !self.comparable_by_parts || self.from_parts().comparable)
    }

    pub fn hash(&self) -> Option<HashAt> {
        self.given_hash.filter(|_| !self.comparable_by_parts || self.from_parts().comparable)
    }

    fn from_parts(&self) -> &FromParts {
        self.from_parts.get_or_init(|| crate::go::from_parts(self))
    }
}

/// A type's pointer type, and `new` of the type boxed as that pointer.
#[derive(Clone, Copy)]
pub struct PtrTo {
    pub typ: fn() -> &'static Type,
    pub new: fn() -> Gc<Val>,
}

/// `new(T)`, boxed for an interface.
pub fn new_erased<T: Zero + Send + Sync + 'static>() -> Gc<Val> {
    boxed(Ptr::<T>::new_zero())
}

/// The operations of a slice, map or channel type that reflect needs
/// and the value's layout does not give it.
#[derive(Clone, Copy)]
pub enum Ops {
    None,
    /// None, for a type reflect made at run time.
    Made,
    /// `make` of the slice type.
    Slice { make: fn(len: isize, cap: isize) -> Gc<Val> },
    /// The map at an address: its length, its entries (each key and
    /// value boxed), and the value of a key (a boxed key of its type).
    Map {
        len: unsafe fn(*const u8) -> isize,
        entries: unsafe fn(*const u8) -> Vec<(Gc<Val>, Gc<Val>)>,
        index: unsafe fn(*const u8, &Val) -> Option<Gc<Val>>,
        /// A new map with the same entries, boxed as the map type.
        clone: unsafe fn(*const u8) -> Gc<Val>,
        /// `make` of the map type with a size hint.
        make: fn(isize) -> Gc<Val>,
        /// `m[k] = v`, or `delete(m, k)` without a value; the key and
        /// value are boxed as the map's key and element types.
        set: unsafe fn(*const u8, &Val, Option<&Val>),
        /// `clear(m)`: every entry, NaN keys' included.
        clear: unsafe fn(*const u8),
    },
    /// The channel at an address: its length and capacity; a receive,
    /// boxed as the element type, and whether it got a sent value; a send
    /// of a value boxed as the element type; and close.
    Chan {
        len: unsafe fn(*const u8) -> isize,
        cap: unsafe fn(*const u8) -> isize,
        recv: unsafe fn(*const u8) -> (Gc<Val>, bool),
        send: unsafe fn(*const u8, &Val),
        close: unsafe fn(*const u8),
        /// `make` of a channel of the element type, boxed.
        make: fn(isize) -> Gc<Val>,
    },
    /// A function type's call of a value, with its arguments and results
    /// in interfaces (reflect.Value.Call), and a function of the type
    /// that calls `imp` with its arguments (reflect.MakeFunc).
    Func {
        /// Calls the function value at `f`, a word in memory.
        call: unsafe fn(f: *const u8, args: Vec<Iface>) -> Vec<Iface>,
        make: fn(imp: Arc<dyn Fn(Vec<Iface>) -> Vec<Iface> + Send + Sync>, frame: crate::func::Frame) -> Gc<Val>,
    },
}

impl Type {
    #[inline]
    fn holds(&self, rust: std::any::TypeId) {
        if self.rust != rust {
            self.refuse()
        }
    }

    #[cold]
    fn refuse(&self) -> ! {
        panic!("go2rust: a value of another type used as a {}", self.name)
    }

    /// A func type's signature, parameters, results and operations: its
    /// own, or a named func type's underlying one's. A named func type's
    /// are found when first asked for, so that a type such as
    /// `type stateFn func(*lexer) stateFn` is described before its
    /// signature mentions it.
    pub fn sig(&'static self) -> &'static Type {
        match self.sig {
            Some(f) => f(),
            None => self,
        }
    }

    /// The method with this key ("Unwrap() []error"). A method of a
    /// generic type whose signature mentions the type's parameters is
    /// listed by its name alone, which then stands for any signature.
    pub fn method(&'static self, key: &str) -> Option<Wrapper> {
        self.method_entry(key).map(|m| m.f)
    }

    /// The first method entry of this very name: a method set is sorted,
    /// but for a type reflect made (made_methods).
    fn find(&'static self, name: &str) -> Option<&'static Method> {
        if self.is_made() {
            return self.methods.iter().find(|m| m.name == name);
        }
        self.methods.binary_search_by(|m| m.name.cmp(name)).ok().map(|i| &self.methods[i])
    }

    /// The package of a struct type's unexported fields: they have one.
    pub(crate) fn fields_package(&self) -> &'static str {
        self.fields.iter().map(|f| f.pkg).find(|p| !p.is_empty()).unwrap_or("")
    }

    /// The method entry with this key, matched as `method` matches it. A
    /// key of the method's name alone, which a call through an interface
    /// whose method mentions a type parameter makes, matches the method
    /// of that name: a method set has one.
    pub fn method_entry(&'static self, key: &str) -> Option<&'static Method> {
        let find = |k: &str| self.find(k);
        find(key).or_else(|| find(method_name(key))).or_else(|| {
            let name = method_name(key);
            if name.len() == key.len() {
                self.methods.iter().find(|m| method_name(m.name) == name)
            } else {
                None
            }
        })
    }

    /// The method an interface's method with this key is, when the method
    /// set has it with the interface's signature: `typ` is that method's
    /// function type. A key spells its signature and so does a method's,
    /// but for the ones listed by name alone, whose function types decide.
    /// Without `typ` the key's own spelling does, which a function type's
    /// name has too for the predeclared types and what is made of them.
    pub fn method_for(&'static self, key: &str, typ: Option<fn() -> &'static Type>) -> Option<&'static Method> {
        let find = |k: &str| self.find(k);
        let exact = find(key);
        let name = method_name(key);
        let spelled = name.len() < key.len();
        if spelled && exact.is_some() {
            return exact;
        }
        let m = if spelled { find(name) } else { exact.or_else(|| self.methods.iter().find(|m| method_name(m.name) == name)) }?;
        let is = match typ {
            Some(typ) => same((m.typ)(), typ()),
            None => !spelled || (m.typ)().name.strip_prefix("func") == Some(&key[name.len()..]),
        };
        is.then_some(m)
    }

    /// Whether the descriptor stands for a type reflect made at run time.
    pub(crate) fn is_made(&self) -> bool {
        matches!(self.ops, Ops::Made)
    }

    /// Whether the method set has the method with this key.
    pub fn has_method(&'static self, key: &str) -> bool {
        self.method_for(key, None).is_some()
    }

    /// Whether the method set has every method of an interface type.
    pub fn implements(&'static self, inter: &'static Type) -> bool {
        inter.imethods.is_empty() || crate::abi::itab(inter, self).is_some()
    }

    /// A method of an interface type that the method set lacks, by its
    /// name, for Go's message.
    pub fn missing(&'static self, inter: &'static Type) -> Option<String> {
        if self.is_made() {
            // Go reads both lists once, side by side, and reflect does not
            // sort the methods of a struct it makes: one that comes before
            // the last found is missed.
            let mut rest = self.methods.iter();
            return inter.imethods.iter().enumerate().find(|(k, key)| !rest.any(|m| m.is(key, inter.itypes[*k]))).map(|(_, key)| bare_method_name(key).to_string());
        }
        inter.imethods.iter().enumerate().find(|(k, key)| self.method_for(key, inter.itypes.get(*k).copied()).is_none()).map(|(_, key)| bare_method_name(key).to_string())
    }
}

/// Whether two descriptors are of one Go type. A type has one, but for an
/// unnamed struct or interface type that packages declare apart, and what
/// is made of it, and the runtime's own errors.
#[inline]
pub fn same(a: &'static Type, b: &'static Type) -> bool {
    std::ptr::eq(a, b) || (same_name(a, b) && same_parts(a, b, &mut Vec::new()))
}

fn same_name(a: &Type, b: &Type) -> bool {
    a.name == b.name && a.pkg_path == b.pkg_path && a.kind == b.kind && a.named == b.named
}

/// Whether two types that print alike are one: two functions may each
/// declare a T, and two packages of one name each a type of one name.
/// `seen` holds the pairs being compared, which a type that contains
/// itself comes back to.
#[cold]
fn same_parts(a: &'static Type, b: &'static Type, seen: &mut Vec<(*const Type, *const Type)>) -> bool {
    if std::ptr::eq(a, b) || seen.contains(&(std::ptr::from_ref(a), std::ptr::from_ref(b))) {
        return true;
    }
    if !same_name(a, b) {
        return false;
    }
    if a.is_made() || b.is_made() {
        return true;
    }
    if !a.named.is_empty() && !a.named.contains('[') {
        return false;
    }
    seen.push((a, b));
    let mut opt = |x: Option<fn() -> &'static Type>, y: Option<fn() -> &'static Type>| match (x, y) {
        (Some(x), Some(y)) => same_parts(x(), y(), seen),
        _ => true,
    };
    if !opt(a.elem, b.elem) || !opt(a.key, b.key) || !opt(a.sig, b.sig) {
        return false;
    }
    let all = |x: &[&'static Type], y: &[&'static Type], seen: &mut Vec<_>| x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same_parts(x, y, seen));
    let own_method = |m: &&Method| !m.name.contains('(');
    a.len == b.len
        && a.chan_dir == b.chan_dir
        && a.variadic == b.variadic
        && all(a.params, b.params, seen)
        && all(a.results, b.results, seen)
        && a.fields.len() == b.fields.len()
        && a.fields.iter().zip(b.fields).all(|(x, y)| {
            x.name == y.name && x.tag == y.tag && x.embedded == y.embedded && x.pkg == y.pkg && same_parts((x.typ)(), (y.typ)(), seen)
        })
        && a.imethods.len() == b.imethods.len()
        && a.imethods.iter().zip(b.imethods).all(|(x, y)| method_name(x) == method_name(y))
        && a.itypes.iter().zip(b.itypes).all(|(x, y)| same_parts(x(), y(), seen))
        && a.methods.iter().filter(own_method).zip(b.methods.iter().filter(own_method)).all(|(x, y)| x.f.signature == y.f.signature || same_parts((x.typ)(), (y.typ)(), seen))
}

pub unsafe fn eq_at<T: PartialEq>(a: *const u8, b: *const u8) -> bool {
    let x = Ptr::<T>::from_raw(a.cast_mut().cast());
    let y = Ptr::<T>::from_raw(b.cast_mut().cast());
    x.with(|x| y.with(|y| x == y))
}

pub unsafe fn hash_at<T: GoHash>(a: *const u8, seed: usize) -> usize {
    let mut h = crate::map::FastHasher::with_seed(seed);
    Ptr::<T>::from_raw(a.cast_mut().cast()).with(|v| v.go_hash(&mut h));
    h.finish() as usize
}

pub fn zero_erased<T: Zero + Send + Sync + 'static>() -> Gc<Val> {
    Gc::from_box(T::boxed_zero())
}

/// Assignment of a value of type `T` between addresses.
pub unsafe fn copy_erased<T: Copy>(dst: *mut u8, src: *const u8) {
    std::ptr::copy(src, dst, std::mem::size_of::<T>());
}

/// A value of type `T` at an address, boxed.
/// The value of type T at `p`, as a Val.
pub unsafe fn as_val_erased<T: Send + Sync + 'static>(p: *const u8) -> &'static Val {
    &*(p as *const T)
}

pub unsafe fn box_erased<T: Copy + Send + Sync + 'static>(src: *const u8) -> Gc<Val> {
    let mut value = Box::<T>::new_uninit();
    copy_erased::<T>(value.as_mut_ptr().cast(), src);
    Gc::from_box(value.assume_init())
}

/// Hashing consistent with Go's `==`: +0 and -0 hash alike.
pub trait GoHash {
    fn go_hash(&self, h: &mut dyn Hasher);
}

macro_rules! gohash_int {
    ($($t:ty),*) => { $(impl GoHash for $t { #[inline] fn go_hash(&self, h: &mut dyn Hasher) { h.write(&self.to_le_bytes()) } })* };
}
gohash_int!(i8, i16, i32, i64, u8, u16, u32, u64, usize, isize);

impl GoHash for bool {
    fn go_hash(&self, h: &mut dyn Hasher) {
        h.write_u8(*self as u8)
    }
}
// -0 hashes as 0, which it equals. A NaN equals nothing, so a map gets a
// new entry for each NaN key: gc hashes it at random, so that many NaN
// keys do not all land in one place, each inserted looking at the rest.
impl GoHash for f64 {
    fn go_hash(&self, h: &mut dyn Hasher) {
        if self.is_nan() {
            return h.write_u64(crate::native::rand64());
        }
        let v = if *self == 0.0 { 0.0f64 } else { *self };
        h.write_u64(v.to_bits())
    }
}
impl GoHash for f32 {
    fn go_hash(&self, h: &mut dyn Hasher) {
        if self.is_nan() {
            return h.write_u64(crate::native::rand64());
        }
        let v = if *self == 0.0 { 0.0f32 } else { *self };
        h.write_u32(v.to_bits())
    }
}
impl GoHash for () {
    fn go_hash(&self, _h: &mut dyn Hasher) {}
}
impl GoHash for crate::string::GoString {
    #[inline]
    fn go_hash(&self, h: &mut dyn Hasher) {
        h.write(self.as_bytes());
        h.write_u8(0xff);
    }
}
impl<T> GoHash for crate::mem::Ptr<T> {
    fn go_hash(&self, h: &mut dyn Hasher) {
        h.write_usize(self.raw() as usize)
    }
}
impl GoHash for crate::mem::UPtr {
    fn go_hash(&self, h: &mut dyn Hasher) {
        h.write_usize(self.p as usize)
    }
}
impl<T: GoHash, const N: usize> GoHash for [T; N] {
    fn go_hash(&self, h: &mut dyn Hasher) {
        for x in self {
            x.go_hash(h)
        }
    }
}

/// An interface value: its dynamic type and a data word, the address of
/// the boxed value, as Go's two words; nil has neither. The type knows
/// how to see the value (Type::as_val).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Iface {
    /// The dynamic type, as Go's first word holds it: its abi data
    /// (crate::abi), through which its runtime descriptor is read.
    pub(crate) t: Option<&'static crate::abi::AbiType>,
    pub(crate) w: *const u8,
}

unsafe impl Send for Iface {}
unsafe impl Sync for Iface {}

impl Default for Iface {
    fn default() -> Self {
        Self::zero()
    }
}

impl Zero for Iface {
    #[inline]
    fn zero() -> Self {
        Iface { t: None, w: std::ptr::null() }
    }
    const ZEROED: bool = true;
}

/// gc's staticuint64s: the numbers 0 to 255, which an interface holding
/// a bool, or a number whose bits are one of them, points at instead of
/// a box of its own, as gc's conversions to an interface do.
static SMALL: [u64; 256] = {
    let mut a = [0u64; 256];
    let mut i = 0;
    while i < 256 {
        a[i] = i as u64;
        i += 1;
    }
    a
};

/// The box an interface value of type `t` holding `v` shares instead of
/// one of its own, as gc's convT16, convT32, convT64 and convTstring
/// share one: a small number's in SMALL, and the empty string's.
/// Interface values' boxes are never written, so they may be shared.
#[inline]
fn shared_box<T>(t: &'static Type, v: &T) -> Option<*const u8> {
    let size = std::mem::size_of::<T>();
    if !cfg!(target_endian = "little") {
        return None;
    }
    let p = v as *const T as *const u8;
    match t.kind {
        Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::Float32 | Kind::Float64 => {
            // SAFETY: v's bytes are readable for its size.
            let bits = unsafe {
                match size {
                    1 => *p as u64,
                    2 => (p as *const u16).read_unaligned() as u64,
                    4 => (p as *const u32).read_unaligned() as u64,
                    8 => (p as *const u64).read_unaligned(),
                    _ => return None,
                }
            };
            (bits < 256).then(|| &SMALL[bits as usize] as *const u64 as *const u8)
        }
        Kind::String if size == std::mem::size_of::<crate::string::GoString>() => {
            // SAFETY: a value of a string kind is a GoString.
            let s = unsafe { (p as *const crate::string::GoString).read() };
            (s.len() == 0).then(|| &crate::string::EMPTY as *const crate::string::GoString as *const u8)
        }
        _ => None,
    }
}

#[inline]
fn value_addr(t: Option<&Type>, word: &*const u8) -> *const u8 {
    match t {
        Some(t) if t.direct => std::ptr::from_ref(word).cast(),
        _ => *word,
    }
}

impl Iface {
    /// Boxes `v`, a value of type `t`.
    #[inline]
    pub fn with_type<T: Any + Send + Sync + Zero>(t: &'static Type, v: T) -> Iface {
        t.holds(std::any::TypeId::of::<T>());
        if t.direct {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<*const u8>(), "go2rust: {} is not one word", t.name);
            let v = std::mem::ManuallyDrop::new(v);
            // SAFETY: a direct type's value is one pointer.
            return Iface { t: Some(t.abi()), w: unsafe { std::mem::transmute_copy::<T, *const u8>(&v) } };
        }
        if let Some(w) = shared_box(t, &v) {
            return Iface { t: Some(t.abi()), w };
        }
        let w = if T::NO_POINTERS && std::mem::size_of::<T>() > 0 {
            let p = crate::gc::alloc_no_pointers::<T>(1);
            unsafe { p.write(v) };
            p.cast()
        } else {
            crate::mem::alloc(v).cast()
        };
        Iface { t: Some(t.abi()), w }
    }

    #[inline]
    /// An interface value from a descriptor and an already boxed value.
    pub fn with_type_arc(t: &'static Type, v: Gc<Val>) -> Iface {
        t.holds((*v).type_id());
        let p = Gc::as_ptr(&v) as *const u8;
        if t.direct {
            // SAFETY: the box holds one pointer, the data word itself.
            return Iface { t: Some(t.abi()), w: unsafe { *(p as *const *const u8) } };
        }
        Iface { t: Some(t.abi()), w: p }
    }

    /// The address of the value: the data word's for a direct type,
    /// whose value it is, else the box it points to. It lives as long as
    /// the interface value for a direct type.
    #[inline]
    pub fn value_addr(&self) -> *const u8 {
        value_addr(self.ty(), &self.w)
    }

    /// The address of the value, which outlives this interface value: a
    /// direct type's word copied into a box of its own.
    pub fn value_box(&self) -> *mut u8 {
        match self.t {
            Some(t) if t.direct => crate::mem::alloc(self.w) as *mut u8,
            _ => self.w as *mut u8,
        }
    }

    /// The dynamic type's runtime descriptor, or None for nil.
    #[inline]
    pub fn ty(&self) -> Option<&'static Type> {
        self.t.map(|a| a.runtime())
    }

    /// The boxed value, or None for nil.
    #[inline]
    pub fn val_opt(&self) -> Option<&Val> {
        // SAFETY: the data word holds a value of the interface's type.
        self.ty().map(|t| unsafe { (t.as_val)(value_addr(Some(t), &self.w)) })
    }

    pub fn is_nil(&self) -> bool {
        self.t.is_none()
    }

    /// The value, for calling a method on it. A nil interface panics.
    #[inline]
    pub fn receiver(&self) -> Receiver<'_> {
        let Some(t) = self.ty() else { crate::panic::nil_deref() };
        Receiver { at: value_addr(Some(t), &self.w), rust: &t.rust, lives: std::marker::PhantomData }
    }

    #[inline]
    pub fn val(&self) -> &Val {
        match self.t {
            // SAFETY: as val_opt.
            Some(t) => unsafe { (t.as_val)(self.value_addr()) },
            None => crate::panic::nil_deref(),
        }
    }

    /// The method `name` of the dynamic type. A nil interface panics.
    #[inline]
    pub fn method<F: Copy + 'static>(&self, name: &str) -> F {
        let Some(t) = self.t else { crate::panic::nil_deref() };
        match t.method(name).map(|f| f.get::<F>()) {
            Some(Some(f)) => f,
            Some(None) => panic!("go2rust: the method {} of {} is not a {}", name, t.name, std::any::type_name::<F>()),
            None => panic!("go2rust: {} has no method {}", t.name, name),
        }
    }

    /// Whether the dynamic type is `t`.
    #[inline]
    pub fn is_type(&self, t: &'static Type) -> bool {
        match self.t {
            // A type reflect made is none the runtime describes.
            Some(d) => !d.made() && same(d, t),
            None => false,
        }
    }

    /// The value as type `T`, when the dynamic type is `t`.
    pub fn get<T: Clone + 'static>(&self, t: &'static Type) -> Option<T> {
        if !self.is_type(t) {
            return None;
        }
        self.val_opt().and_then(|v| v.downcast_ref::<T>()).cloned()
    }

    /// `x.(T)`: panics as Go does when the dynamic type is another.
    pub fn assert_type<T: Clone + 'static>(&self, t: &'static Type, iface_name: &str) -> T {
        match self.get::<T>(t) {
            Some(v) => v,
            None => crate::panic::type_assertion_to(iface_name, self.ty(), t),
        }
    }

    /// Whether the dynamic type has every method of an interface.
    pub fn implements(&self, inter: &'static Type) -> bool {
        match self.t {
            Some(t) => t.implements(inter),
            None => false,
        }
    }

    /// `x.(I)` of an interface type I.
    pub fn assert_iface_named(&self, inter: &'static Type, from: &str, to: &str) -> Iface {
        if self.implements(inter) {
            return self.clone();
        }
        let missing = self.t.and_then(|t| t.runtime().missing(inter));
        crate::panic::type_assertion(if self.t.is_none() { "interface" } else { from }, self.ty(), to, missing.as_deref())
    }

    /// The data word: the value of a direct type, else the address of the
    /// boxed value.
    pub fn data_ptr(&self) -> *const u8 {
        self.w
    }

    pub fn word_gc_holds(&self) -> usize {
        match self.ty() {
            // SAFETY: the value is one pointer.
            Some(t) if t.size() == size_of::<usize>() && crate::go::has_pointers(t) => unsafe { *(self.value_addr() as *const usize) },
            _ => self.w as usize,
        }
    }
}

/// A value of a non-empty interface type: the itab of its dynamic type
/// for the interface type (crate::abi::itab) and the data word, the two
/// words of gc's iface. The data word is an Iface's: a pointer-shaped
/// value itself, else the address of the boxed value. As `any` it is
/// the itab's dynamic type with the same word (to_any).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NonEmpty {
    pub(crate) tab: Option<&'static crate::abi::ITab>,
    pub(crate) w: *const u8,
}

unsafe impl Send for NonEmpty {}
unsafe impl Sync for NonEmpty {}

impl Zero for NonEmpty {
    fn zero() -> Self {
        NonEmpty { tab: None, w: std::ptr::null() }
    }
}

impl Default for NonEmpty {
    fn default() -> Self {
        Self::zero()
    }
}

impl NonEmpty {
    /// The interface value `i` as a value of the non-empty interface type
    /// `inter`: i's dynamic type has inter's methods, as an assertion or
    /// the type checker made sure. nil stays nil.
    #[inline]
    pub fn of(i: Iface, inter: &'static Type) -> NonEmpty {
        match i.ty() {
            None => NonEmpty::zero(),
            Some(t) => match crate::abi::itab(inter, t) {
                Some(tab) => NonEmpty { tab: Some(tab), w: i.w },
                None => panic!("go2rust: {} does not implement {}", t.name, inter.name),
            },
        }
    }

    pub fn itab(&self) -> Option<&'static crate::abi::ITab> {
        self.tab
    }

    /// The same value as `any`: its dynamic type and data word.
    #[inline]
    pub fn to_any(&self) -> Iface {
        Iface { t: self.tab.map(|tab| unsafe { &*tab.typ }), w: self.w }
    }

    /// The dynamic type's runtime descriptor, or None for nil.
    #[inline]
    pub fn ty(&self) -> Option<&'static Type> {
        self.tab.map(|tab| tab.dyn_type())
    }

    pub fn is_nil(&self) -> bool {
        self.tab.is_none()
    }

    /// The address of the value, as Iface::value_addr gives it: the data
    /// word's own for a pointer-shaped type.
    #[inline]
    pub fn value_addr(&self) -> *const u8 {
        value_addr(self.ty(), &self.w)
    }

    /// The boxed value, or None for nil.
    #[inline]
    pub fn val_opt(&self) -> Option<&Val> {
        // SAFETY: the data word holds a value of the dynamic type.
        self.ty().map(|t| unsafe { (t.as_val)(value_addr(Some(t), &self.w)) })
    }

    /// The value, for calling a method on it. A nil interface panics.
    #[inline]
    pub fn receiver(&self) -> Receiver<'_> {
        let Some(t) = self.ty() else { crate::panic::nil_deref() };
        Receiver { at: value_addr(Some(t), &self.w), rust: &t.rust, lives: std::marker::PhantomData }
    }

    #[inline]
    pub fn val(&self) -> &Val {
        match self.val_opt() {
            Some(v) => v,
            None => crate::panic::nil_deref(),
        }
    }

    #[inline]
    pub fn method<F: Copy + 'static>(&self, i: usize) -> F {
        let Some(tab) = self.tab else { crate::panic::nil_deref() };
        let m = tab.method(i);
        match m.f.get::<F>() {
            Some(f) => f,
            None if m.f.get::<fn()>().is_some() => crate::abi::embedded_interface_method(),
            None => panic!("go2rust: the method {} of {} is not a {}", m.name, tab.dyn_type().name, std::any::type_name::<F>()),
        }
    }

    /// Whether the dynamic type is `t`.
    pub fn is_type(&self, t: &'static Type) -> bool {
        self.to_any().is_type(t)
    }

    /// The data word.
    pub fn data_ptr(&self) -> *const u8 {
        self.w
    }
}

impl PartialEq for NonEmpty {
    fn eq(&self, o: &Self) -> bool {
        self.to_any() == o.to_any()
    }
}

impl GoHash for NonEmpty {
    fn go_hash(&self, h: &mut dyn Hasher) {
        self.to_any().go_hash(h)
    }
}

/// The value of an interface type read from memory, `p`, as `any`:
/// an Iface, or a NonEmpty for an interface type whose values hold an
/// itab (Type::itab).
///
/// # Safety
///
/// `p` holds a value of the interface type `t`.
pub unsafe fn iface_at(t: &'static Type, p: *const u8) -> Iface {
    if t.itab {
        (*(p as *const NonEmpty)).to_any()
    } else {
        *(p as *const Iface)
    }
}

/// Stores `i` at `p` as a value of the interface type `t`, whose methods
/// i's dynamic type has.
///
/// # Safety
///
/// `p` holds a value of the interface type `t`.
pub unsafe fn set_iface_at(t: &'static Type, p: *mut u8, i: Iface) {
    if t.itab {
        *(p as *mut NonEmpty) = NonEmpty::of(i, t);
    } else {
        *(p as *mut Iface) = i;
    }
}

impl PartialEq for Iface {
    fn eq(&self, o: &Self) -> bool {
        match (self.t, o.t) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                if a.made() || b.made() {
                    // A type reflect made is one type: its abi data.
                    // SAFETY: both hold values of that type.
                    return std::ptr::eq(a, b) && unsafe { crate::abi::made_equal(a, self.value_addr(), o.value_addr()) };
                }
                if !same(a, b) {
                    return false;
                }
                match a.eq() {
                    Some(f) => {
                        if !std::ptr::eq(a, b) && self.val().type_id() != o.val().type_id() {
                            return false;
                        }
                        unsafe { f(self.value_addr(), o.value_addr()) }
                    }
                    None => crate::panic::runtime_error(&format!("comparing uncomparable type {}", a.name)),
                }
            }
            _ => false,
        }
    }
}

impl Iface {
    pub(crate) fn has_type_of(&self, o: &Iface) -> bool {
        match (self.t, o.t) {
            (Some(a), Some(b)) => same(a, b),
            (None, None) => true,
            _ => false,
        }
    }

    pub(crate) fn is_the_same_word(&self, o: &Iface) -> bool {
        self.w == o.w && self.has_type_of(o)
    }

    pub(crate) fn hashes_without_panic(&self) -> bool {
        self.ty().is_none_or(|t| {
            matches!(
                t.kind,
                Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::String | Kind::Pointer | Kind::Chan | Kind::UnsafePointer
            )
        })
    }
}

impl GoHash for Iface {
    fn go_hash(&self, h: &mut dyn Hasher) {
        match self.t {
            None => h.write_u8(0),
            Some(t) if t.made() => {
                h.write(t.string().as_bytes());
                // SAFETY: the interface holds a value of its type.
                h.write_u64(unsafe { crate::abi::made_hash(t, self.value_addr(), 0) } as u64)
            }
            Some(t) => match t.hash() {
                Some(f) => {
                    h.write(t.name.as_bytes());
                    h.write_u64(unsafe { f(self.value_addr(), 0) } as u64)
                }
                None => crate::panic::runtime_error(&format!("hash of unhashable type {}", t.name)),
            },
        }
    }
}

/// A method key's name: "Unwrap" of "Unwrap() []error".
pub fn method_name(key: &str) -> &str {
    match key.find('(') {
        Some(i) => &key[..i],
        None => key,
    }
}

/// A method's name as Go's messages print it: without the signature or
/// the package path an unexported method's key carries.
pub fn bare_method_name(key: &str) -> &str {
    let n = method_name(key);
    n.rsplit('.').next().unwrap_or(n)
}
