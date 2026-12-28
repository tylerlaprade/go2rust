//! The runtime package's functions that Go programs and the standard
//! library call.

use crate::types::Uintptr;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, Ordering::{Relaxed, SeqCst}};
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::abi::AbiType;
use crate::iface::{GoHash, Iface, NonEmpty, Type};
use crate::mem::{Ptr, UPtr, Zero};
use crate::place::Place;
use crate::string::GoString;

static MAXPROCS: AtomicIsize = AtomicIsize::new(0);
static CHOSEN_BY_THE_PROGRAM: Mutex<bool> = Mutex::new(false);
static NEXT_LOOK_AT_THE_PROCESSORS: AtomicI64 = AtomicI64::new(i64::MAX);
static A_LIMIT_IS_IGNORED: AtomicBool = AtomicBool::new(false);
const BETWEEN_LOOKS: i64 = 1_000_000_000;

pub fn NumCPU() -> isize {
    static NCPU: OnceLock<isize> = OnceLock::new();
    *NCPU.get_or_init(crate::platform::usable_processors)
}

fn within(limit: Option<f64>, processors: isize) -> isize {
    limit.map_or(processors, |limit| limit.ceil().max(2.0).min(processors as f64) as isize)
}

pub(crate) fn choose_the_workers_at_start() -> isize {
    let processors = NumCPU();
    let mut chosen = CHOSEN_BY_THE_PROGRAM.lock().unwrap();
    let already = MAXPROCS.load(SeqCst);
    if already != 0 {
        return already;
    }
    let follows_the_container = crate::godebug::CONTAINER_MAX_PROCS.load(SeqCst) > 0;
    let limited = within(crate::platform::limit_on_processors_at_start(follows_the_container), processors);
    A_LIMIT_IS_IGNORED.store(!follows_the_container && limited != processors, SeqCst);
    let asked = std::env::var("GOMAXPROCS").ok().and_then(|v| v.parse::<i32>().ok()).filter(|n| *n > 0);
    *chosen = asked.is_some();
    let workers = asked.map_or(if follows_the_container { limited } else { processors }, |n| n as isize);
    MAXPROCS.store(workers, SeqCst);
    if crate::godebug::UPDATE_MAX_PROCS.load(SeqCst) != 0 {
        NEXT_LOOK_AT_THE_PROCESSORS.store(super::nanotime() + BETWEEN_LOOKS, SeqCst);
    }
    workers
}

pub(crate) fn a_limit_is_ignored() -> bool {
    A_LIMIT_IS_IGNORED.load(SeqCst)
}

pub(crate) fn workers_at_once() -> isize {
    match MAXPROCS.load(SeqCst) {
        0 => choose_the_workers_at_start(),
        n => n,
    }
}

fn change_workers(chosen: MutexGuard<'static, bool>, to: isize) {
    let before = MAXPROCS.swap(to, SeqCst);
    drop(chosen);
    if to > before {
        crate::sched::more_workers_may_run();
    }
}

fn follow_the_processors(chosen: MutexGuard<'static, bool>) {
    let now = within(crate::platform::limit_on_processors(), crate::platform::usable_processors());
    if now != MAXPROCS.load(SeqCst) {
        change_workers(chosen, now);
    }
}

pub(crate) fn processors_may_have_changed(now: i64) -> bool {
    now >= NEXT_LOOK_AT_THE_PROCESSORS.load(Relaxed)
}

pub(crate) fn look_at_the_processors() {
    NEXT_LOOK_AT_THE_PROCESSORS.store(super::nanotime() + BETWEEN_LOOKS, Relaxed);
    let chosen = CHOSEN_BY_THE_PROGRAM.lock().unwrap();
    if !*chosen {
        follow_the_processors(chosen);
    }
}

pub fn SetDefaultGOMAXPROCS() {
    workers_at_once();
    let mut chosen = CHOSEN_BY_THE_PROGRAM.lock().unwrap();
    *chosen = false;
    follow_the_processors(chosen);
}

pub fn getAuxv() -> crate::slice::Slice<Uintptr> {
    static AUXV: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    let entries = AUXV.get_or_init(|| {
        let raw = if cfg!(target_os = "linux") { std::fs::read("/proc/self/auxv").unwrap_or_default() } else { Vec::new() };
        let words: Vec<usize> = raw.as_chunks().0.iter().map(|word| usize::from_ne_bytes(*word)).collect();
        words.as_chunks::<2>().0.iter().take_while(|[kind, _]| *kind != 0).flatten().copied().collect()
    });
    crate::slice::Slice::from(entries.iter().copied().map(Uintptr).collect::<Vec<_>>())
}

pub fn nanotime() -> i64 {
    super::nanotime()
}

pub fn cputicks() -> i64 {
    #[cfg(target_arch = "x86_64")]
    return unsafe { std::arch::x86_64::_rdtsc() } as i64;
    #[cfg(not(target_arch = "x86_64"))]
    super::nanotime()
}

pub fn fastrand() -> u32 {
    super::rand64() as u32
}

pub use super::hash_maphash::runtime_memhash as memhash;

pub fn memclrNoHeapPointers(p: UPtr, Uintptr(n): Uintptr) {
    unsafe { p.p.write_bytes(0, n) }
}

pub fn vgetrandom(_p: crate::slice::Slice<u8>, _flags: u32) -> (isize, bool) {
    (-1, false)
}

pub fn GOMAXPROCS(n: isize) -> isize {
    let before = workers_at_once();
    if n > 0 {
        let mut chosen = CHOSEN_BY_THE_PROGRAM.lock().unwrap();
        *chosen = true;
        let before = MAXPROCS.load(SeqCst);
        change_workers(chosen, n);
        return before;
    }
    if processors_may_have_changed(super::nanotime()) {
        look_at_the_processors();
        return workers_at_once();
    }
    before
}

/// $GOROOT, or the root of the Go toolchain the program was translated
/// with, as a Go binary reports the one that built it.
pub fn GOROOT() -> GoString {
    match std::env::var_os("GOROOT") {
        Some(v) if !v.is_empty() => GoString::from_vec(v.into_encoded_bytes()),
        _ => GoString::lit(env!("GO2RUST_GOROOT")),
    }
}

pub fn KeepAlive(_x: Iface) {}

pub(super) static CGO_CALLS: AtomicI64 = AtomicI64::new(0);

pub fn NumCgoCall() -> i64 {
    CGO_CALLS.load(SeqCst)
}

pub fn SetCgoTraceback(version: isize, _traceback: crate::mem::UPtr, _context: crate::mem::UPtr, _symbolizer: crate::mem::UPtr) {
    if version != 0 {
        crate::panic::go_panic(Iface::new(GoString::lit("unsupported version")))
    }
}

pub fn CPUProfile() -> crate::slice::Slice<u8> {
    crate::panic::go_panic(Iface::new(GoString::lit("CPUProfile no longer available")))
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct TypeAssertionError {
    pub _interface: Ptr<AbiType>,
    pub concrete: Ptr<AbiType>,
    pub asserted: Ptr<AbiType>,
    pub missingMethod: GoString,
}

crate::go_metadata!(struct TypeAssertionError ("runtime.TypeAssertionError", "runtime", std::mem::size_of::<Self>(), comparable) {
    private _interface: Ptr<AbiType>,
    private concrete: Ptr<AbiType>,
    private asserted: Ptr<AbiType>,
    private missingMethod: GoString,
}
    runtime
);

impl TypeAssertionError {
    pub fn new(iface: Option<&'static Type>, have: Option<&'static Type>, want: &'static Type, missing: &str) -> TypeAssertionError {
        let abi = |t: Option<&'static Type>| t.map_or(Zero::zero(), |t| Ptr::from_raw(std::ptr::from_ref(t.abi()).cast_mut()));
        TypeAssertionError { _interface: abi(iface), concrete: abi(have), asserted: abi(Some(want)), missingMethod: GoString::from_str(missing) }
    }

    pub fn Error(e: Ptr<TypeAssertionError>) -> GoString {
        let e = e.load();
        let of = |p: Ptr<AbiType>| (!p.is_nil()).then(|| unsafe { &*p.raw() }.runtime());
        let iface = of(e._interface).map_or("interface", |t| t.name);
        let Some(want) = of(e.asserted) else { crate::panic::nil_deref() };
        let text = match of(e.concrete) {
            None => format!("interface conversion: {iface} is nil, not {}", want.name),
            Some(have) if e.missingMethod.len() > 0 => format!("interface conversion: {} is not {}: missing method {}", have.name, want.name, e.missingMethod.to_rust_lossy()),
            Some(have) => {
                // When the dynamic type prints as the asserted one, Go
                // says why they differ.
                let why = match have.name == want.name {
                    false => "",
                    true if assertion_package(have) != assertion_package(want) => " (types from different packages)",
                    true => " (types from different scopes)",
                };
                format!("interface conversion: {iface} is {}, not {}{why}", have.name, want.name)
            }
        };
        GoString::from_str(&text)
    }
    pub fn RuntimeError(_: Ptr<TypeAssertionError>) {}
}

/// The package of a defined type, or of a pointer's.
fn assertion_package(t: &'static Type) -> &'static str {
    use crate::iface::Kind;
    match (t.kind, t.elem) {
        (Kind::Pointer, Some(e)) if t.pkg_path.is_empty() => e().pkg_path,
        (Kind::Struct, _) if t.named.is_empty() && t.methods.is_empty() => t.fields_package(),
        _ => t.pkg_path,
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct errorAddressString {
    pub msg: GoString,
    pub addr: Uintptr,
}

crate::go_metadata!(struct errorAddressString ("runtime.errorAddressString", "runtime", std::mem::size_of::<Self>(), comparable) {
    private msg: GoString,
    private addr: Uintptr,
}
    runtime
);

impl errorAddressString {
    pub fn Addr(e: errorAddressString) -> Uintptr {
        e.addr
    }
    pub fn Error(e: errorAddressString) -> GoString {
        GoString::lit_bytes(b"runtime error: ").concat(&e.msg)
    }
    pub fn RuntimeError(_: errorAddressString) {}
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct PanicNilError {
    pub _blank0: [Ptr<PanicNilError>; 0],
}

crate::go_metadata!(struct PanicNilError ("runtime.PanicNilError", "runtime", 0, comparable) {
    [blank _blank0: [Ptr<PanicNilError>; 0]],
}
    runtime
);

impl PanicNilError {
    pub fn Error(_: Ptr<PanicNilError>) -> GoString {
        GoString::lit("runtime error: panic called with nil argument")
    }
    pub fn RuntimeError(_: Ptr<PanicNilError>) {}
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct errorString(pub GoString);

crate::go_metadata! {
    newtype errorString("runtime.errorString", "runtime", std::mem::size_of::<Self>(), comparable, String)
    GoString, compare, order, add => crate::go::Parts::None;
    runtime
}

impl errorString {
    pub fn Error(self) -> GoString {
        GoString::lit("runtime error: ").concat(&self.0)
    }
    pub fn RuntimeError(self) {}
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct plainError(pub GoString);

crate::go_metadata! {
    newtype plainError("runtime.plainError", "runtime", std::mem::size_of::<Self>(), comparable, String)
    GoString, compare, order, add => crate::go::Parts::None;
    runtime
}

impl plainError {
    pub fn Error(self) -> GoString {
        self.0
    }
    pub fn RuntimeError(self) {}
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct BoundsErrorCode(pub u8);

crate::go_metadata! {
    newtype BoundsErrorCode("abi.BoundsErrorCode", "internal/abi", 1, comparable, Uint8)
    u8, compare, order, number, integer => crate::go::Parts::None;
}

#[allow(non_upper_case_globals)]
impl BoundsErrorCode {
    pub const Index: Self = Self(0);
    pub const SliceAlen: Self = Self(1);
    pub const SliceAcap: Self = Self(2);
    pub const SliceB: Self = Self(3);
    pub const Slice3Alen: Self = Self(4);
    pub const Slice3Acap: Self = Self(5);
    pub const Slice3B: Self = Self(6);
    pub const Slice3C: Self = Self(7);
    pub const Convert: Self = Self(8);
}

const BOUNDS_ERROR_FMTS: [&str; 9] = [
    "index out of range [%x] with length %y",
    "slice bounds out of range [:%x] with length %y",
    "slice bounds out of range [:%x] with capacity %y",
    "slice bounds out of range [%x:%y]",
    "slice bounds out of range [::%x] with length %y",
    "slice bounds out of range [::%x] with capacity %y",
    "slice bounds out of range [:%x:%y]",
    "slice bounds out of range [%x:%y:]",
    "cannot convert slice with length %y to array or pointer to array with length %x",
];

const BOUNDS_NEG_ERROR_FMTS: [&str; 8] = [
    "index out of range [%x]",
    "slice bounds out of range [:%x]",
    "slice bounds out of range [:%x]",
    "slice bounds out of range [%x:]",
    "slice bounds out of range [::%x]",
    "slice bounds out of range [::%x]",
    "slice bounds out of range [:%x:]",
    "slice bounds out of range [%x::]",
];

#[derive(Clone, Copy)]
#[repr(C)]
pub struct boundsError {
    pub x: i64,
    pub y: isize,
    pub signed: bool,
    pub code: BoundsErrorCode,
}

crate::go_metadata!(struct boundsError ("runtime.boundsError", "runtime", std::mem::size_of::<Self>(), comparable) {
    private x: i64,
    private y: isize,
    private signed: bool,
    private code: BoundsErrorCode,
}
    runtime
);

impl boundsError {
    pub fn Error(self) -> GoString {
        let code = self.code.0 as usize;
        let (fmt, x) = match self.signed {
            true if self.x < 0 => (BOUNDS_NEG_ERROR_FMTS[code], self.x.to_string()),
            true => (BOUNDS_ERROR_FMTS[code], self.x.to_string()),
            false => (BOUNDS_ERROR_FMTS[code], (self.x as u64).to_string()),
        };
        GoString::from_str(&format!("runtime error: {}", fmt.replace("%x", &x).replace("%y", &self.y.to_string())))
    }
    pub fn RuntimeError(self) {}
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct synctestBubble {}

crate::go_metadata!(struct synctestBubble ("runtime.synctestBubble", "runtime", std::mem::size_of::<Self>(), plain) {});

#[derive(Clone, Copy)]
#[repr(C)]
pub struct synctestDeadlockError {
    pub reason: GoString,
    pub bubble: Ptr<synctestBubble>,
}

crate::go_metadata!(struct synctestDeadlockError ("runtime.synctestDeadlockError", "runtime", std::mem::size_of::<Self>(), comparable) {
    private reason: GoString,
    private bubble: Ptr<synctestBubble>,
}
    runtime
);

impl synctestDeadlockError {
    pub fn Error(self) -> GoString {
        self.reason
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pinner {
    pub pinner: Ptr<pinner>,
}

crate::go_metadata!(struct Pinner ("runtime.Pinner", "runtime", std::mem::size_of::<Self>(), comparable) {
    private [embedded] pinner: Ptr<pinner>,
}
    runtime
);

/// What a Pinner has pinned.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct pinner {
    pub refs: crate::slice::Slice<UPtr>,
    pub refStore: [UPtr; 5],
}

crate::go_metadata!(struct pinner ("runtime.pinner", "runtime", std::mem::size_of::<Self>(), plain) {
    private refs: crate::slice::Slice<UPtr>,
    private refStore: [UPtr; 5],
});

impl Pinner {
    pub fn Pin(p: Ptr<Pinner>, pointer: Iface) {
        use crate::iface::Kind;
        match pointer.t {
            None => crate::panic::runtime_error("runtime.Pinner: argument is nil"),
            Some(t) if !matches!(t.kind, Kind::Pointer | Kind::UnsafePointer) => crate::panic::runtime_error(&format!("runtime.Pinner: argument is not a pointer: {}", t.name)),
            Some(_) => {}
        }
        if crate::get!(p.pinner).is_nil() {
            let made = Ptr::new(pinner::zero());
            crate::set!(made.refs = crate::addr!(made.refStore).slice(None, Some(0), None));
            crate::set!(p.pinner = made);
        }
        // Memory that is not the collector's needs no pin.
        let at = pointer.data_ptr().cast_mut();
        if crate::gc::on_heap(at) {
            let pinned = crate::get!(p.pinner);
            crate::set!(pinned.refs = crate::get!(pinned.refs).append(&[UPtr { p: at }]));
        }
    }
    pub fn Unpin(p: Ptr<Pinner>) {
        let pinned = crate::get!(p.pinner);
        if !pinned.is_nil() {
            pinned.store(Zero::zero());
            crate::set!(p.pinner = Zero::zero());
        }
    }
}

/// runtime.SetFinalizer: `finalizer` runs, on a goroutine of its own,
/// after the collector finds `obj` unreachable. A nil finalizer clears
/// the one set. As Go, the finalizer is called with obj, which it may
/// take as any type obj's is assignable to.
pub fn SetFinalizer(obj: Iface, finalizer: Iface) {
    let Some(ot) = obj.t else { fatal("runtime.SetFinalizer: first argument is nil") };
    if ot.kind != crate::iface::Kind::Pointer {
        fatal(&format!("runtime.SetFinalizer: first argument is {}, not pointer", ot.name))
    }
    // A pointer is one word.
    let p = unsafe { *(obj.value_addr() as *const *mut u8) };
    if p.is_null() {
        fatal("runtime.SetFinalizer: pointer not in allocated block")
    }
    let f = match finalizer.t {
        None => None,
        Some(ft) => {
            let crate::iface::Ops::Func { call, .. } = ft.sig().ops else {
                fatal(&format!("runtime.SetFinalizer: second argument is {}, not a function", ft.name))
            };
            if ft.sig().params.len() != 1 {
                fatal(&format!("runtime.SetFinalizer: cannot pass {} to finalizer {}", ot.name, ft.name))
            }
            Some(Box::new(move |p: *mut u8| {
                // obj, rebuilt from its address: the finalizer must not
                // hold obj itself, or obj would never be unreachable.
                let arg = Iface::with_type_arc(ot, unsafe { (ot.boxv)(&p as *const *mut u8 as *const u8) });
                unsafe { call(finalizer.value_addr(), vec![arg]) };
            }) as crate::gc::Finalizer)
        }
    };
    if crate::gc::set_finalizer(p, f) == Some(false) {
        fatal("runtime.SetFinalizer: pointer not at beginning of allocated block")
    }
}

/// Go's throw: a fatal error that recover cannot stop.
fn fatal(msg: &str) -> ! {
    crate::panic::start_crash();
    crate::print::flush_stdout();
    crate::print::write_fd(2, format!("fatal error: {msg}\n").as_bytes());
    std::process::exit(2)
}

/// A breakpoint trap. With no debugger attached, Go's runtime takes the
/// SIGTRAP as a crash: it prints the signal and the goroutines, and exits
/// with status 2.
/// runtime.Cleanup: a cleanup AddCleanup added, which Stop cancels. Its
/// object's address is kept inverted, where the collector does not take
/// it for a pointer, as Go keeps it in a uintptr.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Cleanup {
    pub id: u64,
    pub ptr: Uintptr,
}
impl Zero for Cleanup {
    fn zero() -> Self {
        Cleanup { id: 0, ptr: Uintptr(0) }
    }
}
impl GoHash for Cleanup {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.id, h);
        GoHash::go_hash(&self.ptr, h);
    }
}
impl crate::go::GoType for Cleanup {
    fn go_type() -> &'static crate::iface::Type {
        use crate::iface::Field;
        use std::mem::offset_of;
        crate::go::describe_comparable::<Self>(
            "runtime.Cleanup",
            "runtime",
            crate::iface::Kind::Struct,
            std::mem::size_of::<Self>(),
            <Self as crate::native::RuntimeMethods>::value_methods,
            crate::go::Parts::Struct(|| {
                vec![
                    Field::new::<u64>("id", offset_of!(Cleanup, id), "runtime", false, ""),
                    Field::new::<Uintptr>("ptr", offset_of!(Cleanup, ptr), "runtime", false, ""),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}

impl Cleanup {
    /// Cancels the cleanup if it has not run.
    pub fn Stop(self) {
        if self.id != 0 {
            crate::gc::stop_cleanup(self.id, self.ptr.0)
        }
    }
}

/// Whether `arg`, which points to a `target`, points into the object `p`,
/// which points to a `t`, does. gc puts objects of up to 16 bytes that
/// hold no pointers several to a block, and lets an argument point
/// anywhere in such a block: the object is one of those when neither
/// value holds a pointer or ends past its first 16 bytes.
fn keeps_alive(arg: usize, target: Option<&'static crate::iface::Type>, p: *mut u8, t: &'static crate::iface::Type) -> bool {
    const TINY: usize = 16;
    let Some((base, size)) = crate::gc::block_of(p) else { return false };
    let shows_it_is_larger = |at: usize, t: &crate::iface::Type| crate::go::has_pointers(t) || at - base + t.size() > TINY;
    (base..base + size).contains(&arg) && (size > 2 * TINY || shows_it_is_larger(p as usize, t) || target.is_some_and(|t| shows_it_is_larger(arg, t)))
}

/// runtime.AddCleanup: runs `cleanup(arg)` once the object `ptr` points
/// into is unreachable, on the goroutine that runs finalizers.
pub fn AddCleanup<T: crate::go::GoValue, S: crate::go::GoValue>(ptr: Ptr<T>, cleanup: crate::func::Func<dyn Fn(S) + Send + Sync>, arg: S) -> Cleanup {
    let p = ptr.raw() as *mut u8;
    if p.is_null() {
        crate::panic::go_panic(Iface::new(GoString::from_str("runtime.AddCleanup: ptr is nil")))
    }
    let kind = S::go_type().kind;
    if (kind == crate::iface::Kind::Pointer || kind == crate::iface::Kind::UnsafePointer) && std::mem::size_of::<S>() == std::mem::size_of::<usize>() {
        // SAFETY: a pointer is one word.
        let pointer = unsafe { std::mem::transmute_copy::<S, *mut u8>(&arg) };
        if pointer == p {
            crate::panic::go_panic(Iface::new(GoString::from_str("runtime.AddCleanup: ptr is equal to arg, cleanup will never run")))
        }
        if keeps_alive(pointer as usize, S::go_type().elem.map(|e| e()), p, T::go_type()) {
            crate::panic::go_panic(Iface::new(GoString::from_str("runtime.AddCleanup: ptr is within arg, cleanup will never run")))
        }
    }
    // The closure and its argument go to the finalizer goroutine.
    struct Pending<S>(crate::func::Func<dyn Fn(S) + Send + Sync>, S);
    // SAFETY: Go values may move between goroutines, which run on any
    // thread.
    unsafe impl<S> Send for Pending<S> {}
    let pending = Pending(cleanup, arg);
    match crate::gc::add_cleanup(
        p,
        Box::new(move || {
            let pending = pending;
            (pending.0.get())(pending.1)
        }),
    ) {
        Some((id, key)) => Cleanup { id, ptr: Uintptr(key) },
        None => Cleanup::zero(),
    }
}

pub fn Breakpoint() {
    fatal("breakpoint")
}

pub fn Gosched() {
    crate::sched::yield_now()
}

pub fn Goexit() {
    crate::panic::goexit()
}

/// runtime.Frame: what runtime.Frames reports of one call.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Frame {
    pub PC: Uintptr,
    pub Func: Ptr<Func>,
    pub Function: GoString,
    pub File: GoString,
    pub Line: isize,
    pub startLine: isize,
    pub Entry: Uintptr,
    pub funcInfo: funcInfo,
}

crate::go_metadata!(struct Frame ("runtime.Frame", "runtime", std::mem::size_of::<Self>(), comparable) {
    exported PC: Uintptr,
    exported Func: Ptr<Func>,
    exported Function: GoString,
    exported File: GoString,
    exported Line: isize,
    private startLine: isize,
    exported Entry: Uintptr,
    private funcInfo: funcInfo,
}
    runtime
);

/// What gc's linker knows of a function: here nothing but its address,
/// which is its *Func's.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct funcInfo {
    pub _func: Ptr<_func>,
    pub datap: Ptr<moduledata>,
}

crate::go_metadata!(struct funcInfo ("runtime.funcInfo", "runtime", std::mem::size_of::<Self>(), comparable) {
    private [embedded] _func: Ptr<_func>,
    private datap: Ptr<moduledata>,
});

#[derive(Clone, Copy)]
#[repr(C)]
pub struct _func {}

crate::go_metadata!(struct _func ("runtime._func", "runtime", 0, comparable) {});

#[derive(Clone, Copy)]
#[repr(C)]
pub struct moduledata {}

crate::go_metadata!(struct moduledata ("runtime.moduledata", "runtime", 0, comparable) {});

static MODULE: moduledata = moduledata {};

/// runtime.Frames: as gc's, two frames ahead of what Next returned, so
/// that Next can say whether there are more.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Frames {
    pub callers: crate::slice::Slice<Uintptr>,
    pub nextPC: Uintptr,
    pub frames: crate::slice::Slice<Frame>,
    pub frameStore: [Frame; 2],
}

crate::go_metadata!(struct Frames ("runtime.Frames", "runtime", std::mem::size_of::<Self>(), plain) {
    private callers: crate::slice::Slice<Uintptr>,
    private nextPC: Uintptr,
    private frames: crate::slice::Slice<Frame>,
    private frameStore: [Frame; 2],
}
    runtime
);

#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Func {
    pub entry: usize,
}
impl Zero for Func {
    fn zero() -> Self {
        Func { entry: 0 }
    }
}

impl Func {
    /// The function's name; "" for a nil *Func, as Go's.
    pub fn Name(f: Ptr<Func>) -> GoString {
        match func_frame(f) {
            Some(e) => GoString::from_str(e.function),
            None => GoString::lit(""),
        }
    }
    pub fn Entry(f: Ptr<Func>) -> Uintptr {
        Uintptr(f.load().entry)
    }
    /// The file and line of a program counter in the function, or the
    /// function's own start for one that is not.
    pub fn FileLine(f: Ptr<Func>, Uintptr(pc): Uintptr) -> (GoString, isize) {
        f.load();
        let Some(e) = func_frame(f) else { return (GoString::lit(""), 0) };
        match crate::lines::frame_of(pc) {
            Some(fr) if fr.function == e.function => (GoString::from_str(fr.file), fr.line as isize),
            _ => (GoString::from_str(e.file), e.line as isize),
        }
    }
}

/// The one Func of the function whose entry is `entry`: Go's *Funcs
/// compare equal when they are of one function.
fn func_at(entry: usize) -> Ptr<Func> {
    static FUNCS: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<usize, &'static Func>>> = std::sync::LazyLock::new(Default::default);
    let mut funcs = FUNCS.lock().unwrap_or_else(|e| e.into_inner());
    let func: &'static Func = funcs.entry(entry).or_insert_with(|| Box::leak(Box::new(Func { entry })));
    Ptr::from_raw(std::ptr::from_ref(func).cast_mut())
}

/// The frame of a function's entry: its name, file and first line.
fn func_frame(f: Ptr<Func>) -> Option<crate::lines::GoFrame> {
    if f.is_nil() {
        return None;
    }
    crate::lines::frame_of(f.load().entry)
}

/// The function a program counter is in: the Go function of one that
/// Callers or Caller reported, or none.
pub fn FuncForPC(Uintptr(pc): Uintptr) -> Ptr<Func> {
    if let Some(fr) = crate::lines::frame_of(pc).or_else(|| crate::lines::frame_of(pc.wrapping_sub(1))) {
        return func_at(entry_pc(fr));
    }
    // A function value's code, as Value.Pointer gives it.
    match crate::func::entry_at(pc) {
        Some(fr) => func_at(crate::lines::pc_of(fr)),
        None => Zero::zero(),
    }
}

/// The program counter of a frame's function's entry.
fn entry_pc(fr: crate::lines::GoFrame) -> usize {
    let line = crate::lines::entry_line(fr.function, fr.file);
    crate::lines::pc_of(crate::lines::GoFrame { line, ..fr })
}

impl GoHash for Func {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

impl crate::go::GoType for Func {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_comparable::<Self>("runtime.Func", "runtime", crate::iface::Kind::Struct, 0, <Self as crate::native::RuntimeMethods>::value_methods, crate::go::Parts::Struct(|| vec![crate::iface::Field::new::<()>("opaque", 0, "runtime", false, "")]))
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct StackRecord {
    pub Stack0: [Uintptr; 32],
}

crate::go_metadata!(struct StackRecord ("runtime.StackRecord", "runtime", std::mem::size_of::<Self>(), comparable) {
    exported Stack0: [Uintptr; 32],
}
    runtime
);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct MemProfileRecord {
    pub AllocBytes: i64,
    pub FreeBytes: i64,
    pub AllocObjects: i64,
    pub FreeObjects: i64,
    pub Stack0: [Uintptr; 32],
}

crate::go_metadata!(struct MemProfileRecord ("runtime.MemProfileRecord", "runtime", std::mem::size_of::<Self>(), comparable) {
    exported AllocBytes: i64,
    exported FreeBytes: i64,
    exported AllocObjects: i64,
    exported FreeObjects: i64,
    exported Stack0: [Uintptr; 32],
}
    runtime
);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct BlockProfileRecord {
    pub Count: i64,
    pub Cycles: i64,
    pub StackRecord: StackRecord,
}

crate::go_metadata!(struct BlockProfileRecord ("runtime.BlockProfileRecord", "runtime", std::mem::size_of::<Self>(), comparable) {
    exported Count: i64,
    exported Cycles: i64,
    exported [embedded] StackRecord: StackRecord,
}
    runtime
);

/// The program counters of a record's stack, up to the first 0.
fn stack_of(s: Ptr<[Uintptr; 32]>) -> crate::slice::Slice<Uintptr> {
    let end = (0..32).find(|&i| s.elem(i).load().0 == 0);
    s.slice(None, end, None)
}

impl StackRecord {
    pub fn Stack(r: Ptr<StackRecord>) -> crate::slice::Slice<Uintptr> {
        stack_of(crate::addr!(r.Stack0))
    }
}

impl MemProfileRecord {
    pub fn InUseBytes(r: Ptr<MemProfileRecord>) -> i64 {
        crate::get!(r.AllocBytes) - crate::get!(r.FreeBytes)
    }
    pub fn InUseObjects(r: Ptr<MemProfileRecord>) -> i64 {
        crate::get!(r.AllocObjects) - crate::get!(r.FreeObjects)
    }
    pub fn Stack(r: Ptr<MemProfileRecord>) -> crate::slice::Slice<Uintptr> {
        stack_of(crate::addr!(r.Stack0))
    }
}

// ---- Profiles: the runtime samples nothing, so a profile cannot be
// read. The rates keep their settings.

fn no_profiles(what: &str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_str(&format!("go2rust: runtime.{what} is not supported: the runtime keeps no profiles"))))
}

static MEM_PROFILE_RATE: std::sync::OnceLock<Ptr<isize>> = std::sync::OnceLock::new();

/// runtime.MemProfileRate, the variable.
pub fn MemProfileRate() -> Ptr<isize> {
    MEM_PROFILE_RATE.get_or_init(|| Ptr::new(512 * 1024)).clone()
}

static MUTEX_PROFILE_FRACTION: AtomicIsize = AtomicIsize::new(0);

/// SetMutexProfileFraction sets the rate, and a negative rate reads it.
pub fn SetMutexProfileFraction(rate: isize) -> isize {
    if rate < 0 {
        return MUTEX_PROFILE_FRACTION.load(SeqCst);
    }
    MUTEX_PROFILE_FRACTION.swap(rate, SeqCst)
}

/// SetBlockProfileRate: a setting, as the block profile is not kept.
pub fn SetBlockProfileRate(_rate: isize) {}

/// SetCPUProfileRate(0) stops a CPU profile, which never started.
pub fn SetCPUProfileRate(hz: isize) {
    if hz > 0 {
        no_profiles("SetCPUProfileRate");
    }
}

pub fn MemProfile(_p: crate::slice::Slice<MemProfileRecord>, _inuse_zero: bool) -> (isize, bool) {
    no_profiles("MemProfile")
}

pub fn BlockProfile(_p: crate::slice::Slice<BlockProfileRecord>) -> (isize, bool) {
    no_profiles("BlockProfile")
}

pub fn MutexProfile(_p: crate::slice::Slice<BlockProfileRecord>) -> (isize, bool) {
    no_profiles("MutexProfile")
}

pub fn ThreadCreateProfile(_p: crate::slice::Slice<StackRecord>) -> (isize, bool) {
    no_profiles("ThreadCreateProfile")
}

pub fn GoroutineProfile(_p: crate::slice::Slice<StackRecord>) -> (isize, bool) {
    no_profiles("GoroutineProfile")
}

// ---- The execution tracer, which is not implemented: StartTrace fails,
// so runtime/trace.Start returns its error.

pub fn StartTrace() -> crate::go::error {
    crate::panic::error_value("go2rust: the execution tracer is not supported").to::<crate::go::error>()
}

pub fn StopTrace() {}

/// Nothing is traced, so there is no more data.
pub fn ReadTrace() -> crate::slice::Slice<u8> {
    crate::slice::Slice::nil()
}

pub const GOOS: GoString = GoString::lit(crate::platform::GOOS);
pub const GOARCH: GoString = GoString::lit(crate::platform::GOARCH);
pub const Compiler: GoString = GoString::lit("gc");

/// The version of the Go toolchain the program was translated with.
pub fn Version() -> GoString {
    GoString::lit(env!("GO2RUST_GOVERSION"))
}

pub fn NumGoroutine() -> isize {
    crate::sched::live() as isize
}

/// A full collection. Go's blocks its caller while the collection
/// marks and sweeps, and other goroutines run meanwhile; this collector
/// stops every thread instead, and the caller yields after it.
pub fn GC() {
    crate::sched::collect_in_turns(crate::gc::collect)
}

// Call stacks: the Go frames of the goroutine, from the translator's
// tables of Go positions (crate::lines). Callers' frame 0 is
// runtime.Callers itself, as gc reports it; Caller's is its caller.

/// Fills pc with the program counters of the goroutine's frames from
/// the skip-th, and says how many.
pub fn Callers(skip: isize, pc: crate::slice::Slice<Uintptr>) -> isize {
    let mut frames = crate::lines::stack();
    if frames.is_empty() {
        return 0;
    }
    let callers = crate::lines::GoFrame { function: "runtime.Callers", file: runtime_file("extern.go"), line: crate::lines::go_line(env!("GO2RUST_CALLERS_LINE")), takes_arguments: true };
    frames.insert(0, callers);
    let mut n = 0;
    for f in frames.into_iter().skip(skip.max(0) as usize) {
        if n >= pc.len() {
            break;
        }
        pc.set(n, Uintptr(crate::lines::pc_of(f)));
        n += 1;
    }
    n
}

/// The program counter, file and line of the skip-th caller of Caller.
pub fn Caller(skip: isize) -> (Uintptr, GoString, isize, bool) {
    match crate::lines::stack().into_iter().nth(skip.max(0) as usize) {
        Some(f) => (Uintptr(crate::lines::pc_of(f)), GoString::from_str(f.file), f.line as isize, f.line != 0),
        None => (Uintptr(0), GoString::lit(""), 0, false),
    }
}

/// A file of gc's runtime, as its frames name it.
fn runtime_file(name: &str) -> &'static str {
    let path = format!("{}/runtime/{name}", env!("GO2RUST_GO_SOURCE"));
    Box::leak(path.into_boxed_str())
}

pub fn CallersFrames(callers: crate::slice::Slice<Uintptr>) -> Ptr<Frames> {
    let f = Ptr::new(Frames::zero());
    crate::set!(f.callers = callers);
    crate::set!(f.frames = crate::addr!(f.frameStore).slice(None, Some(0), None));
    f
}

impl Frames {
    /// The next frame, and whether there are more.
    pub fn Next(f: Ptr<Frames>) -> (Frame, bool) {
        while crate::get!(f.frames).len() < 2 {
            let callers = crate::get!(f.callers);
            if callers.len() == 0 {
                break;
            }
            crate::set!(f.callers = callers.slice(Some(1), None, None));
            if let Some(frame) = frame_at(callers.get(0)) {
                crate::set!(f.frames = crate::get!(f.frames).append(&[frame]));
            }
        }
        let frames = crate::get!(f.frames);
        if frames.len() == 0 {
            return (Frame::zero(), false);
        }
        let frame = frames.get(0);
        let store = crate::addr!(f.frameStore);
        if frames.len() == 1 {
            crate::set!(f.frames = store.slice(None, Some(0), None));
            return (frame, crate::get!(f.callers).len() > 0);
        }
        store.elem(0).store(frames.get(1));
        crate::set!(f.frames = store.slice(None, Some(1), None));
        (frame, true)
    }
}

/// The frame of a return address that Callers reported.
fn frame_at(Uintptr(pc): Uintptr) -> Option<Frame> {
    let fr = crate::lines::frame_of(pc.wrapping_sub(1))?;
    let entry = entry_pc(fr);
    let func = func_at(entry);
    Some(Frame {
        PC: Uintptr(pc.wrapping_sub(1)),
        Func: func,
        Function: GoString::from_str(fr.function),
        File: GoString::from_str(fr.file),
        Line: fr.line as isize,
        startLine: crate::lines::frame_of(entry).map(|e| e.line as isize).unwrap_or(0),
        Entry: Uintptr(entry),
        funcInfo: funcInfo { _func: func.cast(), datap: Ptr::from_raw(std::ptr::from_ref(&MODULE).cast_mut()) },
    })
}

/// The goroutine's stack as Go prints it, as much as fits in buf.
pub fn Stack(buf: crate::slice::Slice<u8>, _all: bool) -> isize {
    let text = crate::lines::traceback();
    let src = crate::slice::Slice::from(text.into_bytes());
    crate::slice::copy(&buf, &src)
}

/// runtime.Error: the errors the runtime panics with.
#[repr(transparent)]
pub struct Error(pub crate::iface::NonEmpty);
crate::go_interface!(Error: NonEmpty);

impl crate::go::GoType for Error {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_interface::<Self>("runtime.Error", "runtime", &["Error() string", "RuntimeError()"], || {
            vec![<crate::func::Func<dyn Fn() -> GoString + Send + Sync> as crate::go::GoType>::go_type, <crate::func::Func<dyn Fn() + Send + Sync> as crate::go::GoType>::go_type]
        })
    }
}

impl Error {
    pub fn Error(i: &crate::iface::NonEmpty) -> GoString {
        let f = i.method::<fn(crate::iface::Receiver) -> GoString>(0);
        f(i.receiver())
    }
    pub fn RuntimeError(i: &crate::iface::NonEmpty) {
        let f = i.method::<fn(crate::iface::Receiver)>(1);
        f(i.receiver())
    }
}

pub fn LockOSThread() {
    crate::sched::lock_to_thread()
}

pub fn UnlockOSThread() {
    crate::sched::unlock_from_thread()
}

/// A goroutine entering or leaving a system call: each goroutine has a
/// thread of its own, so a blocking call blocks only it.
pub fn entersyscall() {}

pub fn exitsyscall() {}

// ---- MemStats.

macro_rules! mem_stats {
    ($($f:ident: $t:ty),* $(,)?) => {
        /// runtime.MemStats, laid out as Go's.
        #[derive(Clone, Copy, PartialEq)]
        #[repr(C)]
        pub struct MemStats {
            $(pub $f: $t,)*
        }
        impl Zero for MemStats {
            fn zero() -> Self {
                MemStats { $($f: Zero::zero(),)* }
            }
        }
        impl GoHash for MemStats {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                $(GoHash::go_hash(&self.$f, h);)*
            }
        }
        impl crate::go::GoType for MemStats {
            fn go_type() -> &'static crate::iface::Type {
                crate::go::describe_comparable::<Self>(
                    "runtime.MemStats",
                    "runtime",
                    crate::iface::Kind::Struct,
                    std::mem::size_of::<Self>(),
                    <Self as crate::native::RuntimeMethods>::value_methods,
                    crate::go::Parts::Struct(|| vec![$(crate::iface::Field::new::<$t>(stringify!($f), std::mem::offset_of!(MemStats, $f), "", false, "")),*]),
                )
            }
            fn ptr_methods() -> Vec<crate::iface::Method> {
                <Self as crate::native::RuntimeMethods>::pointer_methods()
            }
        }
    };
}

mem_stats!(
    Alloc: u64, TotalAlloc: u64, Sys: u64, Lookups: u64, Mallocs: u64, Frees: u64,
    HeapAlloc: u64, HeapSys: u64, HeapIdle: u64, HeapInuse: u64, HeapReleased: u64, HeapObjects: u64,
    StackInuse: u64, StackSys: u64, MSpanInuse: u64, MSpanSys: u64, MCacheInuse: u64, MCacheSys: u64,
    BuckHashSys: u64, GCSys: u64, OtherSys: u64, NextGC: u64, LastGC: u64, PauseTotalNs: u64,
    PauseNs: [u64; 256], PauseEnd: [u64; 256], NumGC: u32, NumForcedGC: u32, GCCPUFraction: f64,
    EnableGC: bool, DebugGC: bool, BySize: [SizeClass; 61],
);

type SizeClass = super::shapes::Struct_Size_Mallocs_Frees_5c56fa_<u32, u64, u64>;

/// runtime.ReadMemStats: the collector's heap, in Go's terms. What the
/// collector does not count (objects, stacks, the allocator's own
/// structures, pauses, each size's own) reads zero.
pub fn ReadMemStats(m: Ptr<MemStats>) {
    let s = crate::gc::stats();
    let inuse = (s.heap - s.free - s.unmapped) as u64;
    let mut ms = MemStats::zero();
    ms.Alloc = inuse;
    ms.HeapAlloc = inuse;
    ms.HeapInuse = inuse;
    ms.TotalAlloc = s.total as u64;
    ms.Sys = s.heap as u64;
    ms.HeapSys = s.heap as u64;
    ms.HeapIdle = (s.free + s.unmapped) as u64;
    ms.HeapReleased = s.unmapped as u64;
    ms.NumGC = s.collections as u32;
    ms.EnableGC = true;
    for (class, size) in ms.BySize.iter_mut().zip(crate::slice::CLASS_TO_SIZE) {
        class.Size = size as u32;
    }
    m.store(ms);
}

fn error_of(message: Iface) -> crate::go::error {
    crate::go::error(NonEmpty::of(message, <crate::go::error as crate::go::GoType>::go_type()))
}

pub fn overflowError() -> Ptr<crate::go::error> {
    static SHARED: OnceLock<Ptr<crate::go::error>> = OnceLock::new();
    *SHARED.get_or_init(|| Ptr::new(error_of(Iface::new(errorString(GoString::lit("integer overflow"))))))
}

pub fn divideError() -> Ptr<crate::go::error> {
    static SHARED: OnceLock<Ptr<crate::go::error>> = OnceLock::new();
    *SHARED.get_or_init(|| Ptr::new(error_of(Iface::new(errorString(GoString::lit("integer divide by zero"))))))
}

pub fn zeroVal() -> Ptr<[u8; 1024]> {
    static SHARED: OnceLock<Ptr<[u8; 1024]>> = OnceLock::new();
    *SHARED.get_or_init(Ptr::new_zero)
}

pub(crate) fn assignment_to_a_nil_map() -> crate::go::error {
    error_of(Iface::new(plainError(GoString::lit("assignment to entry in nil map"))))
}

pub trait LinkedPointer: Copy {
    fn address(self) -> *mut u8;
    fn at(address: *mut u8) -> Self;
}

impl LinkedPointer for UPtr {
    fn address(self) -> *mut u8 {
        self.p
    }

    fn at(address: *mut u8) -> UPtr {
        UPtr { p: address }
    }
}

impl<T> LinkedPointer for Ptr<T> {
    fn address(self) -> *mut u8 {
        self.raw() as *mut u8
    }

    fn at(address: *mut u8) -> Ptr<T> {
        Ptr::from_raw(address as *mut T)
    }
}

const LARGEST_ALLOCATION: usize = 1 << 48;

fn allocate(size: usize, holds_pointers: bool) -> *mut u8 {
    if size > 0 && !holds_pointers {
        return crate::gc::alloc_no_pointers::<u8>(size);
    }
    super::reflect::zeroed(size).p
}

pub fn mallocgc<T: LinkedPointer>(Uintptr(size): Uintptr, typ: T, _needzero: bool) -> UPtr {
    let typ = typ.address() as *const AbiType;
    UPtr { p: allocate(size, !typ.is_null() && unsafe { (*typ).ptr_bytes } > 0) }
}

pub fn newarray<T: LinkedPointer>(typ: T, n: isize) -> UPtr {
    let typ = unsafe { &*(typ.address() as *const AbiType) };
    let size = usize::try_from(n).ok().and_then(|n| typ.size_.checked_mul(n)).filter(|&size| size <= LARGEST_ALLOCATION);
    let Some(size) = size else { crate::panic::plain_runtime_error("runtime: allocation size out of range") };
    UPtr { p: allocate(size, typ.ptr_bytes > 0) }
}

pub fn growslice<P: LinkedPointer, T: LinkedPointer, S>(old: P, new_len: isize, old_cap: isize, num: isize, typ: T) -> S {
    let typ = unsafe { &*(typ.address() as *const AbiType) };
    let too_long = || crate::panic::runtime_error("growslice: len out of range");
    let Ok(len) = usize::try_from(new_len) else { too_long() };
    let (data, cap) = match typ.size_ {
        0 => (allocate(0, false), len),
        size => {
            let cap = crate::slice::grow_cap(len, old_cap as usize, size, typ.ptr_bytes == 0);
            let Some(bytes) = cap.checked_mul(size).filter(|&bytes| cap >= len && bytes <= LARGEST_ALLOCATION) else { too_long() };
            let data = allocate(bytes, typ.ptr_bytes > 0);
            unsafe { std::ptr::copy_nonoverlapping(old.address(), data, (new_len - num) as usize * size) };
            (data, cap)
        }
    };
    super::reflect::slice_of_parts(UPtr { p: data }, len, cap)
}

pub fn makemap<T: LinkedPointer, M: LinkedPointer, R: LinkedPointer>(typ: T, hint: isize, m: M) -> R {
    assert!(m.address().is_null(), "go2rust: runtime.makemap was given memory for the map");
    R::at(crate::map::new_object(typ.address() as *const crate::abi::MapType, hint.max(0) as usize))
}

#[repr(C)]
struct LinkedIterator {
    key: *const u8,
    elem: *const u8,
    typ: *const crate::abi::MapType,
    iterator: *mut u8,
}

pub fn mapiterinit<T: LinkedPointer, M: LinkedPointer, I: LinkedPointer>(typ: T, m: M, it: I) {
    let runtime = crate::map::runtime();
    let typ = typ.address() as *const crate::abi::MapType;
    let iterator = allocate(runtime.iter_size, true);
    unsafe {
        (runtime.iter_init)(iterator, typ, m.address());
        let (key, elem) = (runtime.iter_next)(iterator);
        *(it.address() as *mut LinkedIterator) = LinkedIterator { key, elem, typ, iterator };
    }
}

pub fn mapiternext<I: LinkedPointer, R: Zero>(it: I) -> R {
    unsafe {
        let it = &mut *(it.address() as *mut LinkedIterator);
        (it.key, it.elem) = (crate::map::runtime().iter_next)(it.iterator);
    }
    R::zero()
}

fn map_element<T: LinkedPointer, M: LinkedPointer>(typ: T, m: M, key: *const u8) -> *const u8 {
    unsafe { (crate::map::runtime().get)(typ.address() as *const crate::abi::MapType, m.address(), key) }
}

fn map_slot<T: LinkedPointer, M: LinkedPointer>(typ: T, m: M, key: *const u8) -> UPtr {
    if m.address().is_null() {
        crate::panic::nil_map_write()
    }
    UPtr { p: unsafe { (crate::map::runtime().assign)(typ.address() as *const crate::abi::MapType, m.address(), key) } }
}

fn found_or_zero(elem: *const u8) -> UPtr {
    UPtr { p: if elem.is_null() { zeroVal().address() } else { elem as *mut u8 } }
}

pub fn mapaccess2<T: LinkedPointer, M: LinkedPointer, K: LinkedPointer>(typ: T, m: M, key: K) -> (UPtr, bool) {
    let elem = map_element(typ, m, key.address());
    (found_or_zero(elem), !elem.is_null())
}

pub fn mapassign<T: LinkedPointer, M: LinkedPointer, K: LinkedPointer>(typ: T, m: M, key: K) -> UPtr {
    map_slot(typ, m, key.address())
}

pub fn mapassign_fast32ptr<T: LinkedPointer, M: LinkedPointer, K: LinkedPointer>(typ: T, m: M, key: K) -> UPtr {
    map_slot(typ, m, &key as *const K as *const u8)
}

pub fn mapassign_fast64ptr<T: LinkedPointer, M: LinkedPointer, K: LinkedPointer>(typ: T, m: M, key: K) -> UPtr {
    map_slot(typ, m, &key as *const K as *const u8)
}

pub fn mapdelete<T: LinkedPointer, M: LinkedPointer, K: LinkedPointer>(typ: T, m: M, key: K) {
    unsafe { (crate::map::runtime().delete)(typ.address() as *const crate::abi::MapType, m.address(), key.address()) }
}

macro_rules! map_functions_by_key {
    ($($key:ty { pub fn $access:ident; pub fn $assign:ident; })*) => { $(
        pub fn $access<T: LinkedPointer, M: LinkedPointer>(typ: T, m: M, key: $key) -> (UPtr, bool) {
            mapaccess2(typ, m, Ptr::from_raw(&key as *const $key as *mut $key))
        }

        pub fn $assign<T: LinkedPointer, M: LinkedPointer>(typ: T, m: M, key: $key) -> UPtr {
            mapassign(typ, m, Ptr::from_raw(&key as *const $key as *mut $key))
        }
    )* };
}
map_functions_by_key! {
    u32 { pub fn mapaccess2_fast32; pub fn mapassign_fast32; }
    u64 { pub fn mapaccess2_fast64; pub fn mapassign_fast64; }
    GoString { pub fn mapaccess2_faststr; pub fn mapassign_faststr; }
}
