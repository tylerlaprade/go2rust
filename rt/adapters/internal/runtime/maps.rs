use crate::{Iter, Map};
use go_internal_abi as abi;
use gort::abi::MapType;
use gort::map::MapRuntime;
use gort::{Ptr, UPtr, Uintptr};

const GO_MAX_ALLOC: Uintptr = Uintptr(1 << 48);

trait NewMap<Args> {
    fn new_map(self, typ: Ptr<abi::MapType>, hint: Uintptr, m: Ptr<Map>);
}

impl<F: Fn(Ptr<abi::MapType>, Uintptr, Ptr<Map>) -> Ptr<Map>> NewMap<(Ptr<abi::MapType>, Uintptr, Ptr<Map>)> for F {
    fn new_map(self, typ: Ptr<abi::MapType>, hint: Uintptr, m: Ptr<Map>) {
        self(typ, hint, m);
    }
}

impl<F: Fn(Ptr<abi::MapType>, Uintptr, Ptr<Map>, Uintptr) -> Ptr<Map>> NewMap<(Ptr<abi::MapType>, Uintptr, Ptr<Map>, Uintptr)> for F {
    fn new_map(self, typ: Ptr<abi::MapType>, hint: Uintptr, m: Ptr<Map>) {
        self(typ, hint, m, GO_MAX_ALLOC);
    }
}

const _: () = assert!(std::mem::align_of::<Map>() <= std::mem::align_of::<usize>());
const _: () = assert!(std::mem::align_of::<Iter>() <= std::mem::align_of::<usize>());


macro_rules! same_layout {
    ($go:ident, $ours:ident, $($field:ident $our_field:ident),*) => {
        const _: () = {
            assert!(std::mem::size_of::<abi::$go>() == std::mem::size_of::<gort::abi::$ours>());
            $(assert!(std::mem::offset_of!(abi::$go, $field) == std::mem::offset_of!(gort::abi::$ours, $our_field));)*
            let _ = |t: abi::$go| {
                let abi::$go { $($field: _),* } = t;
            };
        };
    };
    ($go:ident, $ours:ident, $($field:ident $our_field:ident),*; then $rest:ident) => {
        const _: () = {
            assert!(std::mem::size_of::<abi::$go>() == std::mem::size_of::<gort::abi::$ours>());
            $(assert!(std::mem::offset_of!(abi::$go, $field) == std::mem::offset_of!(gort::abi::$ours, $our_field));)*
            let end = 0 $(+ size_of_field(|t: &abi::$go| &raw const t.$field))*;
            assert!(end == std::mem::offset_of!(gort::abi::$ours, $rest));
        };
    };
}

const fn size_of_field<T, F>(_: fn(&T) -> *const F) -> usize {
    std::mem::size_of::<F>()
}

same_layout!(Type, AbiType, Size___ size_, PtrBytes ptr_bytes, Hash hash_, TFlag tflag, Align___ align_, FieldAlign___ field_align_, Kind___ kind_, Equal equal, GCData gcdata, Str str_, PtrToThis ptr_to_this);
same_layout!(UncommonType, UncommonType, PkgPath pkg_path, Mcount mcount, Xcount xcount, Moff moff; then unused);
same_layout!(Method, Method, Name name, Mtyp mtyp, Ifn ifn, Tfn tfn);
same_layout!(Imethod, Imethod, Name name, Typ typ);
same_layout!(ArrayType, ArrayType, Type t, Elem elem, Slice slice, Len len);
same_layout!(ChanType, ChanType, Type t, Elem elem, Dir dir);
same_layout!(FuncType, FuncType, Type t, InCount in_count, OutCount out_count);
same_layout!(InterfaceType, InterfaceType, Type t, PkgPath pkg_path, Methods methods);
same_layout!(MapType, MapType, Type t, Key key, Elem elem, Group group, Hasher hasher, GroupSize group_size, KeysOff keys_off, KeyStride key_stride, ElemsOff elems_off, ElemStride elem_stride, ElemOff elem_off, Flags flags);
same_layout!(PtrType, PtrType, Type t, Elem elem);
same_layout!(SliceType, SliceType, Type t, Elem elem);
same_layout!(StructField, StructField, Name name, Typ typ, Offset offset);
same_layout!(StructType, StructType, Type t, PkgPath pkg_path, Fields fields);

const _: () = {
    assert!(abi::TFlagUncommon.0 == gort::abi::TFLAG_UNCOMMON);
    assert!(abi::TFlagNamed.0 == gort::abi::TFLAG_NAMED);
    assert!(abi::TFlagRegularMemory.0 == gort::abi::TFLAG_REGULAR_MEMORY);
    assert!(abi::TFlagDirectIface.0 == gort::abi::TFLAG_DIRECT_IFACE);
    assert!(abi::MapNeedKeyUpdate as u32 == gort::abi::MAP_NEED_KEY_UPDATE);
    assert!(abi::MapHashMightPanic as u32 == gort::abi::MAP_HASH_MIGHT_PANIC);
    assert!(abi::MapIndirectKey as u32 == gort::abi::MAP_INDIRECT_KEY);
    assert!(abi::MapIndirectElem as u32 == gort::abi::MAP_INDIRECT_ELEM);
    assert!(abi::MapGroupSlots as usize == gort::abi::MAP_GROUP_SLOTS);
    assert!(abi::MapMaxKeyBytes as usize == gort::abi::MAP_MAX_INLINE_BYTES);
    assert!(abi::MapMaxElemBytes as usize == gort::abi::MAP_MAX_INLINE_BYTES);
};

fn map_type(typ: *const MapType) -> Ptr<abi::MapType> {
    Ptr::from_raw(typ as *mut abi::MapType)
}

fn map(m: *mut u8) -> Ptr<Map> {
    Ptr::from_raw(m as *mut Map)
}

fn key(k: *const u8) -> UPtr {
    UPtr { p: k as *mut u8 }
}

fn iter(it: *mut u8) -> Ptr<Iter> {
    Ptr::from_raw(it as *mut Iter)
}

unsafe fn init(typ: *const MapType, hint: usize, m: *mut u8) {
    crate::NewMap.new_map(map_type(typ), Uintptr(hint), map(m));
}

unsafe fn get(typ: *const MapType, m: *mut u8, k: *const u8) -> *const u8 {
    let (elem, found) = crate::runtime_mapaccess2(map_type(typ), map(m), key(k));
    if found {
        elem.p
    } else {
        std::ptr::null()
    }
}

unsafe fn assign(typ: *const MapType, m: *mut u8, k: *const u8) -> *mut u8 {
    crate::runtime_mapassign(map_type(typ), map(m), key(k)).p
}

unsafe fn delete(typ: *const MapType, m: *mut u8, k: *const u8) {
    Map::Delete(map(m), map_type(typ), key(k))
}

unsafe fn clear(typ: *const MapType, m: *mut u8) {
    Map::Clear(map(m), map_type(typ))
}

unsafe fn iter_init(it: *mut u8, typ: *const MapType, m: *mut u8) {
    Iter::Init(iter(it), map_type(typ), map(m))
}

unsafe fn iter_next(it: *mut u8) -> (*const u8, *const u8) {
    let it = iter(it);
    Iter::Next(it);
    (Iter::Key(it).p as *const u8, Iter::Elem(it).p as *const u8)
}

unsafe fn memhash(p: *const u8, seed: usize, len: usize) -> usize {
    crate::MemHash(key(p), Uintptr(seed), Uintptr(len)).0
}

static RUNTIME: MapRuntime = MapRuntime {
    map_size: std::mem::size_of::<Map>(),
    iter_size: std::mem::size_of::<Iter>(),
    init,
    get,
    assign,
    delete,
    clear,
    iter_init,
    iter_next,
    memhash,
};

pub fn install() {
    crate::AlgInit();
    gort::map::install(&RUNTIME)
}
