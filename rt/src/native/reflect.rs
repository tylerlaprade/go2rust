//! reflect's functions declared without a body: what Go's runtime gives
//! the reflect translated from its source, over the runtime's
//! descriptors (crate::iface::Type, reached from their abi data), maps,
//! channels and function values. Pointers to values are addresses of
//! memory laid out as Go lays the type out, as the runtime's values are.

use crate::types::Uintptr;
use crate::abi::AbiType;
use crate::iface::{Iface, Ops, Type, Val};
use crate::mem::{Gc, Ptr, UPtr};
use crate::slice::Slice;
use crate::string::GoString;

/// A type's abi data, from a pointer to the translated internal/abi's
/// Type, which has AbiType's layout. A value's memory needs only this:
/// its size, and that its zero value is zero bytes.
fn abi<T>(t: Ptr<T>) -> &'static AbiType {
    // SAFETY: the pointer is a type's abi data.
    unsafe { &*(t.raw() as *const AbiType) }
}

/// The runtime descriptor of a type, for what its abi data does not tell:
/// a map's, a channel's or a function's operations. A type reflect made
/// has none.
fn desc<T>(t: Ptr<T>) -> &'static Type {
    let a = abi(t);
    match a.runtime_opt() {
        Some(t) => t,
        None => crate::panic::go_panic(Iface::new(GoString::from_vec(format!("go2rust: reflect cannot use a type it made here: {}", type_string(a)).into_bytes()))),
    }
}

/// A type's string, from its abi data.
pub(super) fn type_string(a: &'static AbiType) -> String {
    let p = crate::abi::resolve_name_off(a.str_);
    if p.is_null() {
        return "?".to_string();
    }
    crate::abi::name_text(p)
}

fn uptr(p: *const u8) -> UPtr {
    UPtr { p: p as *mut u8 }
}

/// The address of a boxed value's bytes.
fn bytes_of(v: Gc<Val>) -> UPtr {
    uptr(Gc::as_ptr(&v) as *const u8)
}

/// `size` zeroed bytes on the collector's heap, which a value of any type
/// laid out there may hold.
fn zeroed(size: usize) -> UPtr {
    if size == 0 {
        // As gc's zerobase: any address that is not nil.
        return uptr(std::ptr::NonNull::<u64>::dangling().as_ptr() as *const u8);
    }
    let layout = std::alloc::Layout::from_size_align(size, 16).expect("go2rust: an allocation too large");
    // SAFETY: the size is not zero; the collector frees the memory.
    uptr(unsafe { std::alloc::alloc_zeroed(layout) })
}

/// unsafeheader.Slice's layout.
#[repr(C)]
#[derive(Clone, Copy)]
struct RawSlice {
    data: UPtr,
    len: isize,
    cap: isize,
}

fn raw<S>(s: &S) -> RawSlice {
    assert_eq!(std::mem::size_of::<S>(), std::mem::size_of::<RawSlice>());
    // SAFETY: S is unsafeheader.Slice, laid out as RawSlice.
    unsafe { std::mem::transmute_copy(s) }
}

fn from_raw<S>(r: RawSlice) -> S {
    assert_eq!(std::mem::size_of::<S>(), std::mem::size_of::<RawSlice>());
    // SAFETY: as raw.
    unsafe { std::mem::transmute_copy(&r) }
}

// ---- Values.

/// A new zero value of a type.
pub fn unsafe_New<T>(t: Ptr<T>) -> UPtr {
    zeroed(abi(t).size_)
}

/// A new array of `n` zero values of a type.
pub fn unsafe_NewArray<T>(t: Ptr<T>, n: isize) -> UPtr {
    let size = abi(t).size_.checked_mul(n.max(0) as usize).expect("reflect: array too large");
    zeroed(size)
}

/// Copies a value of type `t` from `src` to `dst`.
pub fn typedmemmove<T>(t: Ptr<T>, dst: UPtr, src: UPtr) {
    // SAFETY: both addresses hold values of the type, which are bytes as
    // the runtime's values are.
    unsafe { std::ptr::copy(src.p, dst.p, abi(t).size_) }
}

/// Sets the value of type `t` at `ptr` to its zero value.
pub fn typedmemclr<T>(t: Ptr<T>, ptr: UPtr) {
    // SAFETY: the address holds a value of the type, whose zero value is
    // zero bytes.
    unsafe { std::ptr::write_bytes(ptr.p, 0, abi(t).size_) }
}

pub fn typedmemclrpartial<T>(_t: Ptr<T>, ptr: UPtr, Uintptr(off): Uintptr, Uintptr(size): Uintptr) {
    // SAFETY: as typedmemclr, for part of the value.
    unsafe { std::ptr::write_bytes(ptr.p.add(off), 0, size) }
}

pub fn typedarrayclear<T>(elem: Ptr<T>, ptr: UPtr, len: isize) {
    // SAFETY: as typedmemclr, for `len` elements.
    unsafe { std::ptr::write_bytes(ptr.p, 0, abi(elem).size_ * len.max(0) as usize) }
}

/// Copies min(len(dst), len(src)) elements of type `t`.
pub fn typedslicecopy<T, S>(t: Ptr<T>, dst: S, src: S) -> isize {
    let (d, s) = (raw(&dst), raw(&src));
    let n = d.len.min(s.len).max(0);
    // SAFETY: the slices hold elements of the type; they may overlap.
    unsafe { std::ptr::copy(s.data.p, d.data.p, n as usize * abi(t).size_) };
    n
}

pub fn memmove(dst: UPtr, src: UPtr, Uintptr(size): Uintptr) {
    // SAFETY: reflect's addresses hold `size` bytes.
    unsafe { std::ptr::copy(src.p, dst.p, size) }
}

/// A slice with room for `num` more elements of type `t`, with old's
/// length and elements, as runtime.reflect_growslice grows it.
pub fn growslice<T, S>(t: Ptr<T>, old: S, num: isize) -> S {
    let et = abi(t);
    let o = raw(&old);
    let want = o.len as usize + num.max(0) as usize;
    let cap = crate::slice::grow_cap(want, o.cap as usize, et.size_, et.ptr_bytes == 0).max(want);
    let data = zeroed(cap * et.size_);
    // SAFETY: the old array, then zero values, in a new backing array.
    unsafe { std::ptr::copy_nonoverlapping(o.data.p, data.p, o.cap as usize * et.size_) };
    from_raw(RawSlice { data, len: o.len, cap: cap as isize })
}

/// Checks a slice made from a pointer and a length, as unsafe.Slice does.
pub fn unsafeslice<T>(t: Ptr<T>, ptr: UPtr, len: isize) {
    if len < 0 {
        crate::panic::plain_runtime_error("unsafe.Slice: len out of range")
    }
    if ptr.p.is_null() && len > 0 {
        crate::panic::plain_runtime_error("unsafe.Slice: ptr is nil and len is not zero")
    }
    if (abi(t).size_ as u128) * (len as u128) > (1u128 << 48) {
        crate::panic::plain_runtime_error("unsafe.Slice: len out of range")
    }
}

/// Stores an interface value at `dst` as a value of the interface type
/// `t`, in t's form (crate::iface::set_iface_at).
pub fn ifaceE2I<T>(t: Ptr<T>, src: Iface, dst: UPtr) {
    // SAFETY: dst holds a value of the interface type.
    unsafe { crate::iface::set_iface_at(desc(t), dst.p, src) }
}

/// The hash of the value of type `t` at `p`, mixed with `h`.
pub fn typehash<T>(t: Ptr<T>, p: UPtr, Uintptr(h): Uintptr) -> Uintptr {
    Uintptr(unsafe { crate::abi::made_hash(abi(t), p.p, h) })
}

/// The integers 0 to 255, which reflect boxes small integers into.
pub fn getStaticuint64s() -> Ptr<[u64; 256]> {
    static VALUES: [u64; 256] = {
        let mut a = [0u64; 256];
        let mut i = 0;
        while i < 256 {
            a[i] = i as u64;
            i += 1;
        }
        a
    };
    Ptr::from_raw(&VALUES as *const [u64; 256] as *mut [u64; 256])
}

pub fn verifyNotInHeapPtr(_p: Uintptr) -> bool {
    true
}

// ---- Names, types and code, as abi data refers to them.

pub fn resolveNameOff(_ptr_in_module: UPtr, off: i32) -> UPtr {
    uptr(crate::abi::resolve_name_off(off))
}

pub fn resolveTypeOff(_rtype: UPtr, off: i32) -> UPtr {
    uptr(crate::abi::resolve_type_off(off) as *const u8)
}

/// A method's code at an offset: the runtime's entry of the method
/// (crate::iface::Method), which `call` calls.
pub fn resolveTextOff(_rtype: UPtr, off: i32) -> UPtr {
    uptr(crate::abi::resolve_text_off(off))
}

/// An offset standing for a name or type reflect made, which
/// resolveNameOff and resolveTypeOff give back.
pub fn addReflectOff(ptr: UPtr) -> i32 {
    crate::abi::add_reflect_off(ptr.p)
}

/// The section of the program's types and their offsets, sorted by
/// name, as typesByString searches them (crate::abi::typelinks).
pub fn typelinks() -> (Slice<UPtr>, Slice<Slice<i32>>) {
    let (base, offs) = crate::abi::typelinks();
    (Slice::from_vec(vec![uptr(base as *const u8)]), Slice::from_vec(vec![Slice::from_vec(offs)]))
}

pub fn compiledTypelinks<T: 'static>() -> (Slice<Ptr<T>>, Slice<Slice<Ptr<T>>>) {
    let (base, offs) = crate::abi::typelinks();
    let types = offs.into_iter().map(|off| Ptr::from_raw((base as usize).wrapping_add_signed(off as isize) as *mut T)).collect();
    (Slice::from_vec(types), Slice::from_vec(Vec::new()))
}

pub fn adjustAIXGCDataForRuntime(addr: Ptr<u8>) -> Ptr<u8> {
    addr
}

// ---- Maps.

/// Map operations work on the map handle at an address: reflect gives
/// the map's object, which is the handle's value.
fn handle(m: &UPtr) -> *const u8 {
    m as *const UPtr as *const u8
}

fn map_ops(t: &'static Type) -> (unsafe fn(*const u8, &Val) -> Option<Gc<Val>>, unsafe fn(*const u8, &Val, Option<&Val>), unsafe fn(*const u8), fn(isize) -> Gc<Val>) {
    match t.ops {
        Ops::Map { index, set, clear, make, .. } => (index, set, clear, make),
        _ => panic!("go2rust: map operation on {}", t.name),
    }
}

fn key_type(t: &'static Type) -> &'static Type {
    (t.key.expect("go2rust: a map type without a key type"))()
}

fn elem_type(t: &'static Type) -> &'static Type {
    (t.elem.expect("go2rust: a type without an element type"))()
}

pub fn makemap<T>(t: Ptr<T>, cap: isize) -> UPtr {
    let (_, _, _, make) = map_ops(desc(t));
    let m = make(cap);
    // SAFETY: the box holds a map handle, one word.
    UPtr { p: unsafe { *(Gc::as_ptr(&m) as *const u8 as *const *mut u8) } }
}

/// The element of a key, or nil when the map has none.
pub fn mapaccess<T>(t: Ptr<T>, m: UPtr, key: UPtr) -> UPtr {
    let t = desc(t);
    let (index, ..) = map_ops(t);
    // SAFETY: key holds a value of the key type; the handle is the map's.
    match unsafe { index(handle(&m), (key_type(t).as_val)(key.p)) } {
        Some(v) => bytes_of(v),
        None => UPtr { p: std::ptr::null_mut() },
    }
}

pub fn mapaccess_faststr<T>(t: Ptr<T>, m: UPtr, key: GoString) -> UPtr {
    mapaccess(t, m, uptr(&key as *const GoString as *const u8))
}

pub fn mapassign0<T>(t: Ptr<T>, m: UPtr, key: UPtr, val: UPtr) {
    let t = desc(t);
    let (_, set, ..) = map_ops(t);
    // SAFETY: as mapaccess; val holds a value of the element type.
    unsafe { set(handle(&m), (key_type(t).as_val)(key.p), Some((elem_type(t).as_val)(val.p))) }
}

pub fn mapassign_faststr0<T>(t: Ptr<T>, m: UPtr, key: GoString, val: UPtr) {
    mapassign0(t, m, uptr(&key as *const GoString as *const u8), val)
}

pub fn mapdelete<T>(t: Ptr<T>, m: UPtr, key: UPtr) {
    let t = desc(t);
    let (_, set, ..) = map_ops(t);
    // SAFETY: as mapaccess.
    unsafe { set(handle(&m), (key_type(t).as_val)(key.p), None) }
}

pub fn mapdelete_faststr<T>(t: Ptr<T>, m: UPtr, key: GoString) {
    mapdelete(t, m, uptr(&key as *const GoString as *const u8))
}

pub fn mapclear<T>(t: Ptr<T>, m: UPtr) {
    let (_, _, clear, _) = map_ops(desc(t));
    // SAFETY: as mapaccess.
    unsafe { clear(handle(&m)) }
}

pub fn maplen(m: UPtr) -> isize {
    crate::map::len_of_object(m.p)
}

// ---- Channels.

pub fn makechan<T>(t: Ptr<T>, size: isize) -> UPtr {
    let t = desc(t);
    let Ops::Chan { make, .. } = t.ops else { panic!("go2rust: makechan of {}", t.name) };
    let c = make(size);
    // SAFETY: the box holds a channel, one word.
    UPtr { p: unsafe { *(Gc::as_ptr(&c) as *const u8 as *const *mut u8) } }
}

pub fn chanlen(ch: UPtr) -> isize {
    crate::chan::len_of_object(ch.p)
}

pub fn chancap(ch: UPtr) -> isize {
    if ch.p.is_null() {
        return 0;
    }
    // SAFETY: ch is a channel's object.
    unsafe { (crate::chan::ops_of_object(ch.p).cap)(ch.p) as isize }
}

pub fn chanclose(ch: UPtr) {
    if ch.p.is_null() {
        crate::panic::plain_runtime_error("close of nil channel")
    }
    // SAFETY: as chancap.
    unsafe { (crate::chan::ops_of_object(ch.p).close)(ch.p) }
}

/// Sends the value at `val`, waiting unless `nb`; whether it was sent.
pub fn chansend0(ch: UPtr, val: UPtr, nb: bool) -> bool {
    if ch.p.is_null() {
        if nb {
            return false;
        }
        crate::sema::wait_forever()
    }
    // SAFETY: as chancap; val holds a value of the element type.
    unsafe { (crate::chan::ops_of_object(ch.p).send)(ch.p, val.p, nb) }
}

/// Receives into `val`, waiting unless `nb`: whether a value was taken,
/// and whether it was sent rather than the zero value of a closed
/// channel.
pub fn chanrecv(ch: UPtr, nb: bool, val: UPtr) -> (bool, bool) {
    if ch.p.is_null() {
        if nb {
            return (false, false);
        }
        crate::sema::wait_forever()
    }
    // SAFETY: as chancap; val is null or holds a value of the element type.
    unsafe { (crate::chan::ops_of_object(ch.p).recv)(ch.p, val.p, nb) }
}

/// reflect's runtimeSelect: a case's direction, its channel's type, the
/// channel, and the value to send or the place to receive into.
#[repr(C)]
struct RuntimeSelect {
    dir: isize,
    typ: UPtr,
    ch: UPtr,
    val: UPtr,
}

const SELECT_SEND: isize = 1;
const SELECT_RECV: isize = 2;

/// reflect.Select: the case chosen, and for a receive whether it got a
/// sent value. A case on a nil channel is never ready.
pub fn rselect<S>(cases: Slice<S>) -> (isize, bool) {
    assert_eq!(std::mem::size_of::<S>(), std::mem::size_of::<RuntimeSelect>());
    let n = cases.len() as usize;
    // SAFETY: the slice holds runtimeSelect values.
    let rs: &[RuntimeSelect] = unsafe { std::slice::from_raw_parts(cases.as_slice().as_ptr() as *const RuntimeSelect, n) };
    enum Case {
        Send(Box<dyn crate::chan::SelectCase>),
        Recv(Box<dyn crate::chan::RecvInto>, UPtr),
    }
    let mut built: Vec<(usize, Case)> = Vec::new();
    let mut default = None;
    for (i, c) in rs.iter().enumerate() {
        match c.dir {
            SELECT_SEND if !c.ch.p.is_null() => {
                // SAFETY: the channel's object, and a value of its element type.
                built.push((i, Case::Send(unsafe { (crate::chan::ops_of_object(c.ch.p).send_case)(c.ch.p, c.val.p) })));
            }
            SELECT_RECV if !c.ch.p.is_null() => {
                // SAFETY: as above.
                built.push((i, Case::Recv(unsafe { (crate::chan::ops_of_object(c.ch.p).recv_case)(c.ch.p) }, c.val)));
            }
            SELECT_SEND | SELECT_RECV => {}
            _ => default = Some(i),
        }
    }
    let mut refs: Vec<&mut dyn crate::chan::SelectCase> = built
        .iter_mut()
        .map(|(_, c)| match c {
            Case::Send(b) => &mut **b as &mut dyn crate::chan::SelectCase,
            Case::Recv(b, _) => &mut **b as &mut dyn crate::chan::SelectCase,
        })
        .collect();
    if refs.is_empty() && default.is_none() {
        crate::sema::wait_forever()
    }
    let (k, ok) = crate::chan::select(&mut refs, default.is_none());
    drop(refs);
    if k < 0 {
        return (default.expect("go2rust: select chose a default it does not have") as isize, false);
    }
    let (i, case) = &mut built[k as usize];
    if let Case::Recv(b, out) = case {
        // SAFETY: out is null or holds a value of the element type.
        unsafe { b.store(out.p) };
    }
    (*i as isize, ok)
}

// ---- Calls.

/// The signature of a function value's object: the runtime's objects
/// keep it after the code word (crate::func).
///
/// # Safety
///
/// `obj` is a function value's object made by the runtime.
unsafe fn object_sig(obj: *const u8) -> &'static Type {
    let sig = *(obj as *const usize).add(1);
    let f: fn() -> &'static Type = std::mem::transmute(sig);
    f().sig()
}

/// reflect's call: calls the function at `f` with the arguments reflect
/// put in `regs` and the stack frame `stack_args`, by Go's register
/// assignment, and puts the results where reflect reads them. `f` points
/// to a word holding the code: a function value's object, or a word
/// holding a method's code (resolveTextOff), whose receiver comes first.
pub fn call<T, R>(_stack_args_type: Ptr<T>, f: UPtr, stack_args: UPtr, _stack_args_size: u32, stack_ret_offset: u32, _frame_size: u32, regs: Ptr<R>) {
    assert_eq!(std::mem::size_of::<R>(), std::mem::size_of::<crate::regabi::RegArgs>(), "go2rust: abi.RegArgs has another layout");
    // SAFETY: reflect's register space.
    let regs = unsafe { &mut *(regs.raw() as *mut crate::regabi::RegArgs) };
    // SAFETY: f points to the code word.
    let code = unsafe { *(f.p as *const usize) };
    let frame = stack_args.p;
    if code == crate::func::REFLECT_STUBS[2].load(std::sync::atomic::Ordering::Relaxed) {
        crate::abi::embedded_interface_method();
    }
    if let Some((owner, m, tfn)) = crate::abi::method_of_text(code) {
        // A method: the receiver, then the method's arguments.
        let sig = (m.typ)().sig();
        let (d, recv) = if tfn {
            // A method expression's entry: the receiver is an argument of
            // its type.
            let mut params = vec![owner];
            params.extend_from_slice(sig.params);
            let d = crate::regabi::desc(false, &params, sig.results);
            let v = (owner.zero)();
            // SAFETY: the box holds a value of the receiver's type.
            unsafe { crate::regabi::read_value(d.call.steps_for(0), regs, frame, Gc::as_ptr(&v) as *const u8 as *mut u8) };
            (d, v)
        } else {
            let d = crate::regabi::desc(true, sig.params, sig.results);
            let mut word: usize = 0;
            // SAFETY: the receiver's steps describe one word.
            unsafe { crate::regabi::read_value(d.call.steps_for(0), regs, frame, &mut word as *mut usize as *mut u8) };
            // The receiver word holds a direct type's value itself, and
            // points to any other's, as an interface's data word does.
            let at = if owner.direct { &word as *const usize as *const u8 } else { word as *const u8 };
            // SAFETY: the word is the receiver of the method's type.
            (d, unsafe { (owner.boxv)(at) })
        };
        let mv = (m.bind)(m.f, owner, recv);
        let args = read_args(&d, 1, sig.params, regs, frame);
        let Ops::Func { call, .. } = sig.ops else { panic!("go2rust: a method of type {} is not a function", sig.name) };
        // SAFETY: the box holds a function value of the method's type.
        let out = unsafe { call(Gc::as_ptr(&mv) as *const u8, args) };
        write_results(&d, sig.results, out, regs, frame, stack_ret_offset);
        return;
    }
    // A function reflect made stands for the runtime's object made for it.
    let f = if code == crate::func::REFLECT_STUBS[0].load(std::sync::atomic::Ordering::Relaxed) || code == crate::func::REFLECT_STUBS[1].load(std::sync::atomic::Ordering::Relaxed) {
        UPtr { p: real_object(f.p) as *mut u8 }
    } else {
        f
    };
    // SAFETY: a function value's object.
    let sig = unsafe { object_sig(f.p) };
    let d = crate::regabi::desc(false, sig.params, sig.results);
    let args = read_args(&d, 0, sig.params, regs, frame);
    let Ops::Func { call, .. } = sig.ops else { panic!("go2rust: {} is not a function type", sig.name) };
    // SAFETY: the word holds a function value of the signature's type.
    let out = unsafe { call(&f as *const UPtr as *const u8, args) };
    write_results(&d, sig.results, out, regs, frame, stack_ret_offset);
}

/// The arguments, from the call's steps, the first at value `first`, as
/// the function type's operations take them: a value of an interface
/// type as its dynamic value.
fn read_args(d: &crate::regabi::Desc, first: usize, params: &[&'static Type], regs: &crate::regabi::RegArgs, frame: *const u8) -> Vec<Iface> {
    params
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let v = (p.zero)();
            let at = Gc::as_ptr(&v) as *const u8 as *mut u8;
            // SAFETY: the box holds a value of the parameter's type.
            unsafe { crate::regabi::read_value(d.call.steps_for(first + i), regs, frame, at) };
            if p.kind == crate::iface::Kind::Interface {
                // SAFETY: as above.
                return unsafe { crate::iface::iface_at(p, at) };
            }
            Iface::with_type_arc(p, v)
        })
        .collect()
}

fn write_results(d: &crate::regabi::Desc, results: &[&'static Type], out: Vec<Iface>, regs: &mut crate::regabi::RegArgs, frame: *mut u8, ret_offset: u32) {
    debug_assert_eq!(d.ret_offset, ret_offset as usize, "go2rust: reflect's frame has its results elsewhere");
    assert_eq!(out.len(), results.len(), "go2rust: a call gave {} results for {}", out.len(), results.len());
    regs.return_is_ptr = Default::default();
    for (i, (r, &rt)) in out.iter().zip(results).enumerate() {
        if rt.kind == crate::iface::Kind::Interface {
            // The operations give an interface result as its dynamic value.
            let v = (rt.zero)();
            let at = Gc::as_ptr(&v) as *const u8 as *mut u8;
            // SAFETY: the box holds a value of the interface type.
            unsafe {
                crate::iface::set_iface_at(rt, at, *r);
                crate::regabi::write_value(d.ret.steps_for(i), regs, frame, at);
            }
            continue;
        }
        // SAFETY: the result holds a value of the result's type.
        unsafe { crate::regabi::write_value(d.ret.steps_for(i), regs, frame, r.value_addr()) };
    }
}

/// gc's assembly entry for functions reflect.MakeFunc makes; here the
/// code word that marks their objects (crate::func), which the runtime
/// calls through reflect's callReflect.
pub fn makeFuncStub() {
    panic!("go2rust: reflect's makeFuncStub is a marker, not a function to call")
}

/// gc's assembly entry for method values reflect makes; a marker as
/// makeFuncStub is.
pub fn methodValueCall() {
    panic!("go2rust: reflect's methodValueCall is a marker, not a function to call")
}

// ---- Functions reflect makes.

/// reflect.Value's layout and flags (reflect/value.go), which a function
/// reflect.MakeFunc made takes its arguments in and gives its results in.
#[repr(C)]
#[derive(Clone, Copy)]
struct RawValue {
    typ: *const AbiType,
    ptr: *mut u8,
    flag: usize,
}

impl crate::mem::Zero for RawValue {
    fn zero() -> Self {
        RawValue { typ: std::ptr::null(), ptr: std::ptr::null_mut(), flag: 0 }
    }
}

const FLAG_RO: usize = (1 << 5) | (1 << 6);
const FLAG_INDIR: usize = 1 << 7;
const FLAG_METHOD: usize = 1 << 9;

/// makeFuncCtxt's size, at the start of makeFuncImpl and methodValue.
const CTXT: usize = 4 * 8;

/// A Value of the parameter's type holding a copy of an argument, which
/// the function type's operations give as its dynamic value.
fn value_of(arg: &Iface, p: &'static Type) -> RawValue {
    if p.kind == crate::iface::Kind::Interface {
        let v = (p.zero)();
        let at = Gc::as_ptr(&v) as *const u8 as *mut u8;
        // SAFETY: the box holds a value of the interface type.
        unsafe { crate::iface::set_iface_at(p, at, *arg) };
        return RawValue { typ: p.abi() as *const AbiType, ptr: at, flag: p.kind as usize | FLAG_INDIR };
    }
    RawValue { typ: p.abi() as *const AbiType, ptr: arg.value_box(), flag: p.kind as usize | FLAG_INDIR }
}

/// The value a Value holds, as the function type's operations take a
/// result of the type `want`, to which it is assigned as reflect's
/// callReflect does: a value of an interface type as its dynamic value.
fn arg_of(v: &RawValue, value: &'static Type, want: &'static Type) -> Iface {
    if v.typ.is_null() {
        crate::panic::go_panic(Iface::new(GoString::lit("reflect: function created by MakeFunc using closure returned zero Value")))
    }
    if v.flag & FLAG_RO != 0 {
        crate::panic::go_panic(Iface::new(GoString::lit("reflect: function created by MakeFunc using closure returned value obtained from unexported field")))
    }
    if want.size() == 0 {
        return Iface::with_type_arc(want, (want.zero)());
    }
    let v = if v.flag & FLAG_METHOD == 0 && std::ptr::eq(v.typ, want.abi()) { *v } else { assigned(v, value, want) };
    let at = value_at(&v);
    if want.kind == crate::iface::Kind::Interface {
        if v.ptr.is_null() {
            return crate::mem::Zero::zero();
        }
        // SAFETY: an interface value of its type, at `at`.
        return unsafe { crate::iface::iface_at(want, at) };
    }
    // SAFETY: the Value holds a value of its type, at `at`.
    Iface::with_type_arc(want, unsafe { (want.boxv)(at) })
}

fn value_at(v: &RawValue) -> *const u8 {
    if v.flag & FLAG_INDIR != 0 { v.ptr as *const u8 } else { &v.ptr as *const *mut u8 as *const u8 }
}

fn assigned(v: &RawValue, value: &'static Type, want: &'static Type) -> RawValue {
    let m = value.method_entry("reflect.assignTo").expect("go2rust: reflect.Value has no assignTo");
    let sig = (m.typ)().sig();
    let (context, dst, target) = (GoString::lit("reflect.MakeFunc"), want.abi() as *const AbiType, std::ptr::null::<u8>());
    let places = [std::ptr::from_ref(&context) as *const u8, std::ptr::from_ref(&dst) as *const u8, std::ptr::from_ref(&target) as *const u8];
    // SAFETY: each place holds a value of its parameter's type.
    let args = sig.params.iter().zip(places).map(|(&p, at)| Iface::with_type_arc(p, unsafe { (p.boxv)(at) })).collect();
    // SAFETY: a RawValue is laid out as a Value.
    let bound = (m.bind)(m.f, value, unsafe { (value.boxv)(std::ptr::from_ref(v) as *const u8) });
    let Ops::Func { call, .. } = sig.ops else { unreachable!() };
    // SAFETY: the box holds a function value of the method's type, whose
    // one result is a Value.
    unsafe { *(call(Gc::as_ptr(&bound) as *const u8, args)[0].value_addr() as *const RawValue) }
}

/// The runtime's function objects for the objects reflect made, by the
/// latter's addresses.
static REAL: std::sync::Mutex<Option<std::collections::HashMap<usize, usize>>> = std::sync::Mutex::new(None);

/// The runtime's function object standing for a function reflect made:
/// a makeFuncImpl, whose calls run its Go function with the arguments as
/// Values as reflect's callReflect does, or a methodValue, whose calls
/// call its receiver's method as callMethod does. gc enters these
/// through assembly stubs; the runtime makes the object once, from the
/// function type's operations (Ops::Func::make).
pub fn real_object(obj: *const u8) -> *const u8 {
    // SAFETY: obj starts with a code word.
    let code = unsafe { *(obj as *const usize) };
    if code & 1 != 0 {
        return method_expr_object(code);
    }
    if let Some(&r) = REAL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).get(&(obj as usize)) {
        return r as *const u8;
    }
    // The function the made function's calls reach first: a
    // makeFuncImpl's Go function's, so that only that function's recover
    // sees a panic when the made function is deferred; a method value's
    // method.
    let mut frame = crate::func::Frame::FIRST;
    let (ftyp, imp): (&'static Type, std::sync::Arc<dyn Fn(Vec<Iface>) -> Vec<Iface> + Send + Sync>) = if code == crate::func::REFLECT_STUBS[0].load(std::sync::atomic::Ordering::Relaxed) {
        // makeFuncImpl: the context, the function type, the Go function.
        let (ftyp_abi, user) = unsafe { (*(obj.add(CTXT) as *const *const AbiType), *(obj.add(CTXT + 8) as *const usize)) };
        // SAFETY: the Go function's object.
        frame = unsafe { crate::func::object_frame(user as *const u8) };
        // SAFETY: the function type's abi data.
        let ftyp = match unsafe { &*ftyp_abi }.runtime_opt() {
            Some(t) => t.sig(),
            None => crate::panic::go_panic(Iface::new(GoString::lit("go2rust: reflect.MakeFunc of a function type reflect made"))),
        };
        (ftyp, std::sync::Arc::new(move |args: Vec<Iface>| {
            // The Go function's type is func([]Value) []Value.
            // SAFETY: the Go function's object, which the runtime made.
            let usig = unsafe { object_sig(user as *const u8) };
            let values: Vec<RawValue> = args.iter().zip(ftyp.params.iter()).map(|(a, &p)| value_of(a, p)).collect();
            let st = usig.params[0];
            let sv = (st.zero)();
            // SAFETY: the box holds a []Value, a slice header.
            unsafe { *(Gc::as_ptr(&sv) as *const u8 as *mut Slice<RawValue>) = Slice::from_vec(values) };
            let Ops::Func { call, .. } = usig.ops else { unreachable!() };
            let w = UPtr { p: user as *mut u8 };
            // SAFETY: the word holds the Go function.
            let out = unsafe { call(&w as *const UPtr as *const u8, vec![Iface::with_type_arc(st, sv)]) };
            // SAFETY: the result is a []Value.
            let results: Slice<RawValue> = unsafe { *(out[0].value_addr() as *const Slice<RawValue>) };
            if results.len() as usize != ftyp.results.len() {
                crate::panic::go_panic(Iface::new(GoString::lit("reflect: wrong return count from function created by MakeFunc")))
            }
            let value = elem_type(usig.results[0]);
            results.as_slice().iter().zip(ftyp.results.iter()).map(|(v, &t)| arg_of(v, value, t)).collect()
        }))
    } else {
        // methodValue: the context, the method's index, the receiver.
        let (i, rcvr) = unsafe { (*(obj.add(CTXT) as *const isize) as usize, obj.add(CTXT + 8) as usize) };
        // SAFETY: the object keeps its receiver's Value, whose type is abi
        // data.
        let t = unsafe { &*(*(rcvr as *const RawValue)).typ }.runtime();
        (method_type(t, i), std::sync::Arc::new(move |args: Vec<Iface>| {
            // SAFETY: as above.
            let (m, owner, recv) = method_of_value(unsafe { &*(rcvr as *const RawValue) }, i);
            let mv = (m.bind)(m.f, owner, recv);
            let Ops::Func { call, .. } = (m.typ)().sig().ops else { unreachable!() };
            // SAFETY: the box holds a function value of the method's type.
            unsafe { call(Gc::as_ptr(&mv) as *const u8, args) }
        }))
    };
    let Ops::Func { make, .. } = ftyp.ops else { panic!("go2rust: {} is not a function type", ftyp.name) };
    let f = make(imp, frame);
    // SAFETY: the box holds a function value: its object's address.
    let real = unsafe { *(Gc::as_ptr(&f) as *const u8 as *const usize) };
    REAL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(obj as usize, real);
    real as *const u8
}

fn method_expr_type(owner: &'static Type, sig: &'static Type) -> &'static Type {
    let same = |a: &[&'static Type], b: &[&'static Type]| a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| std::ptr::eq(a, b));
    let takes_owner_first = |t: &Type| t.params.split_first().is_some_and(|(&first, rest)| std::ptr::eq(first, owner) && same(rest, sig.params));
    let found = crate::go::described().into_iter().find(|t| t.kind == crate::iface::Kind::Func && t.sig.is_none() && t.variadic == sig.variadic && takes_owner_first(t) && same(t.results, sig.results));
    found.unwrap_or_else(|| panic!("go2rust: no function type takes a {} and then what {} takes", owner.name, sig.name))
}

/// The runtime's function object for a method expression's entry, which
/// reflect's Method.Func holds as its code word (a word holding it is
/// the function value's object in gc), once for each method.
fn method_expr_object(code: usize) -> *const u8 {
    if let Some(&r) = REAL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).get(&code) {
        return r as *const u8;
    }
    let Some((owner, m, true)) = crate::abi::method_of_text(code) else { panic!("go2rust: an odd code word that is not a method's") };
    let sig = (m.typ)().sig();
    let ftyp = method_expr_type(owner, sig);
    let Ops::Func { make, .. } = ftyp.ops else { panic!("go2rust: {} is not a function type", ftyp.name) };
    let f = make(std::sync::Arc::new(move |args: Vec<Iface>| {
        let mut args = args.into_iter();
        let recv = args.next().expect("reflect: a method expression called without its receiver");
        let mv = (m.bind)(m.f, owner, unsafe { (owner.boxv)(recv.value_addr()) });
        let Ops::Func { call, .. } = sig.ops else { unreachable!() };
        unsafe { call(Gc::as_ptr(&mv) as *const u8, args.collect()) }
    }), crate::func::Frame::FIRST);
    // SAFETY: the box holds a function value: its object's address.
    let real = unsafe { *(Gc::as_ptr(&f) as *const u8 as *const usize) };
    REAL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(code, real);
    real as *const u8
}

fn method_type(t: &'static Type, i: usize) -> &'static Type {
    let typ = if t.is_made() {
        crate::abi::made_method_type(t.abi(), i)
    } else if t.kind == crate::iface::Kind::Interface {
        t.itypes[i]()
    } else {
        (exported_method(t, i).typ)()
    };
    typ.sig()
}

fn exported_method(t: &'static Type, i: usize) -> &'static crate::iface::Method {
    t.methods.get(i).unwrap_or_else(|| panic!("go2rust: {} has no method {}", t.name, i))
}

/// The method a method Value's index names, and its receiver boxed: of
/// an interface type, the dynamic type's method for the interface's i'th
/// method; of another type, its i'th exported method, as reflect's
/// methodReceiver finds them.
fn method_of_value(rcvr: &RawValue, i: usize) -> (&'static crate::iface::Method, &'static Type, Gc<Val>) {
    // SAFETY: a Value's type is abi data.
    let t = unsafe { &*rcvr.typ }.runtime();
    let at = value_at(rcvr);
    if t.is_made() {
        let (owner, m) = crate::abi::made_method(t.abi(), i).unwrap_or_else(|| crate::abi::embedded_interface_method());
        // The receiver word, as an interface's data word is for the struct,
        // whose first field has the method: see `call`.
        // SAFETY: the Value holds a value of its type at `at`.
        let word = if t.direct { unsafe { *(at as *const usize) } } else { at as usize };
        let recv = if owner.direct { &word as *const usize as *const u8 } else { word as *const u8 };
        return (m, owner, unsafe { (owner.boxv)(recv) });
    }
    if t.kind == crate::iface::Kind::Interface {
        // SAFETY: an interface value of its type.
        let v = unsafe { crate::iface::iface_at(t, at) };
        let dt = v.ty().unwrap_or_else(|| crate::panic::go_panic(Iface::new(GoString::lit("reflect: call of method on nil interface value"))));
        let key = t.imethods[i];
        let m = dt.method_entry(key).unwrap_or_else(|| panic!("go2rust: {} has no method {}", dt.name, key));
        // SAFETY: the data word's value, of the dynamic type.
        return (m, dt, unsafe { (dt.boxv)(v.value_addr()) });
    }
    let m = exported_method(t, i);
    // SAFETY: the Value holds a value of its type at `at`.
    (m, t, unsafe { (t.boxv)(at) })
}

pub fn wasm32FuncHandleToPC(_handle: Uintptr) -> Uintptr {
    super::fatal(&GoString::lit("go2rust: reflect.wasm32FuncHandleToPC is for wasm alone"))
}

pub fn wasm32FuncPCToHandle(_pc: Uintptr) -> Uintptr {
    super::fatal(&GoString::lit("go2rust: reflect.wasm32FuncPCToHandle is for wasm alone"))
}
