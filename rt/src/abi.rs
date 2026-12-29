//! Go's type descriptors as gc's linker lays them out (internal/abi):
//! what `reflect`, translated from its source, reads (docs/
//! reflect_from_source.md, step 4b).
//!
//! Each runtime descriptor (`iface::Type`) gets its abi data when first
//! asked for it: one allocation holding a pointer back to the runtime
//! descriptor, then `abi.Type`, the kind's fields, the uncommon type, a
//! function type's parameter and result types, and the methods, where Go
//! code finds them. Names are encoded as `abi.Name` encodes them. A name, a
//! type or a method's code is named by an offset (`NameOff`, `TypeOff`,
//! `TextOff`) that is an index into the runtime's tables here; Go's
//! resolveNameOff and its fellows look them up.

use std::cell::Cell;
use std::sync::atomic::{AtomicPtr, AtomicU8, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;

use crate::func::Func;
use crate::go::GoType;
use crate::iface::{Field, Kind, Type};
use crate::mem::{Ptr, UPtr, Zero};

/// `abi.Type`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AbiType {
    // Named as Go names them, with an underscore where a field of the
    // runtime descriptor, which a reference derefs to, has the name.
    pub size_: usize,
    pub ptr_bytes: usize,
    pub hash_: u32,
    pub tflag: u8,
    pub align_: u8,
    pub field_align_: u8,
    pub kind_: u8,
    pub equal: Func<dyn Fn(UPtr, UPtr) -> bool + Send + Sync>,
    pub gcdata: *const u8,
    pub str_: i32,
    pub ptr_to_this: i32,
}

impl Zero for AbiType {
    fn zero() -> Self {
        AbiType { size_: 0, ptr_bytes: 0, hash_: 0, tflag: 0, align_: 0, field_align_: 0, kind_: 0, equal: Zero::zero(), gcdata: std::ptr::null(), str_: 0, ptr_to_this: 0 }
    }
}

macro_rules! abi_number {
    ($name:ident, $go:literal, $inner:ty, $size:literal, $kind:ident) => {
        #[derive(Clone, Copy)]
        #[repr(transparent)]
        pub struct $name(pub $inner);
        crate::go_metadata! {
            newtype $name($go, "internal/abi", $size, comparable, $kind)
            $inner, compare, order, number, integer => crate::go::Parts::None;
        }
    };
}
abi_number!(TFlag, "abi.TFlag", u8, 1, Uint8);
abi_number!(AbiKind, "abi.Kind", u8, 1, Uint8);
abi_number!(NameOff, "abi.NameOff", i32, 4, Int32);
abi_number!(TypeOff, "abi.TypeOff", i32, 4, Int32);

/// The runtime's own errors hold types (runtime.TypeAssertionError), which
/// reflect.DeepEqual compares by what they point to.
impl GoType for AbiType {
    fn go_type() -> &'static Type {
        use std::mem::offset_of;
        crate::go::describe::<Self>("abi.Type", "internal/abi", Kind::Struct, std::mem::size_of::<Self>(), Vec::new, crate::go::Parts::Struct(|| {
            vec![
                Field::new::<crate::Uintptr>("Size_", offset_of!(AbiType, size_), "", false, ""),
                Field::new::<crate::Uintptr>("PtrBytes", offset_of!(AbiType, ptr_bytes), "", false, ""),
                Field::new::<u32>("Hash", offset_of!(AbiType, hash_), "", false, ""),
                Field::new::<TFlag>("TFlag", offset_of!(AbiType, tflag), "", false, ""),
                Field::new::<u8>("Align_", offset_of!(AbiType, align_), "", false, ""),
                Field::new::<u8>("FieldAlign_", offset_of!(AbiType, field_align_), "", false, ""),
                Field::new::<AbiKind>("Kind_", offset_of!(AbiType, kind_), "", false, ""),
                Field::new::<Func<dyn Fn(UPtr, UPtr) -> bool + Send + Sync>>("Equal", offset_of!(AbiType, equal), "", false, ""),
                Field::new::<Ptr<u8>>("GCData", offset_of!(AbiType, gcdata), "", false, ""),
                Field::new::<NameOff>("Str", offset_of!(AbiType, str_), "", false, ""),
                Field::new::<TypeOff>("PtrToThis", offset_of!(AbiType, ptr_to_this), "", false, ""),
            ]
        }))
    }
}

pub const TFLAG_UNCOMMON: u8 = 1 << 0;
pub const TFLAG_GC_MASK_ON_DEMAND: u8 = 1 << 4;
pub const TFLAG_DIRECT_IFACE: u8 = 1 << 5;
/// The kind's bits of `kind_`.
pub const KIND_MASK: u8 = (1 << 5) - 1;
pub const TFLAG_NAMED: u8 = 1 << 2;
pub const TFLAG_REGULAR_MEMORY: u8 = 1 << 3;

/// `abi.UncommonType`.
#[repr(C)]
pub struct UncommonType {
    pub pkg_path: i32,
    pub mcount: u16,
    pub xcount: u16,
    pub moff: u32,
    pub unused: u32,
}

/// `abi.Method`.
#[repr(C)]
pub struct Method {
    pub name: i32,
    pub mtyp: i32,
    pub ifn: i32,
    pub tfn: i32,
}

/// `abi.Imethod`.
#[repr(C)]
pub struct Imethod {
    pub name: i32,
    pub typ: i32,
}

/// A Go slice's words.
#[repr(C)]
pub struct RawSlice<T> {
    pub ptr: *const T,
    pub len: usize,
    pub cap: usize,
}

#[repr(C)]
pub struct ArrayType {
    pub t: AbiType,
    pub elem: *const AbiType,
    pub slice: *const AbiType,
    pub len: usize,
}

#[repr(C)]
pub struct ChanType {
    pub t: AbiType,
    pub elem: *const AbiType,
    pub dir: isize,
}

#[repr(C)]
pub struct FuncType {
    pub t: AbiType,
    pub in_count: u16,
    pub out_count: u16,
}

#[repr(C)]
pub struct InterfaceType {
    pub t: AbiType,
    pub pkg_path: *const u8,
    pub methods: RawSlice<Imethod>,
}

#[repr(C)]
pub struct MapType {
    pub t: AbiType,
    pub key: *const AbiType,
    pub elem: *const AbiType,
    pub group: *const AbiType,
    pub hasher: Func<dyn Fn(UPtr, usize) -> usize + Send + Sync>,
    pub group_size: usize,
    pub keys_off: usize,
    pub key_stride: usize,
    pub elems_off: usize,
    pub elem_stride: usize,
    pub elem_off: usize,
    pub flags: u32,
}

#[repr(C)]
pub struct PtrType {
    pub t: AbiType,
    pub elem: *const AbiType,
}

#[repr(C)]
pub struct SliceType {
    pub t: AbiType,
    pub elem: *const AbiType,
}

#[repr(C)]
pub struct StructField {
    pub name: *const u8,
    pub typ: *const AbiType,
    pub offset: usize,
}

#[repr(C)]
pub struct StructType {
    pub t: AbiType,
    pub pkg_path: *const u8,
    pub fields: RawSlice<StructField>,
}

// SAFETY: the abi data is written once, before any thread but its
// builder sees it, and only read after.
unsafe impl Send for AbiType {}
unsafe impl Sync for AbiType {}

/// The size of the kind's struct, which the uncommon type follows.
fn kind_size(k: Kind) -> usize {
    use std::mem::size_of;
    match k {
        Kind::Array => size_of::<ArrayType>(),
        Kind::Chan => size_of::<ChanType>(),
        Kind::Func => size_of::<FuncType>(),
        Kind::Interface => size_of::<InterfaceType>(),
        Kind::Map => size_of::<MapType>(),
        Kind::Pointer => size_of::<PtrType>(),
        Kind::Slice => size_of::<SliceType>(),
        Kind::Struct => size_of::<StructType>(),
        _ => size_of::<AbiType>(),
    }
}

// ---- The tables offsets index.

struct Tables {
    names: Vec<NameEntry>,
    types: Vec<TypeEntry>,
    texts: Vec<usize>,
}

#[derive(Clone, Copy)]
enum NameEntry {
    Built(usize),
    /// A method's name by its key, in the data of a type of a package.
    Method(&'static str, &'static str),
}

/// A type an offset stands for: its abi data, or a type whose abi data is
/// made when the offset is first resolved, as a type's pointer type's is
/// (PtrToThis), which would otherwise make pointer types without end.
#[derive(Clone, Copy)]
enum TypeEntry {
    Built(usize),
    Lazy(fn() -> &'static Type),
}

static TABLES: Mutex<Tables> = Mutex::new(Tables { names: Vec::new(), types: Vec::new(), texts: Vec::new() });

fn tables() -> std::sync::MutexGuard<'static, Tables> {
    TABLES.lock().unwrap_or_else(|e| e.into_inner())
}

/// The offset of a name; 0 is none.
fn name_off(p: *const u8) -> i32 {
    let mut t = tables();
    t.names.push(NameEntry::Built(p as usize));
    t.names.len() as i32
}

/// The offset of a method's name in the data of a type of the package
/// `home`: an unexported name of another package holds that package's.
fn method_name_off(key: &'static str, home: &'static str) -> i32 {
    let mut t = tables();
    t.names.push(NameEntry::Method(key, home));
    t.names.len() as i32
}

/// The offset of a type whose abi data is made when first resolved.
fn lazy_type_off(f: fn() -> &'static Type) -> i32 {
    let mut t = tables();
    t.types.push(TypeEntry::Lazy(f));
    t.types.len() as i32
}

/// The offset of a method's code; 0 is none.
fn text_off(p: *const u8) -> i32 {
    let mut t = tables();
    t.texts.push(p as usize);
    t.texts.len() as i32
}

/// The types whose methods the method entries are, by the entries'
/// addresses: what a method's code offset (text_off) stands for.
static METHOD_OWNERS: Mutex<Option<std::collections::HashMap<usize, usize>>> = Mutex::new(None);

/// The type and method of a method's code (resolve_text_off), and
/// whether it is the method expression's entry, which takes the receiver
/// as an argument of its type rather than as one word; None for an
/// address that is not one.
pub fn method_of_text(p: usize) -> Option<(&'static Type, &'static crate::iface::Method, bool)> {
    let owners = METHOD_OWNERS.lock().unwrap_or_else(|e| e.into_inner());
    let owners = owners.as_ref()?;
    let (entry, tfn) = match owners.get(&p) {
        Some(_) => (p, false),
        None => (p.wrapping_sub(1), true),
    };
    let t = *owners.get(&entry)?;
    // SAFETY: the entries and types are the runtime's, which live on.
    Some(unsafe { (&*(t as *const Type), &*(entry as *const crate::iface::Method), tfn) })
}

/// The names and types reflect made, by the negative offsets that stand
/// for them (addReflectOff), as gc's reflectOffs keeps them.
static REFLECT_OFFS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// runtime.reflect_addReflectOff: an offset that stands for a name or
/// type reflect made, the same one each time it is asked for one.
pub fn add_reflect_off(p: *const u8) -> i32 {
    let mut offs = REFLECT_OFFS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = offs.iter().position(|&q| q == p as usize) {
        return -(i as i32) - 1;
    }
    offs.push(p as usize);
    -(offs.len() as i32)
}

/// What a negative offset stands for (add_reflect_off).
fn reflect_off(off: i32) -> *const u8 {
    let offs = REFLECT_OFFS.lock().unwrap_or_else(|e| e.into_inner());
    offs.get((-off) as usize - 1).copied().unwrap_or(0) as *const u8
}

/// runtime.resolveNameOff: the name at an offset.
pub fn resolve_name_off(off: i32) -> *const u8 {
    if off < 0 {
        return reflect_off(off);
    }
    if off == 0 {
        return std::ptr::null();
    }
    let entry = tables().names.get(off as usize - 1).copied();
    match entry {
        Some(NameEntry::Built(p)) => p as *const u8,
        Some(NameEntry::Method(key, home)) => {
            let (name, pkg) = split_key(key);
            let built = if pkg == home || is_exported(name) { new_name(name, "", is_exported(name), false) } else { foreign_name(name, pkg) };
            let mut t = tables();
            let entry = &mut t.names[off as usize - 1];
            if let NameEntry::Built(first) = *entry {
                return first as *const u8;
            }
            *entry = NameEntry::Built(built as usize);
            built
        }
        None => std::ptr::null(),
    }
}

/// runtime.resolveTypeOff: the type at an offset.
pub fn resolve_type_off(off: i32) -> *const AbiType {
    if off < 0 {
        return reflect_off(off) as *const AbiType;
    }
    if off == 0 {
        return std::ptr::null();
    }
    let entry = tables().types.get(off as usize - 1).copied();
    match entry {
        Some(TypeEntry::Built(p)) => p as *const AbiType,
        Some(TypeEntry::Lazy(f)) => {
            // Made outside the tables' lock, which making abi data takes.
            let p = f().abi() as *const AbiType;
            tables().types[off as usize - 1] = TypeEntry::Built(p as usize);
            p
        }
        None => std::ptr::null(),
    }
}

/// runtime.resolveTextOff: a method's code at an offset.
pub fn resolve_text_off(off: i32) -> *const u8 {
    if off < 0 {
        return reflect_off(off);
    }
    if off == 0 {
        return std::ptr::null();
    }
    tables().texts.get(off as usize - 1).copied().unwrap_or(0) as *const u8
}

// ---- Names.

fn varint(buf: &mut Vec<u8>, mut n: usize) {
    loop {
        let b = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            buf.push(b);
            return;
        }
        buf.push(b | 0x80);
    }
}

/// abi.NewName: flags, the name's length and bytes, then the tag's.
pub fn new_name(name: &str, tag: impl AsRef<[u8]>, exported: bool, embedded: bool) -> *const u8 {
    let tag = tag.as_ref();
    let mut b = Vec::with_capacity(4 + name.len() + if tag.is_empty() { 0 } else { 3 + tag.len() });
    b.push(0u8);
    if exported {
        b[0] |= 1 << 0;
    }
    if !tag.is_empty() {
        b[0] |= 1 << 1;
    }
    if embedded {
        b[0] |= 1 << 3;
    }
    varint(&mut b, name.len());
    b.extend_from_slice(name.as_bytes());
    if !tag.is_empty() {
        varint(&mut b, tag.len());
        b.extend_from_slice(tag);
    }
    Box::leak(b.into_boxed_slice()).as_ptr()
}

/// An unexported name of another package than its type's: a flag, and
/// after the name the offset of the package's path, which reflect
/// resolves as a type's (pkgPath).
fn foreign_name(name: &str, pkg: &'static str) -> *const u8 {
    static PATHS: Mutex<Option<std::collections::HashMap<&'static str, i32>>> = Mutex::new(None);
    let off = *PATHS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).entry(pkg).or_insert_with(|| add_reflect_off(new_name(pkg, "", false, false)));
    let mut b = vec![1u8 << 2];
    varint(&mut b, name.len());
    b.extend_from_slice(name.as_bytes());
    b.extend_from_slice(&off.to_ne_bytes());
    Box::leak(b.into_boxed_slice()).as_ptr()
}

/// The name and package of a method key, `Name(sig) results` or
/// `path/to/pkg.name(sig) results` for an unexported one.
pub(crate) fn split_key(key: &str) -> (&str, &str) {
    let head = &key[..key.find('(').unwrap_or(key.len())];
    match head.rfind('.') {
        Some(i) => (&head[i + 1..], &head[..i]),
        None => (head, ""),
    }
}

pub(crate) fn compare_keys(a: &str, b: &str) -> std::cmp::Ordering {
    let ((a, of_a), (b, of_b)) = (split_key(a), split_key(b));
    (!of_a.is_empty(), a, of_a).cmp(&(!of_b.is_empty(), b, of_b))
}

fn is_exported(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_uppercase())
}

// ---- Building.

/// A descriptor's abi data, made when first asked for: its state and
/// where it is.
pub struct AbiSlot {
    state: AtomicU8,
    ptr: AtomicPtr<AbiType>,
}

const NONE: u8 = 0;
const BUILDING: u8 = 1;
const BUILT: u8 = 2;

impl AbiSlot {
    pub const fn new() -> AbiSlot {
        AbiSlot { state: AtomicU8::new(NONE), ptr: AtomicPtr::new(std::ptr::null_mut()) }
    }
}

impl Default for AbiSlot {
    fn default() -> Self {
        AbiSlot::new()
    }
}

/// The lock every abi build takes, which the thread that holds it may
/// take again: a type's data points to its parts', which may point back.
struct BuildLock {
    owner: Mutex<Option<ThreadId>>,
    free: Condvar,
}

static BUILD: BuildLock = BuildLock { owner: Mutex::new(None), free: Condvar::new() };

this_thread! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct BuildGuard;

fn build_lock() -> BuildGuard {
    if DEPTH.with(|d| d.get()) == 0 {
        let me = std::thread::current().id();
        let mut o = BUILD.owner.lock().unwrap_or_else(|e| e.into_inner());
        while o.is_some() {
            o = BUILD.free.wait(o).unwrap_or_else(|e| e.into_inner());
        }
        *o = Some(me);
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    BuildGuard
}

impl Drop for BuildGuard {
    fn drop(&mut self) {
        let d = DEPTH.with(|d| {
            d.set(d.get() - 1);
            d.get()
        });
        if d == 0 {
            *BUILD.owner.lock().unwrap_or_else(|e| e.into_inner()) = None;
            BUILD.free.notify_all();
        }
    }
}

impl Type {
    /// The type's abi data.
    #[inline]
    pub fn abi(&'static self) -> &'static AbiType {
        if self.abi.state.load(Ordering::Acquire) == BUILT {
            return unsafe { &*self.abi.ptr.load(Ordering::Acquire) };
        }
        self.build_abi()
    }

    #[cold]
    fn build_abi(&'static self) -> &'static AbiType {
        let _g = build_lock();
        match self.abi.state.load(Ordering::Acquire) {
            // Being built further up this thread's stack: its address is
            // all a part needs.
            BUILT | BUILDING => unsafe { &*self.abi.ptr.load(Ordering::Acquire) },
            _ => {
                let p = allocate(self);
                self.abi.ptr.store(p, Ordering::Release);
                self.abi.state.store(BUILDING, Ordering::Release);
                // SAFETY: allocate made room for this type's data.
                unsafe { fill(self, p) };
                self.abi.state.store(BUILT, Ordering::Release);
                unsafe { &*p }
            }
        }
    }
}

/// Go code holds a type as its abi data; the runtime reads its own
/// descriptor through it.
impl std::ops::Deref for AbiType {
    type Target = Type;
    fn deref(&self) -> &Type {
        self.runtime()
    }
}

impl AbiType {
    /// The runtime descriptor this abi data is of; for a type reflect
    /// made, one made from the abi data (made_descriptor).
    #[inline]
    pub fn runtime(&self) -> &'static Type {
        match self.runtime_opt() {
            Some(t) => t,
            None => made_descriptor(self),
        }
    }

    /// Whether reflect made the type at run time (StructOf, ArrayOf,
    /// PointerTo of such a type): no Rust type is behind it.
    #[inline]
    pub fn made(&self) -> bool {
        self.runtime_opt().is_none()
    }

    /// The type's string, as %T prints it.
    pub fn string(&self) -> String {
        let name = resolve_name_off(self.str_);
        if name.is_null() {
            "?".to_string()
        } else {
            name_text(name)
        }
    }
}

/// The methods of a struct type reflect made, which are its embedded
/// fields', in reflect's order, and the Rust type they take: that of the
/// field at the struct's start, the only one with methods of its own that
/// StructOf takes. reflect gives an interface's methods a body that
/// panics. An unexported name belongs to no package, so no interface's
/// method is it.
fn made_methods(a: &AbiType) -> (Vec<crate::iface::Method>, std::any::TypeId) {
    let (mut methods, mut rust) = (Vec::new(), std::any::TypeId::of::<Made>());
    if a.kind_ & KIND_MASK != Kind::Struct as u8 || a.tflag & TFLAG_UNCOMMON == 0 {
        return (methods, rust);
    }
    // SAFETY: a struct type's data, with the fields reflect gave it.
    let fields = unsafe {
        let s = &*(a as *const AbiType as *const StructType);
        std::slice::from_raw_parts(s.fields.ptr, s.fields.len)
    };
    // SAFETY: an abi name starts with its flags.
    for f in fields.iter().filter(|f| unsafe { *f.name } & 1 << 3 != 0) {
        // SAFETY: a field's type is abi data.
        let t = unsafe { &*f.typ }.runtime();
        if t.kind == Kind::Interface {
            methods.extend(t.imethods.iter().zip(t.itypes).map(|(name, typ)| crate::iface::Method { name, f: crate::iface::Wrapper::new(&EMBEDDED_INTERFACE_METHOD), typ: *typ, bind: |_, _, _| embedded_interface_method() }));
        } else if !t.methods.is_empty() {
            rust = t.rust;
            methods.extend(t.methods.iter().map(|m| crate::iface::Method { name: m.name, f: m.f, typ: m.typ, bind: m.bind }));
        }
    }
    methods.retain(|m| is_exported(split_key(m.name).0));
    (methods, rust)
}

static EMBEDDED_INTERFACE_METHOD: fn() = || embedded_interface_method();

/// reflect's embeddedIfaceMethStub.
#[cold]
pub fn embedded_interface_method() -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("reflect: StructOf does not support methods of embedded interfaces")))
}

fn made_entry(a: &AbiType, i: usize) -> &Method {
    // SAFETY: a type with methods has an uncommon type after its kind's
    // data, and the methods where that says.
    unsafe {
        let u = (a as *const AbiType as *const u8).add(std::mem::size_of::<StructType>()) as *const UncommonType;
        let m = (u as *const u8).add((*u).moff as usize) as *const Method;
        &*m.add(i)
    }
}

pub fn made_method_type(a: &AbiType, i: usize) -> &'static Type {
    // SAFETY: a method's type is a function type's data.
    unsafe { &*resolve_type_off(made_entry(a, i).mtyp) }.runtime()
}

/// The i'th method of a type reflect made, and the type whose method it
/// is; None for an embedded interface's.
pub fn made_method(a: &AbiType, i: usize) -> Option<(&'static Type, &'static crate::iface::Method)> {
    let ifn = made_entry(a, i).ifn;
    method_of_text(resolve_text_off(ifn) as usize).map(|(t, m, _)| (t, m))
}

/// The runtime descriptor of a type reflect made, made once: its name,
/// kind and size from its abi data, its methods, and none of the
/// operations that need a Rust type. Equality and hashing of its values
/// go through the abi data instead (made_equal, made_hash); reflect's own
/// Go code does the rest over the abi data, so the runtime's operations
/// panic, should one be asked of such a value.
#[cold]
fn made_descriptor(a: &AbiType) -> &'static Type {
    static MADE: std::sync::Mutex<Option<std::collections::HashMap<usize, &'static Type>>> = std::sync::Mutex::new(None);
    let key = a as *const AbiType as usize;
    let find = || MADE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).get(&key).copied();
    if let Some(t) = find() {
        return t;
    }
    // Made outside the lock: a field's type may be one reflect made too.
    let (methods, rust) = made_methods(a);
    let kind_num = a.kind_ & KIND_MASK;
    assert!(kind_num <= Kind::UnsafePointer as u8, "go2rust: a type reflect made of kind {kind_num}");
    // SAFETY: Kind is repr(u8), numbered as abi's kinds, checked above.
    let kind: Kind = unsafe { std::mem::transmute::<u8, Kind>(kind_num) };
    let len = if kind == Kind::Array { unsafe { (*(a as *const AbiType as *const ArrayType)).len } } else { 0 };
    let t: &'static Type = Box::leak(Box::new(Type {
        name: Box::leak(a.string().into_boxed_str()),
        named: "",
        pkg_path: "",
        number: "",
        kind,
        given_size: a.size_,
        methods: Box::leak(methods.into_boxed_slice()),
        given_eq: None,
        given_hash: None,
        from_parts: std::sync::OnceLock::new(),
        comparable_by_parts: false,
        zero: made_zero,
        elem: None,
        key: None,
        len,
        fields: &[],
        params: &[],
        results: &[],
        variadic: false,
        itab: false,
        sig: None,
        chan_dir: crate::chan::BOTH,
        imethods: &[],
        itypes: &[],
        rsize: a.size_,
        copy: made_copy,
        boxv: made_boxv,
        as_val: made_as_val,
        rust,
        ops: crate::iface::Ops::Made,
        ptr: None,
        slice_of: None,
        direct: a.tflag & TFLAG_DIRECT_IFACE != 0,
        abi: AbiSlot { state: AtomicU8::new(BUILT), ptr: AtomicPtr::new(a as *const AbiType as *mut AbiType) },
    }));
    MADE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).entry(key).or_insert(t)
}

pub(crate) struct Made;

#[cold]
fn made_op() -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::from_str("go2rust: the runtime cannot do this with a value of a type reflect made")))
}
fn made_zero() -> crate::mem::Gc<crate::iface::Val> {
    made_op()
}
unsafe fn made_copy(_: *mut u8, _: *const u8) {
    made_op()
}
unsafe fn made_boxv(_: *const u8) -> crate::mem::Gc<crate::iface::Val> {
    made_op()
}
unsafe fn made_as_val(_: *const u8) -> &'static crate::iface::Val {
    made_op()
}

/// `==` of two values of a type reflect made, at `p` and `q`: through the
/// equal function reflect gave it, which a type Go cannot compare lacks.
///
/// # Safety
/// `p` and `q` hold values of type `t`.
pub unsafe fn made_equal(t: &AbiType, p: *const u8, q: *const u8) -> bool {
    if t.equal.is_nil() {
        crate::panic::runtime_error(&format!("comparing uncomparable type {}", t.string()))
    }
    (t.equal.get())(UPtr { p: p as *mut u8 }, UPtr { p: q as *mut u8 })
}

/// Hashes the value at `p` of type `t`, as gc's typehash does for a type
/// reflect made: a struct by its fields but blank ones, an array by its
/// elements, a pointer or channel by its address, and a part of a type
/// the runtime describes by that type's hash.
///
/// # Safety
/// `p` holds a value of type `t`.
pub unsafe fn made_hash(t: &AbiType, p: *const u8, mut seed: usize) -> usize {
    if let Some(rt) = t.runtime_opt() {
        return match rt.hash() {
            Some(f) => f(p, seed),
            None => crate::panic::runtime_error(&format!("hash of unhashable type {}", rt.name)),
        };
    }
    let kind = t.kind_ & KIND_MASK;
    if kind == Kind::Struct as u8 {
        let st = &*(t as *const AbiType as *const StructType);
        for i in 0..st.fields.len {
            let f = &*st.fields.ptr.add(i);
            if name_text(f.name) != "_" {
                seed = made_hash(&*f.typ, p.add(f.offset), seed);
            }
        }
    } else if kind == Kind::Array as u8 {
        let at = &*(t as *const AbiType as *const ArrayType);
        let e = &*at.elem;
        for i in 0..at.len {
            seed = made_hash(e, p.add(i * e.size_), seed);
        }
    } else if kind == Kind::Pointer as u8 || kind == Kind::Chan as u8 || kind == Kind::UnsafePointer as u8 {
        seed = crate::iface::hash_at::<usize>(p, seed);
    } else {
        crate::panic::runtime_error(&format!("hash of unhashable type {}", t.string()))
    }
    seed
}

/// A name's text: abi.Name's flags byte, a varint length, the bytes.
pub fn name_text(p: *const u8) -> String {
    // SAFETY: an abi name.
    unsafe {
        let (mut n, mut i, mut shift) = (0usize, 1usize, 0);
        loop {
            let b = *p.add(i);
            n |= ((b & 0x7f) as usize) << shift;
            i += 1;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p.add(i), n)).into_owned()
    }
}

/// Whether the type has an uncommon type: a defined type, or one with
/// methods.
fn uncommon(t: &Type) -> bool {
    !t.named.is_empty() || !t.methods.is_empty()
}

/// The package a type's data is of, which its unexported methods' names
/// belong to unless they say otherwise: a defined type's, or that of the
/// defined type a pointer, slice, array or channel type is made of.
fn package_of(t: &Type) -> &'static str {
    match (t.kind, t.elem) {
        (Kind::Array | Kind::Chan | Kind::Pointer | Kind::Slice, Some(elem)) if t.named.is_empty() && !elem().named.is_empty() => elem().pkg_path,
        _ if t.named.is_empty() => "",
        _ => t.pkg_path,
    }
}

fn methods_of(t: &Type) -> &'static [crate::iface::Method] {
    t.methods
}

/// Room for a type's data, after a word for the descriptor's address.
fn allocate(t: &'static Type) -> *mut AbiType {
    use std::mem::size_of;
    let mut n = kind_size(t.kind);
    if uncommon(t) {
        n += size_of::<UncommonType>() + methods_of(t).len() * size_of::<Method>();
    }
    if t.kind == Kind::Func {
        let s = t.sig();
        n += (s.params.len() + s.results.len()) * size_of::<*const AbiType>();
    }
    let words = 1 + n.div_ceil(8);
    let block = arena::alloc(words * 8) as *mut usize;
    // SAFETY: the arena gave room for the words, zeroed.
    let p = unsafe {
        *block = t as *const Type as usize;
        block.add(1) as *mut AbiType
    };
    LINKS.lock().unwrap_or_else(|e| e.into_inner()).0.push(p as usize);
    p
}

#[macro_export]
macro_rules! type_links {
    ($($(#[$cfg:meta])* $t:ty),* $(,)?) => {
        $crate::linked_entries!("go_types", GO_TYPES_: [fn() -> &'static $crate::Type; { const N: usize = [$($(#[$cfg])* stringify!($t)),*].len(); N }] = [$($(#[$cfg])* <$t as $crate::go::GoType>::go_type),*]);
    };
}

// A type of the runtime's own, so that every program has the section.
crate::type_links![bool];

#[macro_export]
macro_rules! type_lists {
    ($($(#[$cfg:meta])* $list:path),* $(,)?) => {
        $crate::linked_entries!("go_type_lists", GO_TYPE_LISTS_: [fn(&mut $crate::abi::TypeLists); { const N: usize = [$($(#[$cfg])* stringify!($list)),*].len(); N }] = [$($(#[$cfg])* $list),*]);
    };
}

crate::type_lists![no_types];

fn no_types(_: &mut TypeLists) {}

#[derive(Default)]
pub struct TypeLists {
    waiting: Vec<fn(&mut TypeLists)>,
    seen: std::collections::HashSet<usize>,
}

impl TypeLists {
    pub fn describe<T: crate::go::GoType>(&mut self) {
        T::go_type();
    }

    pub fn include(&mut self, list: fn(&mut TypeLists)) {
        if self.seen.insert(list as usize) {
            self.waiting.push(list);
        }
    }
}

/// Describes the types the crates list in the section go_types, the
/// unnamed types each package's code uses (rules' typeLinks), once.
fn describe_linked() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        for f in crate::platform::go_types() {
            f();
        }
        let mut lists = TypeLists::default();
        for list in crate::platform::go_type_lists() {
            lists.include(*list);
        }
        while let Some(list) = lists.waiting.pop() {
            list(&mut lists);
        }
    });
}

/// Every type's abi data the runtime has made, and those sorted by their
/// strings, as of the count of the first.
static LINKS: Mutex<(Vec<usize>, Vec<i32>, usize)> = Mutex::new((Vec::new(), Vec::new(), 0));

/// runtime.typelinks for reflect: the section holding the program's
/// types, and their offsets in it, sorted by their strings, as
/// typesByString searches them. Every type the runtime has described is
/// there, so that reflect finds the program's []T, *T or map[K]V rather
/// than making one of its own.
pub fn typelinks() -> (usize, Vec<i32>) {
    describe_linked();
    for t in crate::go::described() {
        t.abi();
    }
    let base = arena::BASE.load(std::sync::atomic::Ordering::Acquire);
    let mut links = LINKS.lock().unwrap_or_else(|e| e.into_inner());
    if links.2 != links.0.len() {
        let mut all: Vec<(String, i32)> = links.0.iter().map(|&p| (name_text(resolve_name_off(unsafe { (*(p as *const AbiType)).str_ })), (p - base) as i32)).collect();
        all.sort();
        links.1 = all.into_iter().map(|(_, off)| off).collect();
        links.2 = links.0.len();
    }
    (base, links.1.clone())
}

/// Where the runtime's abi data lives: one region, so that whether abi
/// data is the runtime's, with a descriptor before it, or a type reflect
/// made (StructOf, FuncOf and the rest), which no descriptor stands
/// behind, is a range check; and so that reflect finds the program's
/// types in one section (typelinks), as gc lays its types out.
pub(crate) mod arena {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    /// The region's reservation; untouched pages take no memory.
    const RESERVE: usize = 1 << 30;
    /// The collector scans the region as roots, this much at a time as it
    /// fills: abi data points to names, bitmaps and functions on its heap.
    const CHUNK: usize = 1 << 16;

    pub static BASE: AtomicUsize = AtomicUsize::new(0);
    /// The end of what has been given out.
    pub static TOP: AtomicUsize = AtomicUsize::new(0);
    static LOCK: Mutex<usize> = Mutex::new(0);

    /// `n` zeroed bytes, 8-aligned.
    pub fn alloc(n: usize) -> *mut u8 {
        let mut rooted = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut base = BASE.load(Ordering::Acquire);
        if base == 0 {
            let p = crate::platform::reserve(RESERVE);
            assert!(!p.is_null(), "go2rust: cannot reserve room for type data");
            base = p as usize;
            TOP.store(base, Ordering::Release);
            *rooted = base;
            BASE.store(base, Ordering::Release);
        }
        let top = TOP.load(Ordering::Acquire);
        let end = top + n.next_multiple_of(8);
        assert!(end <= base + RESERVE, "go2rust: too much type data");
        while *rooted < end {
            crate::platform::commit(*rooted as *mut u8, CHUNK);
            crate::gc::add_roots(*rooted as *mut u8, (*rooted + CHUNK) as *mut u8);
            *rooted += CHUNK;
        }
        TOP.store(end, Ordering::Release);
        top as *mut u8
    }

    /// Whether `p` is in what the arena has given out.
    #[inline]
    pub fn holds(p: usize) -> bool {
        let base = BASE.load(Ordering::Relaxed);
        p >= base && p < TOP.load(Ordering::Acquire) && base != 0
    }
}

impl AbiType {
    /// The runtime descriptor this abi data is of, or None for a type
    /// reflect made (StructOf, FuncOf and the rest).
    #[inline]
    pub fn runtime_opt(&self) -> Option<&'static Type> {
        arena::holds(self as *const AbiType as usize).then(|| unsafe { *(self as *const AbiType as *const &'static Type).sub(1) })
    }
}

fn hash_name(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

pub const MAP_GROUP_SLOTS: usize = 8;
pub const MAP_MAX_INLINE_BYTES: usize = 128;
pub const MAP_NEED_KEY_UPDATE: u32 = 1 << 0;
pub const MAP_HASH_MIGHT_PANIC: u32 = 1 << 1;
pub const MAP_INDIRECT_KEY: u32 = 1 << 2;
pub const MAP_INDIRECT_ELEM: u32 = 1 << 3;

struct MapGroupLayout {
    group_size: usize,
    slots_off: usize,
    slot_size: usize,
    elem_off: usize,
    flags: u32,
    holds_pointers: bool,
}

fn go_struct_end(unpadded: usize, last_field_size: usize, align: usize) -> usize {
    let end = if unpadded > 0 && last_field_size == 0 { unpadded + 1 } else { unpadded };
    end.next_multiple_of(align)
}

fn key_needs_update_on_overwrite(t: &'static Type) -> bool {
    match t.kind {
        Kind::Invalid | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 | Kind::Interface | Kind::String => true,
        Kind::Array => t.elem.is_some_and(|e| key_needs_update_on_overwrite(e())),
        Kind::Struct => t.fields.iter().any(|f| key_needs_update_on_overwrite((f.typ)())),
        _ => false,
    }
}

fn key_hash_might_panic(t: &'static Type) -> bool {
    match t.kind {
        Kind::Interface => true,
        Kind::Array => t.elem.is_some_and(|e| key_hash_might_panic(e())),
        Kind::Struct => t.fields.iter().any(|f| key_hash_might_panic((f.typ)())),
        _ => false,
    }
}

impl MapGroupLayout {
    fn of(key: &'static Type, elem: &'static Type) -> MapGroupLayout {
        let word = std::mem::size_of::<usize>();
        let indirect_key = key.size() > MAP_MAX_INLINE_BYTES;
        let indirect_elem = elem.size() > MAP_MAX_INLINE_BYTES;
        let (key_size, key_align) = if indirect_key { (word, word) } else { (key.size(), crate::go::go_align(key)) };
        let (elem_size, elem_align) = if indirect_elem { (word, word) } else { (elem.size(), crate::go::go_align(elem)) };
        let slot_align = key_align.max(elem_align);
        let elem_off = key_size.next_multiple_of(elem_align);
        let slot_size = go_struct_end(elem_off + elem_size, elem_size, slot_align);
        let group_align = word.max(slot_align);
        let slots_off = word.next_multiple_of(slot_align);
        let slots_size = MAP_GROUP_SLOTS * slot_size;
        let mut flags = 0;
        if key_needs_update_on_overwrite(key) {
            flags |= MAP_NEED_KEY_UPDATE;
        }
        if key_hash_might_panic(key) {
            flags |= MAP_HASH_MIGHT_PANIC;
        }
        if indirect_key {
            flags |= MAP_INDIRECT_KEY;
        }
        if indirect_elem {
            flags |= MAP_INDIRECT_ELEM;
        }
        MapGroupLayout {
            group_size: go_struct_end(slots_off + slots_size, slots_size, group_align),
            slots_off,
            slot_size,
            elem_off,
            flags,
            holds_pointers: indirect_key || indirect_elem || crate::go::has_pointers(key) || crate::go::has_pointers(elem),
        }
    }

    fn group_type(&self) -> *const AbiType {
        Box::leak(Box::new(AbiType {
            size_: self.group_size,
            ptr_bytes: if self.holds_pointers { self.group_size } else { 0 },
            hash_: 0,
            tflag: 0,
            align_: 8,
            field_align_: 8,
            kind_: Kind::Struct as u8,
            equal: crate::mem::Zero::zero(),
            gcdata: std::ptr::null(),
            str_: 0,
            ptr_to_this: 0,
        }))
    }
}

fn abi_of(f: fn() -> &'static Type) -> *const AbiType {
    f().abi()
}

const POINTER_SIZE: usize = std::mem::size_of::<usize>();
const MAX_PTRMASK_BYTES: usize = 16;

#[derive(Default)]
struct PointerMask {
    ptr_bytes: usize,
    bits: u128,
}

impl PointerMask {
    fn of(t: &'static Type) -> Self {
        match t.kind {
            Kind::Pointer | Kind::Chan | Kind::Map | Kind::Func | Kind::UnsafePointer | Kind::String | Kind::Slice => Self { ptr_bytes: POINTER_SIZE, bits: 1 },
            Kind::Interface => Self { ptr_bytes: 2 * POINTER_SIZE, bits: 2 },
            Kind::Array => {
                if t.len == 0 {
                    return Self::default();
                }
                let elem = t.elem.expect("array descriptor without element")();
                let part = Self::of(elem);
                if part.ptr_bytes == 0 {
                    return Self::default();
                }
                let mut mask = Self { ptr_bytes: (t.len - 1) * elem.size() + part.ptr_bytes, bits: 0 };
                if !mask.on_demand() {
                    for i in 0..t.len {
                        mask.bits |= part.bits << (i * elem.size() / POINTER_SIZE);
                    }
                }
                mask
            }
            Kind::Struct => {
                let mut mask = Self::default();
                for field in t.fields {
                    let part = Self::of((field.typ)());
                    if part.ptr_bytes != 0 {
                        mask.ptr_bytes = mask.ptr_bytes.max(field.offset + part.ptr_bytes);
                        if !mask.on_demand() {
                            mask.bits |= part.bits << (field.offset / POINTER_SIZE);
                        }
                    }
                }
                mask
            }
            Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64
            | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr
            | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 => Self::default(),
            Kind::Invalid => panic!("go2rust: invalid type in pointer mask"),
        }
    }

    fn on_demand(&self) -> bool {
        self.ptr_bytes > MAX_PTRMASK_BYTES * 8 * POINTER_SIZE
    }

    fn gc_data(&self, tflag: &mut u8) -> *const u8 {
        if self.ptr_bytes == 0 {
            return std::ptr::null();
        }
        if self.on_demand() {
            *tflag |= TFLAG_GC_MASK_ON_DEMAND;
            return Box::into_raw(Box::new(0usize)).cast();
        }
        Box::into_raw(Box::new(self.bits.to_le())).cast()
    }
}

fn regular_memory(t: &'static Type) -> bool {
    match t.kind {
        Kind::Bool
        | Kind::Int
        | Kind::Int8
        | Kind::Int16
        | Kind::Int32
        | Kind::Int64
        | Kind::Uint
        | Kind::Uint8
        | Kind::Uint16
        | Kind::Uint32
        | Kind::Uint64
        | Kind::Uintptr
        | Kind::Pointer
        | Kind::Chan
        | Kind::UnsafePointer => true,
        Kind::Array => t.elem.is_some_and(|e| regular_memory(e()) || t.len == 0 && e().eq().is_some()),
        Kind::Struct => {
            let ends = t.fields.iter().skip(1).map(|f| f.offset).chain([t.size()]);
            let packed = t.fields.iter().zip(ends).all(|(f, end)| f.offset + (f.typ)().size() == end);
            packed && (t.size() == 0 || !t.fields.is_empty()) && t.fields.iter().all(|f| f.name != "_" && regular_memory((f.typ)()))
        }
        Kind::Invalid | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 | Kind::Func | Kind::Interface | Kind::Map | Kind::Slice | Kind::String => false,
    }
}

/// Writes a type's data where allocate made room.
unsafe fn fill(t: &'static Type, p: *mut AbiType) {
    let mut tflag = 0;
    if !t.named.is_empty() {
        tflag |= TFLAG_NAMED;
    }
    if uncommon(t) {
        tflag |= TFLAG_UNCOMMON;
    }
    if regular_memory(t) {
        tflag |= TFLAG_REGULAR_MEMORY;
    }
    if t.direct {
        tflag |= TFLAG_DIRECT_IFACE;
    }
    let align = crate::go::go_align(t) as u8;
    let equal = match t.eq() {
        Some(eq) => Func::from(move |a: UPtr, b: UPtr| unsafe { eq(a.p, b.p) }),
        None => crate::mem::Zero::zero(),
    };
    let mask = PointerMask::of(t);
    let gcdata = mask.gc_data(&mut tflag);
    p.write(AbiType {
        size_: t.size(),
        ptr_bytes: mask.ptr_bytes,
        hash_: hash_name(t.name),
        tflag,
        align_: align,
        field_align_: align,
        kind_: t.kind as u8,
        equal,
        gcdata,
        str_: name_off(new_name(t.name, "", false, false)),
        ptr_to_this: t.ptr.map_or(0, |p| lazy_type_off(p.typ)),
    });
    let base = p as *mut u8;
    match t.kind {
        Kind::Array => {
            let a = p as *mut ArrayType;
            (*a).elem = t.elem.map_or(std::ptr::null(), abi_of);
            (*a).slice = t.slice_of.map_or(std::ptr::null(), abi_of);
            (*a).len = t.len;
        }
        Kind::Chan => {
            let c = p as *mut ChanType;
            (*c).elem = t.elem.map_or(std::ptr::null(), abi_of);
            (*c).dir = t.chan_dir as isize;
        }
        Kind::Func => {
            let f = p as *mut FuncType;
            let s = t.sig();
            (*f).in_count = s.params.len() as u16;
            (*f).out_count = s.results.len() as u16 | if s.variadic { 1 << 15 } else { 0 };
        }
        Kind::Interface => {
            let i = p as *mut InterfaceType;
            (*i).pkg_path = new_name(t.pkg_path, "", false, false);
            let mut ms = Vec::with_capacity(t.imethods.len());
            for (k, key) in t.imethods.iter().enumerate() {
                let typ = t.itypes.get(k).map_or(0, |f| lazy_type_off(*f));
                ms.push(Imethod { name: method_name_off(key, t.pkg_path), typ });
            }
            let ms = Box::leak(ms.into_boxed_slice());
            (*i).methods = RawSlice { ptr: ms.as_ptr(), len: ms.len(), cap: ms.len() };
        }
        Kind::Map => {
            let m = p as *mut MapType;
            (*m).key = t.key.map_or(std::ptr::null(), abi_of);
            (*m).elem = t.elem.map_or(std::ptr::null(), abi_of);
            if let Some(hash) = t.key.and_then(|k| k().hash()) {
                (*m).hasher = Func::from(move |key: UPtr, seed: usize| unsafe { hash(key.p, seed) });
            }
            if let (Some(k), Some(e)) = (t.key, t.elem) {
                let layout = MapGroupLayout::of(k(), e());
                (*m).group = layout.group_type();
                (*m).group_size = layout.group_size;
                (*m).keys_off = layout.slots_off;
                (*m).key_stride = layout.slot_size;
                (*m).elems_off = layout.slots_off + layout.elem_off;
                (*m).elem_stride = layout.slot_size;
                (*m).elem_off = layout.elem_off;
                (*m).flags = layout.flags;
            }
        }
        Kind::Pointer => {
            (*(p as *mut PtrType)).elem = t.elem.map_or(std::ptr::null(), abi_of);
        }
        Kind::Slice => {
            (*(p as *mut SliceType)).elem = t.elem.map_or(std::ptr::null(), abi_of);
        }
        Kind::Struct => {
            let s = p as *mut StructType;
            (*s).pkg_path = new_name(t.fields_package(), "", false, false);
            let fs: Vec<StructField> = t
                .fields
                .iter()
                .map(|f| StructField { name: new_name(f.name, f.tag, f.pkg.is_empty(), f.embedded), typ: (f.typ)().abi(), offset: f.offset })
                .collect();
            let fs = Box::leak(fs.into_boxed_slice());
            (*s).fields = RawSlice { ptr: fs.as_ptr(), len: fs.len(), cap: fs.len() };
        }
        _ => {}
    }
    let mut at = kind_size(t.kind);
    let signature: Vec<*const AbiType> = match t.kind {
        Kind::Func => t.sig().params.iter().chain(t.sig().results).map(|x| std::ptr::from_ref(x.abi())).collect(),
        _ => Vec::new(),
    };
    if uncommon(t) {
        let u = base.add(at) as *mut UncommonType;
        let ms = methods_of(t);
        let moff = std::mem::size_of::<UncommonType>() + std::mem::size_of_val(&signature[..]);
        let xcount = ms.iter().filter(|m| is_exported(split_key(m.name).0)).count();
        u.write(UncommonType {
            pkg_path: name_off(new_name(package_of(t), "", false, false)),
            mcount: ms.len() as u16,
            xcount: xcount as u16,
            moff: moff as u32,
            unused: 0,
        });
        let mp = base.add(at + moff) as *mut Method;
        for (k, m) in ms.iter().enumerate() {
            let code = m as *const crate::iface::Method as *const u8;
            METHOD_OWNERS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(code as usize, t as *const Type as usize);
            mp.add(k).write(Method {
                name: method_name_off(m.name, package_of(t)),
                mtyp: lazy_type_off(m.typ),
                // The interface convention's entry takes the receiver as one
                // word; the method expression's takes it as an argument of
                // its type. The entry's address, and one past it, stand for
                // the two (method_of_text).
                ifn: text_off(code),
                tfn: text_off(code.wrapping_add(1)),
            });
        }
        at += std::mem::size_of::<UncommonType>();
    }
    std::ptr::copy_nonoverlapping(signature.as_ptr(), base.add(at) as *mut *const AbiType, signature.len());
}

// ---- Itabs.

/// `abi.ITab`: an interface type, a dynamic type that implements it, the
/// dynamic type's hash, and its methods in the interface's order, the
/// sorted order `Type::imethods` keeps. A non-empty interface value's
/// first word points to one. `Fun` has as many words as the interface
/// has methods; each is the address of the dynamic type's `Method` entry
/// (crate::iface::Method).
#[repr(C)]
pub struct ITab {
    pub inter: *const InterfaceType,
    pub typ: *const AbiType,
    pub hash: u32,
    pub fun: [usize; 1],
}

unsafe impl Send for ITab {}
unsafe impl Sync for ITab {}

/// The itabs built so far, as gc's itabTable keeps them: an open-addressed
/// table of itab addresses, read without a lock, since every interface
/// conversion looks one up. An itab whose first method word is 0 records
/// a type that lacks one of the interface's methods.
struct ItabTable {
    mask: usize,
    entries: Box<[AtomicPtr<ITab>]>,
}

static ITABS: AtomicPtr<ItabTable> = AtomicPtr::new(std::ptr::null_mut());

/// Held to add an itab; counts the itabs in the table.
static ITABS_ADD: Mutex<usize> = Mutex::new(0);

impl ItabTable {
    fn new(size: usize) -> &'static ItabTable {
        let entries = (0..size).map(|_| AtomicPtr::new(std::ptr::null_mut())).collect();
        Box::leak(Box::new(ItabTable { mask: size - 1, entries }))
    }

    /// The itab of `inter` and `t` in this table, probing as gc's find
    /// does from the pair's hash.
    fn find(&self, inter: &'static Type, t: &'static Type) -> Option<&'static ITab> {
        let mut h = itab_hash(inter, t) & self.mask;
        let mut step = 1;
        loop {
            let p = self.entries[h].load(Ordering::Acquire);
            if p.is_null() {
                return None;
            }
            // SAFETY: an entry holds a leaked itab once it is set.
            let tab = unsafe { &*p };
            if std::ptr::eq(tab.inter.cast::<AbiType>(), inter.abi.ptr.load(Ordering::Acquire)) && std::ptr::eq(tab.typ, t.abi.ptr.load(Ordering::Acquire)) {
                return Some(tab);
            }
            h = (h + step) & self.mask;
            step += 1;
        }
    }

    /// Puts tab in the first free entry of its probe sequence. The caller
    /// holds ITABS_ADD and made sure the table has room.
    fn add(&self, tab: &'static ITab) {
        let mut h = itab_hash(tab.inter(), tab.dyn_type()) & self.mask;
        let mut step = 1;
        while !self.entries[h].load(Ordering::Relaxed).is_null() {
            h = (h + step) & self.mask;
            step += 1;
        }
        self.entries[h].store(tab as *const ITab as *mut ITab, Ordering::Release);
    }
}

fn itab_hash(inter: &'static Type, t: &'static Type) -> usize {
    let x = (inter as *const Type as usize).rotate_left(17) ^ (t as *const Type as usize);
    (x.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 16) as usize
}

/// The itab of the dynamic type `t` for the interface type `inter`, built
/// when first asked for; none when `t` lacks one of `inter`'s methods.
#[inline]
pub fn itab(inter: &'static Type, t: &'static Type) -> Option<&'static ITab> {
    let table = ITABS.load(Ordering::Acquire);
    if !table.is_null() {
        // SAFETY: a published table is leaked, never freed.
        if let Some(tab) = unsafe { &*table }.find(inter, t) {
            return tab.implemented();
        }
    }
    build_itab(inter, t)
}

#[cold]
fn build_itab(inter: &'static Type, t: &'static Type) -> Option<&'static ITab> {
    assert!(!inter.imethods.is_empty(), "go2rust: an itab of the empty interface {}", inter.name);
    // Built outside the table's lock: building abi data may ask for
    // other itabs.
    let mut fun = Vec::with_capacity(inter.imethods.len());
    let lacks = t.is_made() && t.missing(inter).is_some();
    if lacks {
        fun.push(0);
    }
    for (k, m) in inter.imethods.iter().enumerate().filter(|_| !lacks) {
        match t.method_for(m, inter.itypes.get(k).copied()) {
            Some(e) => fun.push(e as *const crate::iface::Method as usize),
            None => {
                fun = vec![0];
                break;
            }
        }
    }
    let at = t.abi();
    let mut words = vec![inter.abi() as *const AbiType as usize, at as *const AbiType as usize, at.hash_ as usize];
    words.extend(fun);
    // SAFETY: the words are laid out as ITab, with at least one Fun word.
    let built: &'static ITab = unsafe { &*(Box::leak(words.into_boxed_slice()).as_ptr() as *const ITab) };
    let mut count = ITABS_ADD.lock().unwrap_or_else(|e| e.into_inner());
    let mut table = ITABS.load(Ordering::Acquire);
    // Another thread may have added it meanwhile: the first one stays.
    if !table.is_null() {
        if let Some(tab) = unsafe { &*table }.find(inter, t) {
            return tab.implemented();
        }
    }
    // Grown at three quarters full, as gc's is: into a new table twice the
    // size, which readers of the old one see once it is published.
    let size = if table.is_null() { 0 } else { unsafe { &*table }.mask + 1 };
    if 4 * (*count + 1) > 3 * size {
        let bigger = ItabTable::new((2 * size).max(512));
        if !table.is_null() {
            for e in unsafe { &*table }.entries.iter() {
                let p = e.load(Ordering::Relaxed);
                if !p.is_null() {
                    bigger.add(unsafe { &*p });
                }
            }
        }
        table = bigger as *const ItabTable as *mut ItabTable;
        ITABS.store(table, Ordering::Release);
    }
    unsafe { &*table }.add(built);
    *count += 1;
    built.implemented()
}

impl ITab {
    fn implemented(&'static self) -> Option<&'static Self> {
        (self.fun[0] != 0).then_some(self)
    }

    /// The interface type.
    pub fn inter(&self) -> &'static Type {
        unsafe { (*(self.inter as *const AbiType)).runtime() }
    }

    /// The dynamic type.
    #[inline]
    pub fn dyn_type(&self) -> &'static Type {
        unsafe { (*self.typ).runtime() }
    }

    /// The dynamic type's method for the interface's `i`th method.
    #[inline]
    pub fn method(&self, i: usize) -> &'static crate::iface::Method {
        debug_assert!(i < self.inter().imethods.len(), "go2rust: an itab's method {i} out of range");
        unsafe { &*(*self.fun.as_ptr().add(i) as *const crate::iface::Method) }
    }
}
