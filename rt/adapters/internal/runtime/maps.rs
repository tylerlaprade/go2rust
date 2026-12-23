use crate::{Iter, Map_};
use go_internal_abi as abi;
use gort::abi::MapType;
use gort::map::MapRuntime;
use gort::{Ptr, UPtr};

const GO_MAX_ALLOC: usize = 1 << 48;

const _: () = assert!(std::mem::align_of::<Map_>() <= std::mem::align_of::<usize>());
const _: () = assert!(std::mem::align_of::<Iter>() <= std::mem::align_of::<usize>());

#[cfg(not(go127))]
use abi::SwissMapType as GoMapType;
#[cfg(go127)]
use abi::MapType as GoMapType;

#[cfg(go127)]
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
}

#[cfg(go127)]
same_layout!(Type, AbiType, Size___ size_, PtrBytes ptr_bytes, Hash_ hash_, TFlag tflag, Align___ align_, FieldAlign___ field_align_, Kind___ kind_, Equal equal, GCData gcdata, Str str_, PtrToThis ptr_to_this);
#[cfg(go127)]
same_layout!(UncommonType, UncommonType, PkgPath pkg_path, Mcount mcount, Xcount xcount, Moff moff, _blank4 unused);
#[cfg(go127)]
same_layout!(Method, Method, Name name, Mtyp mtyp, Ifn ifn, Tfn tfn);
#[cfg(go127)]
same_layout!(Imethod, Imethod, Name name, Typ typ);
#[cfg(go127)]
same_layout!(ArrayType, ArrayType, Type t, Elem elem, Slice_ slice, Len len);
#[cfg(go127)]
same_layout!(ChanType, ChanType, Type t, Elem elem, Dir dir);
#[cfg(go127)]
same_layout!(FuncType, FuncType, Type t, InCount in_count, OutCount out_count);
#[cfg(go127)]
same_layout!(InterfaceType, InterfaceType, Type t, PkgPath pkg_path, Methods methods);
#[cfg(go127)]
same_layout!(MapType, MapType, Type t, Key key, Elem elem, Group group, Hasher hasher, GroupSize group_size, KeysOff keys_off, KeyStride key_stride, ElemsOff elems_off, ElemStride elem_stride, ElemOff elem_off, Flags flags);
#[cfg(go127)]
same_layout!(PtrType, PtrType, Type t, Elem elem);
#[cfg(go127)]
same_layout!(SliceType, SliceType, Type t, Elem elem);
#[cfg(go127)]
same_layout!(StructField, StructField, Name name, Typ typ, Offset offset);
#[cfg(go127)]
same_layout!(StructType, StructType, Type t, PkgPath pkg_path, Fields fields);

#[cfg(go127)]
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

fn map_type(typ: *const MapType) -> Ptr<GoMapType> {
    Ptr::from_raw(typ as *mut GoMapType)
}

fn map(m: *mut u8) -> Ptr<Map_> {
    Ptr::from_raw(m as *mut Map_)
}

fn key(k: *const u8) -> UPtr {
    UPtr { p: k as *mut u8 }
}

fn iter(it: *mut u8) -> Ptr<Iter> {
    Ptr::from_raw(it as *mut Iter)
}

unsafe fn init(typ: *const MapType, hint: usize, m: *mut u8) {
    crate::NewMap(map_type(typ), hint, map(m), GO_MAX_ALLOC);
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
    Map_::Delete(map(m), map_type(typ), key(k))
}

unsafe fn clear(typ: *const MapType, m: *mut u8) {
    Map_::Clear(map(m), map_type(typ))
}

unsafe fn iter_init(it: *mut u8, typ: *const MapType, m: *mut u8) {
    Iter::Init(iter(it), map_type(typ), map(m))
}

unsafe fn iter_next(it: *mut u8) -> (*const u8, *const u8) {
    let it = iter(it);
    Iter::Next(it);
    (Iter::Key(it).p as *const u8, Iter::Elem(it).p as *const u8)
}

#[cfg(go127)]
unsafe fn memhash(p: *const u8, seed: usize, len: usize) -> usize {
    crate::MemHash(key(p), seed, len)
}

static RUNTIME: MapRuntime = MapRuntime {
    map_size: std::mem::size_of::<Map_>(),
    iter_size: std::mem::size_of::<Iter>(),
    init,
    get,
    assign,
    delete,
    clear,
    iter_init,
    iter_next,
    #[cfg(go127)]
    memhash,
};

pub fn install() {
    #[cfg(go127)]
    crate::AlgInit();
    gort::map::install(&RUNTIME)
}
