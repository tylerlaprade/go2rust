//! The runtime package's functions that Go programs and the standard
//! library call.

use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};

use crate::iface::{GoHash, Iface};
use crate::mem::{Ptr, Zero};
use crate::string::GoString;

static MAXPROCS: AtomicIsize = AtomicIsize::new(0);

fn ncpu() -> isize {
    std::thread::available_parallelism().map(|n| n.get() as isize).unwrap_or(1)
}

pub fn NumCPU() -> isize {
    ncpu()
}

/// GOMAXPROCS reports and sets the setting, which changes nothing here:
/// every goroutine is a thread.
pub fn GOMAXPROCS(n: isize) -> isize {
    let mut prev = MAXPROCS.load(SeqCst);
    if prev == 0 {
        prev = std::env::var("GOMAXPROCS").ok().and_then(|v| v.parse().ok()).filter(|&v: &isize| v > 0).unwrap_or_else(ncpu);
    }
    MAXPROCS.store(if n > 0 { n } else { prev }, SeqCst);
    prev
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
    let p = unsafe { *(obj.data_ptr() as *const *mut u8) };
    if p.is_null() {
        fatal("runtime.SetFinalizer: pointer not in allocated block")
    }
    let f = match finalizer.t {
        None => None,
        Some(ft) => {
            let crate::iface::Ops::Func { call, .. } = ft.ops else {
                fatal(&format!("runtime.SetFinalizer: second argument is {}, not a function", ft.name))
            };
            if ft.params.len() != 1 {
                fatal(&format!("runtime.SetFinalizer: cannot pass {} to finalizer {}", ot.name, ft.name))
            }
            let fin: crate::mem::Gc<crate::iface::Val> = finalizer.v.expect("go2rust: a non-nil function value has a box");
            Some(Box::new(move |p: *mut u8| {
                // obj, rebuilt from its address: the finalizer must not
                // hold obj itself, or obj would never be unreachable.
                let arg = Iface::with_type_arc(ot, unsafe { (ot.boxv)(&p as *const *mut u8 as *const u8) });
                call(&*fin, vec![arg]);
            }) as crate::gc::Finalizer)
        }
    };
    if crate::gc::set_finalizer(p, f) == Some(false) {
        fatal("runtime.SetFinalizer: pointer not at beginning of allocated block")
    }
}

/// Go's throw: a fatal error that recover cannot stop.
fn fatal(msg: &str) -> ! {
    crate::print::flush_stdout();
    crate::print::write_fd(2, format!("fatal error: {msg}\n").as_bytes());
    std::process::exit(2)
}

/// A breakpoint trap. With no debugger attached, Go's runtime takes the
/// SIGTRAP as a crash: it prints the signal and the goroutines, and exits
/// with status 2.
pub fn Breakpoint() {
    crate::print::flush_stdout();
    crate::print::write_fd(2, b"SIGTRAP: trace trap\n\ngoroutine 1 [running]:\nmain.main()\n");
    std::process::exit(2)
}

pub fn Gosched() {
    std::thread::yield_now()
}

pub fn Goexit() {
    crate::panic::goexit()
}

/// runtime.Frame: what runtime.Frames reports of one call.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Frame {
    pub PC: usize,
    pub Func_: Ptr<Func_>,
    pub Function: GoString,
    pub File: GoString,
    pub Line: isize,
    pub startLine: isize,
    pub Entry: usize,
    pub funcInfo: funcInfo,
}
impl Zero for Frame {
    fn zero() -> Self {
        Frame { PC: 0, Func_: Zero::zero(), Function: Zero::zero(), File: Zero::zero(), Line: 0, startLine: 0, Entry: 0, funcInfo: Zero::zero() }
    }
}
impl GoHash for Frame {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.PC, h);
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct Frames {
    pub pcs: crate::slice::Slice<usize>,
}
impl Zero for Frames {
    fn zero() -> Self {
        Frames { pcs: Zero::zero() }
    }
}

/// runtime.Func, spelled Func_ as the rules spell a Go name that is the
/// runtime's: a function the program counter tables know, which there
/// are none of here.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Func_ {
    pub opaque: (),
}
impl Zero for Func_ {
    fn zero() -> Self {
        Func_ { opaque: () }
    }
}

impl Func_ {
    /// The function's name; "" for a nil *Func, as Go's.
    pub fn Name(f: Ptr<Func_>) -> GoString {
        if f.is_nil() {
            return GoString::lit("");
        }
        no_stacks("Func.Name")
    }
    pub fn Entry(f: Ptr<Func_>) -> usize {
        if f.is_nil() {
            return 0;
        }
        no_stacks("Func.Entry")
    }
    pub fn FileLine(f: Ptr<Func_>, _pc: usize) -> (GoString, isize) {
        if f.is_nil() {
            return (GoString::lit(""), 0);
        }
        no_stacks("Func.FileLine")
    }
}

/// The function a program counter is in: none, as no program counter
/// comes from a Go function's code here (Callers panics).
pub fn FuncForPC(_pc: usize) -> Ptr<Func_> {
    Zero::zero()
}

impl GoHash for Func_ {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

impl crate::go::GoType for Func_ {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_comparable::<Self>("runtime.Func", "runtime", crate::iface::Kind::Struct, 0, || vec![], crate::go::Parts::Struct(|| vec![]))
    }
}

impl crate::go::GoType for funcInfo {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_comparable::<Self>("runtime.funcInfo", "runtime", crate::iface::Kind::Struct, 0, || vec![], crate::go::Parts::Struct(|| vec![]))
    }
}

impl crate::go::GoType for Frame {
    fn go_type() -> &'static crate::iface::Type {
        use crate::iface::Field;
        use std::mem::offset_of;
        crate::go::describe_comparable::<Self>(
            "runtime.Frame",
            "runtime",
            crate::iface::Kind::Struct,
            std::mem::size_of::<Self>(),
            || vec![],
            crate::go::Parts::Struct(|| {
                vec![
                    Field::new::<usize>("PC", offset_of!(Frame, PC), true, false, ""),
                    Field::new::<Ptr<Func_>>("Func", offset_of!(Frame, Func_), true, false, ""),
                    Field::new::<GoString>("Function", offset_of!(Frame, Function), true, false, ""),
                    Field::new::<GoString>("File", offset_of!(Frame, File), true, false, ""),
                    Field::new::<isize>("Line", offset_of!(Frame, Line), true, false, ""),
                    Field::new::<isize>("startLine", offset_of!(Frame, startLine), false, false, ""),
                    Field::new::<usize>("Entry", offset_of!(Frame, Entry), true, false, ""),
                    Field::new::<funcInfo>("funcInfo", offset_of!(Frame, funcInfo), false, false, ""),
                ]
            }),
        )
    }
}

macro_rules! runtime_struct {
    ($name:ident, $go:expr, $($f:ident: $t:ty),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq)]
        #[repr(C)]
        pub struct $name {
            $(pub $f: $t,)*
        }
        impl Zero for $name {
            fn zero() -> Self {
                $name { $($f: Zero::zero(),)* }
            }
        }
        impl GoHash for $name {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                $(GoHash::go_hash(&self.$f, h);)*
            }
        }
        impl crate::go::GoType for $name {
            fn go_type() -> &'static crate::iface::Type {
                crate::go::describe_comparable::<Self>(
                    $go,
                    "runtime",
                    crate::iface::Kind::Struct,
                    std::mem::size_of::<Self>(),
                    || vec![],
                    crate::go::Parts::Struct(|| vec![$(crate::iface::Field::new::<$t>(stringify!($f), std::mem::offset_of!($name, $f), true, false, "")),*]),
                )
            }
        }
    };
}

runtime_struct!(StackRecord, "runtime.StackRecord", Stack0: [usize; 32]);
runtime_struct!(MemProfileRecord, "runtime.MemProfileRecord", AllocBytes: i64, FreeBytes: i64, AllocObjects: i64, FreeObjects: i64, Stack0: [usize; 32]);
runtime_struct!(BlockProfileRecord, "runtime.BlockProfileRecord", Count: i64, Cycles: i64, StackRecord: StackRecord);

/// The program counters of a record's stack, up to the first 0.
fn stack_of(s: &[usize; 32]) -> crate::slice::Slice<usize> {
    let n = s.iter().position(|&pc| pc == 0).unwrap_or(32);
    crate::slice::Slice::from(s[..n].to_vec())
}

impl StackRecord {
    pub fn Stack(r: Ptr<StackRecord>) -> crate::slice::Slice<usize> {
        r.with(|r| stack_of(&r.Stack0))
    }
}

impl MemProfileRecord {
    pub fn InUseBytes(r: Ptr<MemProfileRecord>) -> i64 {
        r.with(|r| r.AllocBytes - r.FreeBytes)
    }
    pub fn InUseObjects(r: Ptr<MemProfileRecord>) -> i64 {
        r.with(|r| r.AllocObjects - r.FreeObjects)
    }
    pub fn Stack(r: Ptr<MemProfileRecord>) -> crate::slice::Slice<usize> {
        r.with(|r| stack_of(&r.Stack0))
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
    crate::go::error(crate::panic::error_value("go2rust: the execution tracer is not supported"))
}

pub fn StopTrace() {}

/// Nothing is traced, so there is no more data.
pub fn ReadTrace() -> crate::slice::Slice<u8> {
    crate::slice::Slice::nil()
}

#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct funcInfo {
    pub opaque: (),
}
impl Zero for funcInfo {
    fn zero() -> Self {
        funcInfo { opaque: () }
    }
}
impl GoHash for funcInfo {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

pub const GOOS: GoString = GoString::lit("linux");
#[cfg(target_arch = "x86_64")]
pub const GOARCH: GoString = GoString::lit("amd64");
#[cfg(target_arch = "aarch64")]
pub const GOARCH: GoString = GoString::lit("arm64");
pub const Compiler: GoString = GoString::lit("gc");

/// The version of the Go toolchain the program was translated with.
pub fn Version() -> GoString {
    GoString::lit(env!("GO2RUST_GOVERSION"))
}

pub fn NumGoroutine() -> isize {
    crate::sched::live() as isize
}

/// A full collection.
pub fn GC() {
    crate::gc::collect()
}

// Call stacks: Go records a program counter per frame; the Rust here has
// no table from addresses back to Go functions and lines. Caller says
// so with ok false, as Go's API lets it; Callers finds no frames, and
// Stack writes a line that says why there are none. Anything that would
// need a frame's function panics.
fn no_stacks(what: &str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_str(&format!("go2rust: runtime.{what} is not supported: no Go call stack information"))))
}

/// No program counters are recorded.
pub fn Callers(_skip: isize, _pc: crate::slice::Slice<usize>) -> isize {
    0
}

/// The caller's file and line are not recoverable: ok is false.
pub fn Caller(_skip: isize) -> (usize, GoString, isize, bool) {
    (0, GoString::lit(""), 0, false)
}

pub fn CallersFrames(pcs: crate::slice::Slice<usize>) -> Ptr<Frames> {
    if pcs.len() > 0 {
        no_stacks("CallersFrames");
    }
    Ptr::new(Frames { pcs })
}

impl Frames {
    /// No frames: Callers records none.
    pub fn Next(_f: Ptr<Frames>) -> (Frame, bool) {
        (Frame::zero(), false)
    }
}

/// In place of the goroutine's stack, a line saying it is not recorded
/// (goroutines have no IDs here either), as much as fits in buf.
pub fn Stack(buf: crate::slice::Slice<u8>, _all: bool) -> isize {
    let src = crate::slice::Slice::from(b"(go2rust: no Go call stack information)\n".to_vec());
    crate::slice::copy(&buf, &src)
}

/// runtime.Error: the errors the runtime panics with.
#[repr(transparent)]
pub struct Error(pub Iface);
crate::go_interface!(Error);

impl crate::go::GoType for Error {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_interface::<Self>("runtime.Error", "runtime", &["Error() string", "RuntimeError()"], || {
            vec![<crate::func::Func<dyn Fn() -> GoString + Send + Sync> as crate::go::GoType>::go_type, <crate::func::Func<dyn Fn() + Send + Sync> as crate::go::GoType>::go_type]
        })
    }
}

impl Error {
    pub fn Error(i: &Iface) -> GoString {
        let f = i.method::<fn(&crate::iface::Val) -> GoString>("Error() string");
        f(i.val())
    }
    pub fn RuntimeError(i: &Iface) {
        let f = i.method::<fn(&crate::iface::Val)>("RuntimeError()");
        f(i.val())
    }
}

/// Each goroutine already runs on a thread of its own, so it stays on
/// its thread without being locked to it.
pub fn LockOSThread() {}

pub fn UnlockOSThread() {}

/// A goroutine entering or leaving a system call: each goroutine has a
/// thread of its own, so a blocking call blocks only it.
pub fn entersyscall() {}

pub fn exitsyscall() {}

// ---- MemStats.

macro_rules! mem_stats {
    ($($f:ident: $t:ty),* $(,)?) => {
        /// runtime.MemStats, laid out as Go's (its last field, BySize, is
        /// not here).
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
                    || vec![],
                    crate::go::Parts::Struct(|| vec![$(crate::iface::Field::new::<$t>(stringify!($f), std::mem::offset_of!(MemStats, $f), true, false, "")),*]),
                )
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
    EnableGC: bool, DebugGC: bool,
);

/// runtime.ReadMemStats: the collector's heap, in Go's terms. What the
/// collector does not count (objects, stacks, the allocator's own
/// structures, pauses) reads zero.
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
    m.store(ms);
}
