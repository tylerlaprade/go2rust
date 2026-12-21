use crate::{Iter, Map_};
use go_internal_abi as abi;
use gort::abi::MapType;
use gort::map::MapRuntime;
use gort::{Ptr, UPtr};

const GO_MAX_ALLOC: usize = 1 << 48;

const _: () = assert!(std::mem::align_of::<Map_>() <= std::mem::align_of::<usize>());
const _: () = assert!(std::mem::align_of::<Iter>() <= std::mem::align_of::<usize>());

fn map_type(typ: *const MapType) -> Ptr<abi::SwissMapType> {
    Ptr::from_raw(typ as *mut abi::SwissMapType)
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
};

pub fn install() {
    gort::map::install(&RUNTIME)
}
