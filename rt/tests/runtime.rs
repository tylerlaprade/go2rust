//! Tests of the runtime's machinery that need the collector running: the
//! collector frees what only an unregistered thread holds, and the
//! default test harness runs tests on threads of its own. Each test here
//! runs on a thread the collector knows, one at a time.

use gort::stack::{switch_to, Context, Stack};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

thread_local! {
    static BACK: Cell<*mut Context> = const { Cell::new(std::ptr::null_mut()) };
    static HERE: Cell<*mut Context> = const { Cell::new(std::ptr::null_mut()) };
}

fn back(msg: usize) -> usize {
    unsafe { switch_to(HERE.with(|h| h.get()), BACK.with(|b| b.get()), msg) }
}

fn there(msg: usize) -> usize {
    unsafe { switch_to(BACK.with(|b| b.get()), HERE.with(|h| h.get()), msg) }
}

/// Switches back and forth, with messages each way, allocating and
/// collecting on both stacks: what each stack holds survives, and so do
/// floating-point values across switches.
fn switches_there_and_back() {
    let mut me = Context::thread();
    BACK.with(|b| b.set(&mut *me));
    let kept: Vec<Box<usize>> = (0..1000).map(Box::new).collect();
    let mut c = Context::new(Stack::new(), |mut msg| {
        let held: Vec<Box<usize>> = (0..1000).map(|i| Box::new(i * 2)).collect();
        let x = std::hint::black_box(0.1f64);
        loop {
            gort::gc::collect();
            let y = x * 3.0;
            msg = back(msg + 10 + *held[999] - 1998);
            assert_eq!(x * 3.0, y);
        }
    });
    HERE.with(|h| h.set(&mut *c));
    for i in 0..200 {
        assert_eq!(there(i), i + 10);
        gort::gc::collect();
    }
    assert_eq!(kept.iter().map(|b| **b).sum::<usize>(), 499500);
    assert!(!c.fresh());
}

#[cfg(all(target_arch = "x86_64", windows))]
unsafe fn keeps_vector_registers_across(call: extern "C" fn()) -> bool {
    let set: [[u64; 2]; 10] = std::array::from_fn(|i| [i as u64 + 1, !(i as u64)]);
    let mut kept = [[0u64; 2]; 10];
    unsafe {
        std::arch::asm!(
            "movups xmm6, [r13]", "movups xmm7, [r13 + 16]", "movups xmm8, [r13 + 32]", "movups xmm9, [r13 + 48]", "movups xmm10, [r13 + 64]",
            "movups xmm11, [r13 + 80]", "movups xmm12, [r13 + 96]", "movups xmm13, [r13 + 112]", "movups xmm14, [r13 + 128]", "movups xmm15, [r13 + 144]",
            "sub rsp, 32", "call {call}", "add rsp, 32",
            "movups [r12], xmm6", "movups [r12 + 16], xmm7", "movups [r12 + 32], xmm8", "movups [r12 + 48], xmm9", "movups [r12 + 64], xmm10",
            "movups [r12 + 80], xmm11", "movups [r12 + 96], xmm12", "movups [r12 + 112], xmm13", "movups [r12 + 128], xmm14", "movups [r12 + 144], xmm15",
            in("r12") kept.as_mut_ptr(), call = in(reg) call, in("r13") set.as_ptr(),
            out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _, out("xmm11") _, out("xmm12") _, out("xmm13") _, out("xmm14") _, out("xmm15") _,
            clobber_abi("C"),
        );
    }
    kept == set
}

#[cfg(target_arch = "aarch64")]
unsafe fn keeps_vector_registers_across(call: extern "C" fn()) -> bool {
    let set: [u64; 8] = std::array::from_fn(|i| i as u64 + 1);
    let mut kept = [0u64; 8];
    unsafe {
        std::arch::asm!(
            "ldp d8, d9, [x20]", "ldp d10, d11, [x20, #16]", "ldp d12, d13, [x20, #32]", "ldp d14, d15, [x20, #48]",
            "blr {call}",
            "stp d8, d9, [x21]", "stp d10, d11, [x21, #16]", "stp d12, d13, [x21, #32]", "stp d14, d15, [x21, #48]",
            in("x20") set.as_ptr(), in("x21") kept.as_mut_ptr(), call = in(reg) call,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            clobber_abi("C"),
        );
    }
    kept == set
}

#[cfg(any(windows, target_arch = "aarch64"))]
fn switches_keep_vector_registers() {
    extern "C" fn away() {
        there(0);
    }
    let mut me = Context::thread();
    BACK.with(|b| b.set(&mut *me));
    let mut c = Context::new(Stack::new(), |_| {
        extern "C" fn nothing() {}
        loop {
            assert!(unsafe { keeps_vector_registers_across(nothing) });
            assert!(std::array::from_fn::<f64, 32, _>(|i| std::hint::black_box(i as f64).sqrt()).iter().sum::<f64>() > 0.0);
            back(0);
        }
    });
    HERE.with(|h| h.set(&mut *c));
    for _ in 0..100 {
        assert!(unsafe { keeps_vector_registers_across(away) });
    }
}

thread_local! {
    static HELD: [Cell<*mut u8>; 100] = const { [const { Cell::new(std::ptr::null_mut()) }; 100] };
}

struct CollectsWhenDropped(Vec<Box<usize>>);

static KEPT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Drop for CollectsWhenDropped {
    fn drop(&mut self) {
        gort::gc::collect();
        let others: Vec<Box<usize>> = (0..self.0.len()).map(|_| Box::new(usize::MAX)).collect();
        let kept = self.0.iter().enumerate().filter(|(i, held)| ***held == *i).count();
        assert_eq!(others.len(), self.0.len());
        KEPT.fetch_add(kept, std::sync::atomic::Ordering::SeqCst);
    }
}

fn a_thread_that_ends_keeps_its_state_until_it_drops_it() {
    thread_local! {
        static HELD: std::cell::RefCell<Option<CollectsWhenDropped>> = const { std::cell::RefCell::new(None) };
    }
    for _ in 0..10 {
        gort::gc::spawn(1 << 20, || {
            HELD.with(|h| *h.borrow_mut() = Some(CollectsWhenDropped((0..1000).map(Box::new).collect())));
        })
        .join();
    }
    assert_eq!(KEPT.load(std::sync::atomic::Ordering::SeqCst), 10_000);
}

#[inline(never)]
fn held_and_dropped() -> (Vec<gort::gc::Weak>, Vec<gort::gc::Weak>) {
    let object = || Box::into_raw(Box::new([7u8; 64])) as *mut u8;
    let held = HELD.with(|h| h.iter().map(|c| {
        c.set(object());
        gort::gc::Weak::new(c.get())
    }).collect());
    let dropped = (0..100).map(|_| gort::gc::Weak::new(object())).collect();
    (held, dropped)
}

fn thread_locals_hold_objects() {
    let (held, dropped) = held_and_dropped();
    std::hint::black_box(deep_frames(16));
    gort::gc::collect();
    let live = |of: &[gort::gc::Weak]| of.iter().filter(|w| !w.get().is_null()).count();
    assert_eq!(live(&held), 100);
    assert!(live(&dropped) < 50, "the collector freed only {} of 100", 100 - live(&dropped));
}

#[inline(never)]
fn deep_frames(n: usize) -> usize {
    let pad = [n as u8; 4096];
    if n == 0 {
        return std::hint::black_box(pad)[0] as usize;
    }
    deep_frames(n - 1) + std::hint::black_box(pad)[1] as usize
}

/// A backtrace taken on a goroutine's stack ends at the goroutine's
/// first frame, and frames of a few KiB each touch new pages.
fn backtraces_end_at_the_goroutine() {
    let mut me = Context::thread();
    BACK.with(|b| b.set(&mut *me));
    let mut c = Context::new(Stack::new(), |_| {
        let bt = format!("{:?}", std::backtrace::Backtrace::force_capture());
        let ends = bt.contains("backtraces_end_at_the_goroutine") && !bt.contains("fn main") && !bt.contains("runtime::main");
        back(ends as usize + 2 * deep_frames(30));
        unreachable!()
    });
    HERE.with(|h| h.set(&mut *c));
    assert_eq!(there(0) % 2, 1, "the backtrace went past the goroutine's first frame, or missed it");
}

/// Ten thousand goroutine stacks at once, each holding what it
/// allocated across collections, then given back and reused.
fn many_stacks() {
    let mut me = Context::thread();
    BACK.with(|b| b.set(&mut *me));
    for round in 0..2 {
        let mut cs: Vec<Box<Context>> = (0..10_000)
            .map(|i| {
                Context::new(Stack::new(), move |_| {
                    let v = vec![i; 3];
                    loop {
                        back(v.iter().sum::<usize>());
                    }
                })
            })
            .collect();
        for (i, c) in cs.iter_mut().enumerate() {
            HERE.with(|h| h.set(&mut **c));
            assert_eq!(there(0), 3 * i);
            if i % 2500 == 0 {
                gort::gc::collect();
            }
        }
        gort::gc::collect();
        for (i, c) in cs.iter_mut().enumerate() {
            HERE.with(|h| h.set(&mut **c));
            assert_eq!(there(0), 3 * i, "round {round}");
        }
    }
}

#[cfg(target_os = "macos")]
fn collect_while_signals_interrupt() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    static DONE: AtomicBool = AtomicBool::new(false);
    extern "C" fn nothing(_: i32) {}
    let nothing: extern "C" fn(i32) = nothing;
    let before = unsafe { libc::signal(libc::SIGURG, nothing as libc::sighandler_t) };
    let collecting = unsafe { libc::pthread_self() } as usize;
    let busy = [(); 3].map(|_| {
        gort::gc::spawn(1 << 20, || {
            while !DONE.load(SeqCst) {
                std::hint::spin_loop();
            }
        })
    });
    let signaling = [(); 3].map(|_| {
        std::thread::spawn(move || {
            while !DONE.load(SeqCst) {
                assert_eq!(unsafe { libc::pthread_kill(collecting as libc::pthread_t, libc::SIGURG) }, 0);
            }
        })
    });
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(3) {
        gort::gc::collect();
    }
    DONE.store(true, SeqCst);
    busy.into_iter().for_each(gort::gc::Thread::join);
    signaling.into_iter().for_each(|thread| thread.join().unwrap());
    unsafe { libc::signal(libc::SIGURG, before) };
}

fn deep_running_stacks_are_scanned_once() {
    use std::time::{Duration, Instant};
    const DEEP: usize = 100 << 20;

    fn collections() -> [Duration; 4] {
        std::array::from_fn(|_| {
            let start = Instant::now();
            gort::gc::collect();
            start.elapsed()
        })
    }
    fn collections_by_another_thread() -> [Duration; 4] {
        let took = std::sync::Arc::new(std::sync::Mutex::new([Duration::ZERO; 4]));
        let report = took.clone();
        gort::gc::spawn(1 << 20, move || *report.lock().unwrap() = collections()).join();
        let took = *took.lock().unwrap();
        took
    }
    #[inline(never)]
    fn descend(n: usize, top: usize, collect: fn() -> [Duration; 4]) -> [Duration; 4] {
        let pad = std::hint::black_box([n as u8; 4096]);
        let kept = std::hint::black_box(Box::new(n));
        let took = if top - pad.as_ptr() as usize > DEEP {
            let took = collect();
            let others: Vec<Box<usize>> = (0..=n).map(|_| Box::new(usize::MAX)).collect();
            std::hint::black_box(others);
            took
        } else {
            descend(n + 1, top, collect)
        };
        assert_eq!((*std::hint::black_box(&kept).as_ref(), std::hint::black_box(&pad)[0]), (n, n as u8));
        took
    }

    for (who, collect) in [("its own thread", collections as fn() -> [Duration; 4]), ("another thread", collections_by_another_thread)] {
        let mut me = Context::thread();
        BACK.with(|b| b.set(&mut *me));
        let took = std::rc::Rc::new(Cell::new([Duration::ZERO; 4]));
        let report = took.clone();
        let mut c = Context::new(Stack::new(), move |_| {
            let top = std::hint::black_box(0u8);
            report.set(descend(0, &top as *const u8 as usize, collect));
            back(0);
            unreachable!()
        });
        HERE.with(|h| h.set(&mut *c));
        there(0);
        let [first, later @ ..] = took.get();
        let later = later.into_iter().min().unwrap();
        println!("collections of a deep stack by {who}: first {first:?}, later {later:?}");
        assert!(first < later * 10 + Duration::from_millis(200), "the first collection by {who} took {first:?}, and a later one {later:?}");
    }
}

static HELD_BY_MAIN: std::sync::OnceLock<gort::gc::Weak> = std::sync::OnceLock::new();

#[inline(never)]
fn hold(report: impl FnOnce(gort::gc::Weak), wait: impl FnOnce()) {
    let object = std::hint::black_box(Box::into_raw(Box::new([7u8; 64])));
    report(gort::gc::Weak::new(object.cast()));
    wait();
    assert!(unsafe { *std::hint::black_box(object) }.iter().all(|b| *b == 7));
}

fn every_thread_keeps_what_only_it_holds() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::{Arc, Mutex};
    const EACH: usize = 6;

    #[derive(Clone, Copy, Debug)]
    enum Holds { Spinning, Sleeping, OnAGoroutine }

    fn wait(how: Holds, ended: &AtomicBool) {
        while !ended.load(SeqCst) {
            match how {
                Holds::Spinning | Holds::OnAGoroutine => {
                    (0..10_000).for_each(|_| std::hint::spin_loop());
                    std::thread::yield_now();
                }
                Holds::Sleeping => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
    }

    let mut threads = Vec::new();
    for n in 0..EACH {
        for how in [Holds::Spinning, Holds::Sleeping, Holds::OnAGoroutine] {
            let held = Arc::new(Mutex::new(None));
            let ended = Arc::new(AtomicBool::new(false));
            let (report, end) = (held.clone(), ended.clone());
            let thread = gort::gc::spawn(1 << 20, move || {
                let report = move |weak| *report.lock().unwrap() = Some(weak);
                if let Holds::OnAGoroutine = how {
                    let mut me = Context::thread();
                    BACK.with(|b| b.set(&mut *me));
                    let mut c = Context::new(Stack::new(), move |_| {
                        hold(report, || wait(how, &end));
                        back(0);
                        unreachable!()
                    });
                    HERE.with(|h| h.set(&mut *c));
                    there(0);
                } else {
                    hold(report, || wait(how, &end));
                }
            });
            while held.lock().unwrap().is_none() {
                std::thread::yield_now();
            }
            threads.push((n, how, held, ended, thread));
        }
    }
    let dropped: Vec<_> = (0..100).map(|_| gort::gc::Weak::new(Box::into_raw(Box::new([7u8; 64])).cast())).collect();
    std::hint::black_box(deep_frames(16));
    while !threads.is_empty() {
        gort::gc::collect();
        gort::gc::spawn(1 << 20, gort::gc::collect).join();
        assert!(!HELD_BY_MAIN.get().unwrap().get().is_null(), "the main thread's object was freed");
        for (n, how, held, ..) in &threads {
            assert!(!held.lock().unwrap().as_ref().unwrap().get().is_null(), "the object held by thread {n} {how:?} was freed");
        }
        let (.., ended, thread) = threads.swap_remove(threads.len() / 2);
        ended.store(true, SeqCst);
        thread.join();
    }
    let freed = dropped.iter().filter(|w| w.get().is_null()).count();
    assert!(freed > 50, "the collector freed only {freed} of 100 dropped objects");
}

fn objects_held_only_in_vector_registers_stay() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

    #[inline(never)]
    fn object() -> (usize, gort::gc::Weak) {
        let object = Box::into_raw(Box::new([7u64; 57])).cast::<u8>();
        (!(object as usize), gort::gc::Weak::new(object))
    }

    #[inline(never)]
    fn forget() {
        std::hint::black_box(&mut [0u8; 4096]);
        #[cfg(target_arch = "aarch64")]
        unsafe {
            std::arch::asm!(
                "mov x0, xzr", "mov x1, xzr", "mov x2, xzr", "mov x3, xzr", "mov x4, xzr", "mov x5, xzr", "mov x6, xzr", "mov x7, xzr",
                "mov x8, xzr", "mov x9, xzr", "mov x10, xzr", "mov x11, xzr", "mov x12, xzr", "mov x13, xzr", "mov x14, xzr", "mov x15, xzr",
                "mov x16, xzr", "mov x17, xzr",
                "movi v0.2d, #0", "movi v1.2d, #0", "movi v2.2d, #0", "movi v3.2d, #0", "movi v4.2d, #0", "movi v5.2d, #0", "movi v6.2d, #0", "movi v7.2d, #0", "movi v16.2d, #0", "movi v17.2d, #0", "movi v18.2d, #0", "movi v19.2d, #0", "movi v20.2d, #0", "movi v21.2d, #0", "movi v22.2d, #0", "movi v23.2d, #0", "movi v24.2d, #0", "movi v25.2d, #0", "movi v26.2d, #0", "movi v27.2d, #0", "movi v28.2d, #0", "movi v29.2d, #0", "movi v30.2d, #0", "movi v31.2d, #0",
                clobber_abi("C"),
            );
        }
        #[cfg(target_arch = "x86_64")]
        unsafe {
            std::arch::asm!(
                "xor eax, eax", "xor ecx, ecx", "xor edx, edx", "xor r8d, r8d", "xor r9d, r9d", "xor r10d, r10d", "xor r11d, r11d",
                "pxor xmm0, xmm0", "pxor xmm1, xmm1", "pxor xmm2, xmm2", "pxor xmm3, xmm3", "pxor xmm4, xmm4", "pxor xmm5, xmm5", "pxor xmm6, xmm6", "pxor xmm7, xmm7", "pxor xmm8, xmm8", "pxor xmm9, xmm9", "pxor xmm10, xmm10", "pxor xmm11, xmm11", "pxor xmm12, xmm12", "pxor xmm13, xmm13", "pxor xmm14, xmm14", "pxor xmm15, xmm15",
                clobber_abi("C"),
            );
            #[cfg(unix)]
            std::arch::asm!("xor esi, esi", "xor edi, edi", out("rsi") _, out("rdi") _);
        }
    }

    macro_rules! held_while_others_collect {
        ($where:literal, $put:literal, $get:literal) => { held_while_others_collect!($where, $put, $get, gort::gc::collect) };
        ($where:literal, $put:literal, $get:literal, $collect:path) => {{
            static HELD: AtomicBool = AtomicBool::new(false);
            static COLLECTED: AtomicBool = AtomicBool::new(false);
            static KEPT: AtomicBool = AtomicBool::new(false);
            let holder = gort::gc::spawn(1 << 20, || {
                let (hidden, weak) = object();
                forget();
                let held: usize;
                #[cfg(target_arch = "x86_64")]
                unsafe {
                    std::arch::asm!(
                        "not {object}", $put, "xor {object:e}, {object:e}", "mov byte ptr [{started}], 1",
                        "2:", "pause", "cmp byte ptr [{collected}], 0", "je 2b", $get,
                        object = inout(reg) hidden => held, started = in(reg) HELD.as_ptr(), collected = in(reg) COLLECTED.as_ptr(),
                        out("xmm6") _, out("xmm7") _,
                    );
                }
                #[cfg(target_arch = "aarch64")]
                unsafe {
                    std::arch::asm!(
                        "mvn {object}, {object}", $put, "mov {object}, xzr", "mov {seen:w}, #1", "strb {seen:w}, [{started}]",
                        "2:", "yield", "ldrb {seen:w}, [{collected}]", "cbz {seen:w}, 2b", $get,
                        object = inout(reg) hidden => held, seen = out(reg) _, started = in(reg) HELD.as_ptr(), collected = in(reg) COLLECTED.as_ptr(),
                        out("v7") _,
                    );
                }
                KEPT.store(!weak.get().is_null(), SeqCst);
                std::hint::black_box(held);
            });
            while !HELD.load(SeqCst) {
                std::hint::spin_loop();
            }
            $collect();
            COLLECTED.store(true, SeqCst);
            holder.join();
            println!("an object held only in {}: {}", $where, if KEPT.load(SeqCst) { "kept" } else { "freed" });
            KEPT.load(SeqCst)
        }};
    }

    #[cfg(target_arch = "x86_64")]
    let unheld = held_while_others_collect!("no register", "pxor xmm7, xmm7", "pxor xmm7, xmm7");
    #[cfg(target_arch = "aarch64")]
    let unheld = held_while_others_collect!("no register", "movi v7.2d, #0", "movi v7.2d, #0");
    assert!(!unheld, "an object nothing holds was kept, so this test cannot tell whether registers are read");
    let mut kept = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        kept.push(held_while_others_collect!("xmm7", "movq xmm7, {object}", "movq {object}, xmm7"));
        kept.push(held_while_others_collect!("the upper half of xmm7", "movq xmm7, {object}\npslldq xmm7, 8", "psrldq xmm7, 8\nmovq {object}, xmm7"));
        if std::arch::is_x86_feature_detected!("avx") {
            kept.push(held_while_others_collect!("the upper half of ymm7", "vmovq xmm7, {object}\nvxorps xmm6, xmm6, xmm6\nvinsertf128 ymm7, ymm6, xmm7, 1", "vextractf128 xmm7, ymm7, 1\nvmovq {object}, xmm7\nvzeroupper"));
            #[cfg(target_os = "macos")]
            kept.push(held_while_others_collect!("the upper half of ymm7 while signals interrupt", "vmovq xmm7, {object}\nvxorps xmm6, xmm6, xmm6\nvinsertf128 ymm7, ymm6, xmm7, 1", "vextractf128 xmm7, ymm7, 1\nvmovq {object}, xmm7\nvzeroupper", collect_while_signals_interrupt));
        }
        if std::arch::is_x86_feature_detected!("avx512f") {
            kept.push(held_while_others_collect!("the upper half of zmm7", "vmovq xmm7, {object}\nvxorps xmm6, xmm6, xmm6\nvinsertf64x4 zmm7, zmm6, ymm7, 1", "vextractf64x4 ymm7, zmm7, 1\nvmovq {object}, xmm7\nvzeroupper"));
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        kept.push(held_while_others_collect!("d7", "fmov d7, {object}", "fmov {object}, d7"));
        kept.push(held_while_others_collect!("the upper half of v7", "movi v7.2d, #0\nfmov v7.d[1], {object}", "fmov {object}, v7.d[1]"));
        #[cfg(target_os = "macos")]
        kept.push(held_while_others_collect!("the upper half of v7 while signals interrupt", "movi v7.2d, #0\nfmov v7.d[1], {object}", "fmov {object}, v7.d[1]", collect_while_signals_interrupt));
    }
    #[cfg(any(windows, target_arch = "aarch64"))]
    {
        extern "C" fn collect() {
            gort::gc::collect();
        }

        macro_rules! held_while_collecting {
            ($where:literal, $put:literal, $get:literal) => {{
                #[inline(never)]
                fn kept() -> bool {
                    let (hidden, weak) = object();
                    forget();
                    let held: usize;
                    #[cfg(target_arch = "x86_64")]
                    unsafe {
                        std::arch::asm!(
                            "not rax", $put, "xor eax, eax", "sub rsp, 32", "call {collect}", "add rsp, 32", $get,
                            inout("rax") hidden => held, collect = sym collect, out("xmm6") _, clobber_abi("C"),
                        );
                    }
                    #[cfg(target_arch = "aarch64")]
                    unsafe {
                        std::arch::asm!(
                            "mvn x0, x0", $put, "mov x0, xzr", "bl {collect}", $get,
                            inout("x0") hidden => held, collect = sym collect, out("v8") _, clobber_abi("C"),
                        );
                    }
                    std::hint::black_box(held);
                    !weak.get().is_null()
                }
                let kept = kept();
                println!("an object held only in {} of the collecting thread: {}", $where, if kept { "kept" } else { "freed" });
                kept
            }};
        }

        #[cfg(target_arch = "x86_64")]
        let unheld = held_while_collecting!("no register", "pxor xmm6, xmm6", "movq rax, xmm6");
        #[cfg(target_arch = "aarch64")]
        let unheld = held_while_collecting!("no register", "movi v8.2d, #0", "fmov x0, d8");
        assert!(!unheld, "an object nothing holds was kept, so this test cannot tell whether the collecting thread's registers are read");
        #[cfg(target_arch = "x86_64")]
        {
            kept.push(held_while_collecting!("xmm6", "movq xmm6, rax", "movq rax, xmm6"));
            kept.push(held_while_collecting!("the upper half of xmm6", "movq xmm6, rax\npslldq xmm6, 8", "psrldq xmm6, 8\nmovq rax, xmm6"));
        }
        #[cfg(target_arch = "aarch64")]
        kept.push(held_while_collecting!("d8", "fmov d8, x0", "fmov x0, d8"));
    }
    assert!(kept.into_iter().all(|kept| kept), "the collector freed an object in use");
}

fn the_windows_collector_is_compiled_file_by_file() {
    let triplets = Path::new(env!("CARGO_MANIFEST_DIR")).join("triplets");
    let settings: String = std::fs::read_dir(triplets).unwrap().map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap()).collect();
    let linkages: Vec<&str> = settings.lines().filter(|line| line.contains("VCPKG_LIBRARY_LINKAGE")).map(str::trim).collect();
    let merging: Vec<&str> = settings.lines().filter(|line| ["/GL", "-GL", "INTERPROCEDURAL", "enable_single_obj_compilation", "BUILD_SHARED_LIBS"].iter().any(|merges| line.contains(merges))).collect();
    assert!(
        linkages == ["set(VCPKG_LIBRARY_LINKAGE static)"] && merging.is_empty(),
        "{linkages:?} {merging:?}: compiled as one, the collector can merge the function that saves its thread's registers with the one that scans the stack, and the scan can then start above them and free an object only they point at",
    );
}

fn pointers_that_move_while_others_collect_stay() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    static DONE: AtomicBool = AtomicBool::new(false);
    static MOVES: AtomicUsize = AtomicUsize::new(0);
    static COLLECTION: AtomicUsize = AtomicUsize::new(0);
    const VALUE: usize = 0x0707_0707;

    #[inline(never)]
    fn move_about<const N: usize>() {
        let mut held: [*mut [usize; 4]; N] = std::array::from_fn(|n| Box::into_raw(Box::new([VALUE + n; 4])));
        let mut pairs: [(*mut [usize; 4], *mut [usize; 4]); 2] = std::array::from_fn(|n| {
            let one = |n| Box::into_raw(Box::new([VALUE + n; 4]));
            (one(2 * n), one(2 * n + 1))
        });
        while !DONE.load(SeqCst) {
            for _ in 0..N {
                let last = held[N - 1];
                held.copy_within(..std::hint::black_box(N - 1), 1);
                held[0] = last;
                std::hint::black_box(&mut held);
            }
            for _ in 0..2 {
                let (one, two) = pairs.split_at_mut(1);
                std::mem::swap(&mut one[0], &mut two[0]);
                std::hint::black_box(&mut pairs);
            }
            for (n, object) in held.iter().chain(pairs.iter().flat_map(|(one, two)| [one, two])).enumerate() {
                let expected = VALUE + if n < N { n } else { n - N };
                assert_eq!(unsafe { **object }, [expected; 4], "an object {N} pointers move was freed by collection {}", COLLECTION.load(SeqCst));
            }
            MOVES.fetch_add(1, SeqCst);
        }
    }

    static FAILED: AtomicUsize = AtomicUsize::new(0);
    let movers: [fn(); 6] = [move_about::<2>, move_about::<3>, move_about::<5>, move_about::<9>, move_about::<17>, move_about::<33>];
    let (at_once, collections) = if cfg!(windows) {
        ((gort::native::runtime::NumCPU() as usize).saturating_sub(1).clamp(1, movers.len()), 20_000)
    } else {
        (movers.len(), 500)
    };
    let groups = movers.chunks(at_once);
    let collections_each = collections / groups.len();
    for group in groups {
        DONE.store(false, SeqCst);
        let threads: Vec<_> = group
            .iter()
            .map(|&moves| {
                gort::gc::spawn(1 << 20, move || {
                    if std::panic::catch_unwind(moves).is_err() {
                        FAILED.fetch_add(1, SeqCst);
                    }
                })
            })
            .collect();
        for n in 0..collections_each {
            COLLECTION.store(n, SeqCst);
            gort::gc::collect();
            for _ in 0..200 {
                std::hint::black_box(Box::into_raw(Box::new([usize::MAX; 4])));
            }
        }
        DONE.store(true, SeqCst);
        threads.into_iter().for_each(gort::gc::Thread::join);
    }
    println!("{} rounds of moves by {at_once} threads at once during {collections} collections", MOVES.load(SeqCst));
    assert_eq!(FAILED.load(SeqCst), 0);
}

fn the_small_printer_prints_only_what_it_prints_as_go_does() {
    use gort::{args, variadic, fmt::Sprint, fmt::Sprintf, go::Variadic, GoString, Iface, Ptr, Slice};
    let printed = |format: &'static str, values: Variadic<Iface>| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| String::from_utf8(Sprintf(GoString::from_bytes(format.as_bytes()), values).as_bytes().to_vec()).unwrap()))
            .map_err(|refusal| *refusal.downcast::<String>().unwrap())
    };
    let text = || GoString::from_bytes(b"ab");
    for (format, values, want) in [
        ("%d|%c", args![7isize, 65i32], "7|A"),
        ("%v|%5.1f", args![f64::INFINITY, 2.25f64], "+Inf|  2.2"),
        ("%s|%x|%T", args![text(), text(), text()], "ab|6162|string"),
        ("%v|%t", args![Slice::from_vec(vec![1isize, 2]), true], "[1 2]|true"),
    ] {
        assert_eq!(printed(format, values).as_deref(), Ok(want), "{format}");
    }
    for (format, values) in [
        ("%v", variadic![gort::panic::error_value("boom")]),
        ("%v", variadic![Iface::default()]),
        ("%v", args![Ptr::new(1isize)]),
        ("%d", args![text()]),
        ("%q", args![text()]),
        ("%s", args![7isize]),
        ("%s", args![f64::INFINITY]),
        ("%.2g", args![2.5f64]),
        ("%d", args![true]),
        ("%#v", args![7isize]),
        ("%d", args![1isize, 2isize]),
        ("%d %d", args![1isize]),
        ("%", args![]),
    ] {
        let refusal = printed(format, values).expect_err(format);
        assert!(refusal.contains("var _ = fmt.Errorf"), "{format}: {refusal}");
    }
    assert_eq!(Sprint(args![1isize, 2isize]).as_bytes(), b"1 2");
}

/// An itab: the dynamic type's methods in the interface's order, one
/// itab per pair, and none for a type without the methods.
fn itabs() {
    use gort::abi::itab;
    use gort::go::GoType;
    let inter = gort::go::error::go_type();
    let e = gort::panic::error_value("boom");
    let t = e.ty().expect("an error value has a type");
    let tab = itab(inter, t).expect("an error value's type implements error");
    assert!(std::ptr::eq(tab.inter(), inter));
    assert!(std::ptr::eq(tab.dyn_type(), t));
    let m = tab.method(0);
    assert_eq!(m.name, "Error() string");
    let f = m.f.get::<fn(gort::Receiver) -> gort::GoString>().expect("Error's wrapper");
    assert_eq!(f(e.receiver()).as_bytes(), b"boom");
    assert!(std::ptr::eq(itab(inter, t).unwrap(), tab));
    assert!(itab(inter, <isize as GoType>::go_type()).is_none());

    // A value of the interface type: its itab and the data word.
    let v = gort::NonEmpty::of(e, inter);
    assert!(std::ptr::eq(v.itab().unwrap(), tab));
    assert_eq!(v.method::<fn(gort::Receiver) -> gort::GoString>(0)(v.receiver()).as_bytes(), b"boom");
    assert!(std::ptr::eq(v.to_any().ty().unwrap(), t) && v.to_any().data_ptr() == e.data_ptr());

    let refuses = |call: &dyn Fn()| std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).is_err();
    let other = gort::Iface::new(7isize);
    assert!(m.f.get::<fn(gort::Receiver) -> isize>().is_none() && m.f.get::<usize>().is_none());
    let int = <isize as GoType>::go_type();
    let pointer = <gort::UPtr as GoType>::go_type();
    assert!(refuses(&|| { let _ = v.method::<fn(gort::Receiver) -> isize>(0); }));
    assert!(refuses(&|| { let _ = f(other.receiver()); }));
    assert!(refuses(&|| { let _ = f(gort::Receiver::new(&7isize)); }));
    assert!(refuses(&|| { let _ = f(gort::Receiver::boxed(int, other.val())); }));
    assert!(refuses(&|| { let _ = gort::Receiver::boxed(t, other.val()); }));
    assert!(refuses(&|| { let _ = gort::Iface::with_type(t, 7isize); }));
    assert!(refuses(&|| { let _ = gort::Iface::with_type(pointer, 7isize); }));
    assert!(refuses(&|| { let _ = gort::Iface::with_type_arc(t, gort::mem::boxed(7isize)); }));
    assert!(refuses(&|| { let _ = gort::Iface::with_type_arc(pointer, gort::mem::boxed(7isize)); }));
    assert_eq!(*gort::Iface::with_type(int, 7isize).receiver().get::<isize>(), 7);
    assert_eq!(*gort::Iface::with_type_arc(int, gort::mem::boxed(7isize)).receiver().get::<isize>(), 7);
    assert_eq!(*other.receiver().get::<isize>(), 7);
    assert!(gort::NonEmpty::of(gort::Iface::default(), inter).is_nil());

    // The table grows past its first size and finds what it held: 584
    // types, none an error.
    let mut types = Vec::new();
    nested3::<isize>(&mut types);
    assert_eq!(types.len(), 8 + 64 + 512);
    for &pt in &types {
        assert!(itab(inter, pt).is_none());
    }
    assert!(std::ptr::eq(itab(inter, t).unwrap(), tab));
    for &pt in &types {
        assert!(itab(inter, pt).is_none());
    }
}

/// A coroutine and a thread outside the workers take turns, the
/// coroutine with its own goroutine state, and its function's return
/// hands back for good.
fn coroutines() {
    use gort::sched::{coroswitch, new_coro};
    use std::sync::{Arc, Mutex};
    let log = Arc::new(Mutex::new(Vec::new()));
    let mine = gort::sched::local() as *const gort::sched::Local as usize;
    let l = log.clone();
    let c = new_coro(move |c| {
        let its = gort::sched::local() as *const gort::sched::Local as usize;
        assert_ne!(its, mine, "the coroutine has goroutine state of its own");
        for i in 0..3 {
            l.lock().unwrap().push(i);
            coroswitch(c);
        }
        l.lock().unwrap().push(99);
    });
    for want in [vec![0], vec![0, 1], vec![0, 1, 2], vec![0, 1, 2, 99]] {
        coroswitch(c);
        assert_eq!(*log.lock().unwrap(), want);
    }
    // Many coroutines alive at once, each switched to twice.
    let cs: Vec<_> = (0..2000).map(|_| new_coro(|c| coroswitch(c))).collect();
    for &c in &cs {
        coroswitch(c);
    }
    for &c in &cs {
        coroswitch(c);
    }
}

/// A send handed to a waiting receiver is not a deadlock: the receiver,
/// woken, is no longer waiting while the sender waits for it to take the
/// value. Counting it as waiting made every such program die with "all
/// goroutines are asleep". (A goroutine needs the collector set up, which
/// this harness does.)
fn unbuffered_handoff_is_not_a_deadlock() {
    for _ in 0..200 {
        let c: gort::Chan<bool> = gort::Chan::make(0);
        let c2 = c.clone();
        gort::func::go_spawn(move || c2.send(true));
        assert!(c.recv2().0);
    }
}

mod a_pinned_goroutine {
    use gort::native::sync::{runtime_Semacquire, runtime_Semrelease, runtime_procPin, runtime_procUnpin};
    use std::sync::Mutex;
    use std::thread::ThreadId;

    pub const RUN: &str = "--hand-over-a-lock-while-pinned";
    static WAITER_RAN_ON: Mutex<Option<ThreadId>> = Mutex::new(None);

    pub fn run() -> ! {
        gort::gc::init();
        gort::sched::run_main(|| {
            assert_eq!(gort::native::runtime::GOMAXPROCS(0), 1);
            let lock = gort::Ptr::new(0u32);
            let key = lock.raw() as usize;
            let waiters = lock.clone();
            gort::sched::spawn(move || {
                runtime_Semacquire(waiters);
                *WAITER_RAN_ON.lock().unwrap() = Some(std::thread::current().id());
            });
            while !gort::sema::lock(key).waited(key) {
                gort::sched::yield_now();
            }
            runtime_procPin();
            let here = std::thread::current().id();
            runtime_Semrelease(lock.clone(), true, 0);
            let switched = *WAITER_RAN_ON.lock().unwrap() == Some(here);
            runtime_procUnpin();
            assert_eq!(unsafe { *lock.raw() }, 0, "the lock was not handed over");
            assert!(!switched, "the goroutine that got the lock ran in place of the one that released it, which was pinned");
            while WAITER_RAN_ON.lock().unwrap().is_none() {
                gort::sched::yield_now();
            }
            std::process::exit(0)
        })
    }

    pub fn keeps_running_when_it_hands_over_a_lock() {
        let out = std::process::Command::new(std::env::current_exe().unwrap()).arg(RUN).env("GOMAXPROCS", "1").output().unwrap();
        assert!(out.status.success(), "{:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    }
}

/// The descriptors of T wrapped in each of eight types, and those wrapped
/// again, three levels deep.
macro_rules! wrapped {
    ($name:ident, $next:ident) => {
        fn $name<T: gort::go::GoType + gort::Zero + 'static>(out: &mut Vec<&'static gort::iface::Type>) {
            wrapped!(@each out $next [gort::Ptr<T>, gort::Slice<T>, [T; 1], [T; 2], [T; 3], [T; 4], [T; 5], [T; 6]]);
        }
    };
    (@each $out:ident $next:ident [$($w:ty),*]) => {$(
        $out.push(<$w as gort::go::GoType>::go_type());
        $next::<$w>($out);
    )*};
}
wrapped!(nested3, nested2);
wrapped!(nested2, nested1);
wrapped!(nested1, nested0);
fn nested0<T>(_: &mut Vec<&'static gort::iface::Type>) {}

/// The abi data of the runtime's descriptors, as reflect reads it.
mod abi_data {
    use gort::abi::*;
    use gort::iface::Kind;
    use gort::mem::UPtr;
    use gort::go::GoType;
    use gort::map::Map;
    use gort::mem::Ptr;
    use gort::slice::Slice;
    use gort::string::GoString;

    /// A name's text, as abi.Name.Name reads it.
    fn name(p: *const u8) -> String {
        unsafe {
            let mut v = 0usize;
            let mut i = 0;
            loop {
                let x = *p.add(1 + i);
                v += ((x & 0x7f) as usize) << (7 * i);
                i += 1;
                if x & 0x80 == 0 {
                    break;
                }
            }
            String::from_utf8(std::slice::from_raw_parts(p.add(1 + i), v).to_vec()).unwrap()
        }
    }

    gort::type_links![[i32; 23]];

    pub fn headers_are_gcs() {
        let (base, offsets) = typelinks();
        let linked = <[i32; 23] as GoType>::go_type().abi() as *const AbiType as usize;
        assert!(offsets.iter().any(|offset| base + *offset as usize == linked));
        let t = <i32 as GoType>::go_type().abi();
        assert_eq!((t.size_, t.kind_, t.align_, t.ptr_bytes), (4, Kind::Int32 as u8, 4, 0));
        assert_eq!(name(resolve_name_off(t.str_)), "int32");
        assert!(std::ptr::eq(t.runtime(), <i32 as GoType>::go_type()));
        let s = <GoString as GoType>::go_type().abi();
        // A string's data pointer is its one pointer, as gc's bitmap has it.
        assert_eq!((s.size_, s.ptr_bytes), (16, 8));
        assert_eq!(unsafe { *s.gcdata }, 0b1);
        let iface = <gort::iface::Iface as GoType>::go_type().abi();
        assert_eq!(unsafe { *iface.gcdata }, 0b10);
        let small = <[GoString; 64] as GoType>::go_type().abi();
        assert_eq!(small.ptr_bytes, 127 * std::mem::size_of::<usize>());
        assert_eq!(small.tflag & 16, 0);
        assert_eq!(unsafe { std::slice::from_raw_parts(small.gcdata, 16) }, &[0x55; 16]);
        let large = <[GoString; 65] as GoType>::go_type().abi();
        assert_eq!(large.ptr_bytes, 129 * std::mem::size_of::<usize>());
        assert_ne!(large.tflag & 16, 0);
        assert_eq!(unsafe { *large.gcdata.cast::<usize>() }, 0);
        let huge = <[GoString; (1 << 28) - 1] as GoType>::go_type().abi();
        assert_eq!(huge.ptr_bytes, huge.size_ - std::mem::size_of::<usize>());
        assert_ne!(huge.tflag & 16, 0);
        let empty = <[[GoString; 0]; 1000] as GoType>::go_type().abi();
        assert_eq!(empty.ptr_bytes, 0);
        assert!(empty.gcdata.is_null());
        assert!(!t.equal.is_nil(), "a comparable type has Equal");
        let a = 3i32;
        let b = 3i32;
        assert!(t.equal.get()(UPtr { p: &a as *const i32 as *mut u8 }, UPtr { p: &b as *const i32 as *mut u8 }));
    }

    fn map_key_callbacks() {
        fn key_type<K: gort::go::GoValue + gort::GoHash + PartialEq>() -> &'static MapType {
            let abi = Map::<K, u8>::go_type().abi();
            unsafe { &*std::ptr::from_ref(abi).cast::<MapType>() }
        }

        fn addr<T>(x: &T) -> UPtr {
            UPtr { p: std::ptr::from_ref(x).cast_mut().cast() }
        }

        let ints = key_type::<i64>();
        let equal = unsafe { &*ints.key }.equal.get();
        let hash = ints.hasher.get();
        let mut buf = [0i64; 2];
        let odd = UPtr { p: buf.as_mut_ptr().cast::<u8>().wrapping_add(1) };
        unsafe { odd.p.cast::<i64>().write_unaligned(42) };
        assert!(equal(odd, addr(&42i64)));
        assert!(!equal(odd, addr(&43i64)));
        assert_eq!(hash(odd, 17), hash(addr(&42i64), 17));
        assert_ne!(hash(odd, 17), hash(odd, 18));
        let key = Ptr::from_raw(ints.key.cast_mut());
        assert_eq!(hash(odd, 17), gort::native::reflect::typehash(key, odd, gort::Uintptr(17)).0);

        let pointers = key_type::<Ptr<i64>>();
        let same = unsafe { &*pointers.key }.equal.get();
        let hash = pointers.hasher.get();
        let first = Ptr::new(71i64);
        let alias = first;
        let other = Ptr::new(71i64);
        assert!(same(addr(&first), addr(&alias)));
        assert!(!same(addr(&first), addr(&other)));
        assert!(!same(addr(&first), addr(&Ptr::<i64>::default())));
        assert_eq!(hash(addr(&first), 17), hash(addr(&alias), 17));
        assert_eq!(hash(addr(&first), 17), unsafe { gort::iface::hash_at::<Ptr<i64>>(addr(&first).p, 17) });

        let floats = key_type::<[f64; 2]>();
        let equal = unsafe { &*floats.key }.equal.get();
        let hash = floats.hasher.get();
        let pos = addr(&[1.0f64, 0.0]);
        let neg = addr(&[1.0f64, -0.0]);
        let nan = addr(&[1.0f64, f64::NAN]);
        assert!(equal(pos, neg));
        assert_eq!(hash(pos, 19), hash(neg, 19));
        assert!(!equal(nan, nan));
    }

    pub fn kinds_point_at_their_parts() {
        map_key_callbacks();
        let p = <Ptr<Ptr<isize>> as GoType>::go_type().abi();
        let pt = unsafe { &*(p as *const AbiType as *const PtrType) };
        let inner = unsafe { &*pt.elem };
        assert_eq!(name(resolve_name_off(inner.str_)), "*int");
        let arr = <[u16; 5] as GoType>::go_type().abi();
        let at = unsafe { &*(arr as *const AbiType as *const ArrayType) };
        assert_eq!((at.len, arr.size_, unsafe { (*at.elem).size_ }), (5, 10, 2));
        assert_eq!(name(resolve_name_off(unsafe { (*at.slice).str_ })), "[]uint16");
        let m = <Map<GoString, Slice<bool>> as GoType>::go_type().abi();
        let mt = unsafe { &*(m as *const AbiType as *const MapType) };
        assert_eq!(unsafe { ((*mt.key).kind_, (*mt.elem).kind_) }, (Kind::String as u8, Kind::Slice as u8));
        assert!(!mt.hasher.is_nil());
        let f = <gort::func::Func<dyn Fn(isize, GoString) -> bool + Send + Sync> as GoType>::go_type().abi();
        let ft = unsafe { &*(f as *const AbiType as *const FuncType) };
        assert_eq!((ft.in_count, ft.out_count), (2, 1));
        let ps = unsafe { std::slice::from_raw_parts((f as *const AbiType as *const u8).add(std::mem::size_of::<FuncType>()) as *const *const AbiType, 3) };
        assert_eq!(unsafe { ((*ps[0]).kind_, (*ps[1]).kind_, (*ps[2]).kind_) }, (Kind::Int as u8, Kind::String as u8, Kind::Bool as u8));
    }

    pub fn pointers_are_direct() {
        let x = Ptr::new(5isize);
        let i = gort::iface::Iface::new(x);
        assert_eq!(i.data_ptr(), x.raw() as *const u8, "a pointer is its interface's data word");
        assert!(i.ty().unwrap().abi().tflag & TFLAG_DIRECT_IFACE != 0);
        assert_eq!(i.val_opt().and_then(|v| v.downcast_ref::<Ptr<isize>>()).map(|p| p.load()), Some(5));
        let s = gort::iface::Iface::new(GoString::lit("s"));
        assert!(s.ty().unwrap().abi().tflag & TFLAG_DIRECT_IFACE == 0);
    }

    pub fn methods_are_in_the_uncommon_type() {
        let t = <gort::go::error as GoType>::go_type().abi();
        let it = unsafe { &*(t as *const AbiType as *const InterfaceType) };
        assert_eq!(it.methods.len, 1);
        let m = unsafe { &*it.methods.ptr };
        assert_eq!(name(resolve_name_off(m.name)), "Error");
        assert_eq!(name(resolve_name_off(unsafe { (*resolve_type_off(m.typ)).str_ })), "func() string");
    }

    #[repr(transparent)]
    pub struct Wide(pub gort::iface::NonEmpty);
    gort::go_interface!(Wide: NonEmpty);

    impl GoType for Wide {
        fn go_type() -> &'static gort::iface::Type {
            static METHODS: std::sync::LazyLock<&[&str]> = std::sync::LazyLock::new(|| (0..4000).map(|i| &*format!("Method{i:04}()").leak()).collect::<Vec<_>>().leak());
            gort::go::describe_interface::<Self>("main.Wide", "main", *METHODS, Vec::new)
        }
    }

    pub fn threads_agree_on_a_methods_name() {
        const THREADS: usize = 8;
        let methods = unsafe { &(*(Wide::go_type().abi() as *const AbiType as *const InterfaceType)).methods };
        let offsets: Vec<i32> = (0..methods.len as usize).map(|i| unsafe { (*methods.ptr.add(i)).name }).collect();
        let start = std::sync::Barrier::new(THREADS);
        let resolve = || {
            start.wait();
            offsets.iter().map(|&off| resolve_name_off(off) as usize).collect::<Vec<_>>()
        };
        let seen: Vec<Vec<usize>> = std::thread::scope(|s| {
            let threads: Vec<_> = (0..THREADS).map(|_| s.spawn(resolve)).collect();
            threads.into_iter().map(|t| t.join().unwrap()).collect()
        });
        assert_eq!(name(seen[0][17] as *const u8), "Method0017");
        assert!(seen.iter().all(|s| *s == seen[0]));
    }
}

/// A closure that holds nothing, as a function value of its own each
/// time it is made.
fn holds_nothing() -> impl Fn(isize) -> isize + Send + Sync + 'static {
    |x| x + 1
}

type IntFunc = gort::Func<dyn Fn(isize) -> isize + Send + Sync>;

/// The object's address, the function value's one word.
fn object(f: IntFunc) -> usize {
    unsafe { std::mem::transmute::<IntFunc, usize>(f) }
}

/// A function value of a closure that holds nothing is one constant
/// object, as gc's is one static closure; one that holds values has an
/// object of its own each time, holding them.
fn function_objects() {
    let a = IntFunc::from(holds_nothing());
    let b = IntFunc::from(holds_nothing());
    assert_eq!((a.get()(1), b.get()(2)), (2, 3));
    assert_eq!(object(a), object(b));
    assert_eq!(a.addr(), b.addr());
    assert!(matches!((a.frame(), b.frame()), (Some(gort::func::Frame::Code(x, _)), Some(gort::func::Frame::Code(y, _))) if x == y));
    let r = IntFunc::recovering::<1, _>(holds_nothing());
    assert!(matches!(r.frame(), Some(gort::func::Frame::First(_))));
    assert_ne!(object(r), object(a));
    let adders: Vec<IntFunc> = (0..100).map(|n: isize| IntFunc::from(move |x| x + n)).collect();
    gort::gc::collect();
    for (n, f) in adders.iter().enumerate() {
        assert_eq!(f.get()(1000), 1000 + n as isize);
    }
    assert_ne!(object(adders[0]), object(adders[1]));
    assert_eq!(adders[0].addr(), adders[1].addr());
}

/// Interface values holding a small number, a bool or the empty string
/// share one box each, as gc's do; the values read back as they were.
fn small_values_share_boxes() {
    use gort::{Iface, GoString};
    let a = Iface::new(200isize);
    let b = Iface::new(200isize);
    assert_eq!(a.value_addr(), b.value_addr());
    assert_eq!((a.assert::<isize>(), b.assert::<isize>()), (200, 200));
    let c = Iface::new(256isize);
    let d = Iface::new(256isize);
    assert_ne!(c.value_addr(), d.value_addr());
    assert_eq!(c.assert::<isize>(), 256);
    assert_eq!(Iface::new(true).value_addr(), Iface::new(1u8).value_addr());
    assert!(Iface::new(true).assert::<bool>());
    assert_eq!(Iface::new(-1i8).assert::<i8>(), -1);
    assert_eq!(Iface::new(0.0f64).value_addr(), Iface::new(0u64).value_addr());
    assert_eq!(Iface::new(-0.0f64).assert::<f64>().to_bits(), (-0.0f64).to_bits());
    let e = Iface::new(GoString::from_str(""));
    assert_eq!(e.value_addr(), Iface::new(GoString::from_str("")).value_addr());
    assert_eq!(e.assert::<GoString>().len(), 0);
    assert_eq!(Iface::new(GoString::from_str("x")).assert::<GoString>().len(), 1);
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Point {
    pub x: isize,
    pub y: [u8; 4],
}
gort::go_struct!(Point { x, y });

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Named {
    pub x: isize,
    pub name: gort::GoString,
}
gort::go_struct!(Named { x, name });

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pair<T> {
    pub a: T,
    pub b: i32,
}
gort::go_struct!(Pair<T> { a, b });

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Celsius(pub [f64; 2]);
gort::go_newtype!(Celsius, [f64; 2]);

/// Types say whether they hold pointers as their descriptors do: numbers,
/// and arrays, structs and named types made of numbers, hold none.
fn pointer_free_types_say_so() {
    use gort::go::{has_pointers, GoType};
    use gort::mem::{Ptr, Zero};
    use gort::{GoString, Iface, Slice, C128};
    fn agrees<T: GoType + Zero>() -> bool {
        T::NO_POINTERS == !has_pointers(T::go_type())
    }
    assert!(agrees::<isize>() && agrees::<u8>() && agrees::<f64>() && agrees::<C128>() && agrees::<bool>() && agrees::<usize>());
    assert!(agrees::<[u8; 16]>() && agrees::<[GoString; 2]>() && agrees::<GoString>() && agrees::<Slice<u8>>() && agrees::<Ptr<isize>>() && agrees::<Iface>());
    assert!(<isize as Zero>::NO_POINTERS && <[[u16; 3]; 2] as Zero>::NO_POINTERS);
    assert!(!<GoString as Zero>::NO_POINTERS && !<[Ptr<u8>; 1] as Zero>::NO_POINTERS);
    assert!(Point::NO_POINTERS && !Named::NO_POINTERS);
    assert!(Pair::<f32>::NO_POINTERS && !Pair::<Slice<u8>>::NO_POINTERS);
    assert!(Celsius::NO_POINTERS);
    // Their memory reads as zero values.
    let s = Slice::<Point>::make(3, 5);
    assert!((0..3).all(|i| s.get(i).x == 0 && s.get(i).y == [0; 4]));
    let b = Slice::<u8>::copy_of(b"abc");
    assert_eq!((b.len(), b.cap(), b.get(2)), (3, 3, b'c'));
    let v = Slice::<isize>::from_vec(vec![7, 8]);
    assert_eq!((v.get(0), v.get(1)), (7, 8));
    let p = Ptr::<[u64; 4]>::new_zero();
    assert_eq!(p.load(), [0; 4]);
}

fn append_with_spare_capacity() {
    use gort::{Slice, Zero};

    #[derive(Clone, Copy)]
    struct Byte(u8);
    impl Zero for Byte {
        fn zero() -> Self {
            Byte(0)
        }
    }
    impl gort::go::GoType for Byte {
        fn go_type() -> &'static gort::Type {
            panic!("append within capacity asked for the element descriptor")
        }
    }

    let a = Slice::<Byte>::make(0, 2);
    let b = a.append(&[Byte(7)]);
    let c = b.append_slice(&b);
    assert_eq!((a.len(), b.len(), c.len(), c.cap(), c.get(1).0), (0, 1, 2, 2, 7));
    assert_eq!(a.data().raw(), c.data().raw());
}

fn append_shared_storage() {
    use gort::{Slice, Zero};

    let a = Slice::copy_of(&[1u32, 2, 3, 4, 5]);
    let b = a.slice(None, Some(1), None).append_slice(&a.slice(None, Some(4), None));
    assert_eq!(b.as_slice(), &[1, 1, 2, 3, 4]);
    let c = b.append_slice(&b);
    assert_eq!(c.as_slice(), &[1, 1, 2, 3, 4, 1, 1, 2, 3, 4]);
    assert_ne!(b.data().raw(), c.data().raw());

    let mut words = [0u32; 4];
    let p = words.as_mut_ptr().cast::<u8>().wrapping_add(1).cast::<u32>();
    let a = Slice::from_raw(p, 0, 3).append(&[7, 8]);
    let b = a.slice(None, Some(1), None).append_slice(&a);
    assert_eq!((b.get(0), b.get(1), b.get(2)), (7, 7, 8));
    assert_eq!(b.append(&[9]).as_slice(), &[7, 7, 8, 9]);

    let empty = Slice::<[u8; 0]>::zero();
    assert!(empty.append(&[]).is_nil());
    let one = empty.append(&[[]]);
    assert!(!one.is_nil());
    assert_eq!((one.len(), one.cap()), (1, 1));
}

#[cfg(target_os = "macos")]
fn variadic_c_functions_get_their_arguments() {
    use gort::native::syscall::{syscall, syscall6};
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let path = std::env::temp_dir().join(format!("gort-variadic-{}", std::process::id()));
    let c_path = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
    let create = (libc::O_CREAT | libc::O_RDWR) as usize;
    for mode in [0o600, 0o440] {
        let reference = std::fs::OpenOptions::new().write(true).create_new(true).mode(mode as u32).open(&path).unwrap();
        let expected = reference.metadata().unwrap().permissions().mode() & 0o777;
        drop(reference);
        std::fs::remove_file(&path).unwrap();
        let (fd, _, errno) = syscall::<usize>(gort::Uintptr(libc::open as *const () as usize), gort::Uintptr(c_path.as_ptr() as usize), gort::Uintptr(create), gort::Uintptr(mode));
        assert_eq!(errno, 0);
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, expected);
        assert_eq!(syscall::<usize>(gort::Uintptr(libc::close as *const () as usize), fd, gort::Uintptr(0), gort::Uintptr(0)).2, 0);
        std::fs::remove_file(&path).unwrap();
        let (fd, _, errno) = syscall6::<usize>(gort::Uintptr(libc::openat as *const () as usize), gort::Uintptr(libc::AT_FDCWD as usize), gort::Uintptr(c_path.as_ptr() as usize), gort::Uintptr(create), gort::Uintptr(mode), gort::Uintptr(0), gort::Uintptr(0));
        assert_eq!(errno, 0);
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, expected);
        assert_eq!(syscall::<usize>(gort::Uintptr(libc::close as *const () as usize), fd, gort::Uintptr(0), gort::Uintptr(0)).2, 0);
        std::fs::remove_file(&path).unwrap();
    }
}

fn copying_shared_storage() {
    use gort::slice::{copy, copy_string};
    use gort::{GoString, Slice, Zero};

    let mut words = [0u32; 6];
    let p = words.as_mut_ptr().cast::<u8>().wrapping_add(1).cast::<u32>();
    let all = Slice::from_raw(p, 0, 5).append(&[10u32, 20, 30, 40, 50]);
    let tail = all.slice(Some(1), None, None);
    assert_eq!(copy(&tail, &all), 4);
    assert_eq!(std::array::from_fn(|i| all.get(i as isize)), [10, 10, 20, 30, 40]);
    assert_eq!(copy(&all, &tail), 4);
    assert_eq!(std::array::from_fn(|i| all.get(i as isize)), [10, 20, 30, 40, 40]);
    assert_eq!(copy(&all, &all), 5);
    assert_eq!(copy(&all, &Slice::zero()), 0);
    assert_eq!(copy(&Slice::zero(), &all), 0);
    let empty = Slice::<()>::make(7, 7);
    assert_eq!(copy(&empty, &empty), 7);
    let bytes = Slice::<u8>::make(2, 2);
    assert_eq!(copy_string(&bytes, &GoString::lit_bytes(b"a\xffb")), 2);
    assert_eq!(bytes.as_slice(), b"a\xff");
}

fn profile_stacks_share_the_record() {
    use gort::native::runtime::{MemProfileRecord, StackRecord};
    use gort::{get, place::Place, set, Ptr};

    let record = Ptr::<StackRecord>::new_zero();
    let empty = StackRecord::Stack(record);
    assert_eq!((empty.len(), empty.cap()), (0, 32));
    set!(record.Stack0[0] = gort::Uintptr(11));
    let stack = StackRecord::Stack(record);
    assert_eq!((stack.len(), stack.cap()), (1, 32));
    stack.set(0, gort::Uintptr(22));
    assert_eq!(get!(record.Stack0[0]).0, 22);

    let profile = Ptr::<MemProfileRecord>::new_zero();
    set!(profile.Stack0 = [gort::Uintptr(7); 32]);
    let full = MemProfileRecord::Stack(profile);
    assert_eq!((full.len(), full.cap()), (32, 32));
    set!(profile.Stack0[31] = gort::Uintptr(42));
    assert_eq!(full.get(31).0, 42);
}

fn grown_slices_are_zero_past_their_length() {
    use gort::{Slice, Zero};

    fn check<T: Zero + gort::go::GoType + Copy>(used: T, is_zero: impl Fn(T) -> bool) {
        for round in 0..20_000 {
            let len = 1 + round % 700;
            let grown = Slice::<T>::make(len, len).append(&[used]);
            let spare = grown.slice(None, Some(grown.cap()), None);
            assert!((0..len).chain(len + 1..spare.len()).all(|i| is_zero(spare.get(i))));
            spare.as_mut_slice().fill(used);
        }
    }
    check(0xffu8, |v| v == 0);
    check(0x0123_4567_89ab_cdefu64, |v| v == 0);
    check(Slice::copy_of(&[1u8]), |v| v.is_nil());
}

fn collections_wait_for_as_much_garbage_as_gos() {
    const MINIMUM: usize = 4 << 20;
    let before = gort::gc::stats();
    while gort::gc::stats().total - before.total < 16 * MINIMUM {
        for _ in 0..256 {
            std::hint::black_box(gort::Slice::<u8>::make(4096, 4096));
        }
    }
    let after = gort::gc::stats();
    let collections = after.collections - before.collections;
    assert!((1..=17).contains(&collections), "{collections} collections for 16 times Go's smallest heap");
}

#[cfg(unix)]
fn threads() -> usize {
    #[cfg(target_os = "linux")]
    return std::fs::read_dir("/proc/self/task").unwrap().count();
    #[cfg(target_os = "macos")]
    unsafe {
        let mut info: libc::proc_taskinfo = std::mem::zeroed();
        let size = std::mem::size_of_val(&info) as i32;
        assert_eq!(libc::proc_pidinfo(libc::getpid(), libc::PROC_PIDTASKINFO, 0, (&raw mut info).cast(), size), size);
        info.pti_threadnum as usize
    }
}

fn threads_start_when_needed(started: impl Fn() -> usize) {
    extern "C" {
        fn GC_get_parallel() -> i32;
    }
    let collections = gort::gc::collections();
    for _ in 0..1 << 12 {
        std::hint::black_box(gort::gc::alloc_atomic(1 << 14));
    }
    assert!(gort::gc::collections() > collections);
    assert_eq!(unsafe { GC_get_parallel() }, 0);
    assert_eq!(started(), 0);
    let live: Vec<Box<[usize; 64]>> = (0..1 << 13).map(|n| Box::new([n; 64])).collect();
    gort::gc::collect();
    std::hint::black_box(gort::gc::alloc_atomic(1));
    let helpers = unsafe { GC_get_parallel() } as usize;
    assert_eq!(started(), helpers);
    if std::env::var_os("GC_MARKERS").is_none() && std::thread::available_parallelism().unwrap().get() > 1 {
        assert!(helpers > 0);
    }
    assert!(live.iter().enumerate().all(|(n, b)| b[63] == n));
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

fn reaches_a_thread_directly(text: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "thread_local" || word == "LocalKey")
}

fn only_this_thread_rs_reaches_a_thread_directly() {
    for refused in ["std::thread_local! {", "::std::thread_local!(", "#[thread_local]", "std::thread::LocalKey<u8>"] {
        assert!(reaches_a_thread_directly(refused), "{refused}");
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let direct: Vec<_> = files.into_iter().filter(|f| reaches_a_thread_directly(&fs::read_to_string(f).unwrap())).collect();
    assert_eq!(direct, [src.join("this_thread.rs")], "a goroutine can change threads: declare the state with this_thread!");
}

fn runtime_types_have_their_methods() {
    struct Check(std::collections::HashSet<std::any::TypeId>);
    impl gort::native::CheckMethods for Check {
        fn check<T: gort::native::RuntimeMethods + gort::go::GoType>(&mut self) {
            let keys = |ms: &[gort::Method]| ms.iter().map(|m| m.name).collect::<Vec<_>>();
            let t = T::go_type();
            assert_eq!(keys(t.methods), keys(&T::value_methods()), "{}", t.name);
            assert_eq!(keys(<gort::Ptr<T> as gort::go::GoType>::go_type().methods), keys(&T::pointer_methods()), "*{}", t.name);
            assert!(self.0.insert(std::any::TypeId::of::<T>()), "checked {} twice", t.name);
        }
        fn check_interface<T: gort::go::GoType>(&mut self, methods: &[&str]) {
            let t = T::go_type();
            assert_eq!(t.imethods, methods, "{}", t.name);
            assert!(self.0.insert(std::any::TypeId::of::<T>()), "checked {} twice", t.name);
        }
    }
    let mut check = Check(Default::default());
    gort::native::methods::check(&mut check);
    let mut files = Vec::new();
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/native"), &mut files);
    let expected: usize = files.iter().map(|file| {
        let text = fs::read_to_string(file).unwrap();
        text.matches("crate::go_metadata!(methods ").count() + text.matches("crate::go_interface!(").count()
    }).sum();
    assert!(!check.0.is_empty());
    assert_eq!(check.0.len(), expected);
}

fn no_wait_hides_its_registers_from_the_collector() {
    let hidden = concat!("GC_do_", "blocking");
    let mut files = Vec::new();
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    files.retain(|f| fs::read_to_string(f).unwrap().contains(hidden));
    assert!(files.is_empty(), "{files:?}: the collector doesn't scan registers saved by {hidden}, so it frees what only they hold");
}

#[cfg(windows)]
mod windows;

#[cfg(all(unix, target_arch = "x86_64"))]
fn objects_held_only_below_the_stack_pointer_stay() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    static HELD: AtomicBool = AtomicBool::new(false);
    static COLLECTED: AtomicBool = AtomicBool::new(false);

    #[inline(never)]
    fn object() -> (usize, gort::gc::Weak) {
        let object = Box::into_raw(Box::new([7u64; 8])).cast::<u8>();
        (!(object as usize), gort::gc::Weak::new(object))
    }

    gort::gc::spawn(1 << 20, || {
        while !HELD.load(SeqCst) {
            std::hint::spin_loop();
        }
        gort::gc::collect();
        COLLECTED.store(true, SeqCst);
    })
    .detach();
    let kept: gort::Chan<bool> = gort::Chan::make(0);
    let report = kept.clone();
    gort::func::go_spawn(move || {
        let (hidden, weak) = object();
        let held: usize;
        unsafe {
            std::arch::asm!(
                "not {object}",
                "mov [rsp - 64], {object}",
                "xor {object:e}, {object:e}",
                "mov byte ptr [{started}], 1",
                "2:",
                "pause",
                "cmp byte ptr [{collected}], 0",
                "je 2b",
                "mov {object}, [rsp - 64]",
                object = inout(reg) hidden => held,
                started = in(reg) HELD.as_ptr(),
                collected = in(reg) COLLECTED.as_ptr(),
            );
        }
        report.send(weak.get() as usize == held);
    });
    assert!(kept.recv2().0);
}

fn load(address: usize) -> usize {
    unsafe { std::ptr::read_volatile(std::hint::black_box(address) as *const usize) }
}

fn recovers(body: impl FnOnce()) -> bool {
    let recovered = std::rc::Rc::new(std::cell::Cell::new(false));
    let seen = recovered.clone();
    gort::panic::defer_scope(|defers| {
        defers.push("recovers", move || seen.set(!gort::panic::recover(gort::panic::deferred_frame("recovers")).is_nil()));
        body()
    });
    recovered.get()
}

mod lookups_of_go_positions {
    use crate::{load, recovers};
    use std::ffi::c_void;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::time::{Duration, Instant};

    const FAULT: &str = "--fault-in-a-lookup";
    const FAULT_AS_ANOTHER_PANICS: &str = "--fault-in-a-lookup-as-another-goroutine-panics";
    const FAULT_AS_A_THREAD_HOLDS_STDERR: &str = "--fault-in-a-lookup-as-a-thread-holds-stderr";
    const FAULT_AS_THE_THREAD_PRINTS: &str = "--fault-in-a-lookup-as-the-thread-prints";
    const RECOVER_AFTER_A_LOOKUP: &str = "--recover-after-a-lookup";
    const RECOVER_AFTER_A_LOOKUP_THAT_PANICKED: &str = "--recover-after-a-lookup-that-panicked";
    const PAGE: usize = 16 << 10;

    gort::linked_entries!("go_lines", TABLE: [u8; 2 * PAGE] = [0; 2 * PAGE]);

    enum Access {
        No,
        Write,
    }

    fn change_a_page(access: Access) -> *mut u8 {
        let page = (TABLE.as_ptr() as usize).next_multiple_of(PAGE) as *mut c_void;
        #[cfg(unix)]
        {
            let access = match access {
                Access::No => libc::PROT_NONE,
                Access::Write => libc::PROT_READ | libc::PROT_WRITE,
            };
            assert_eq!(unsafe { libc::mprotect(page, PAGE, access) }, 0);
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Memory::{PAGE_NOACCESS, PAGE_READWRITE, VirtualProtect};
            let access = match access {
                Access::No => PAGE_NOACCESS,
                Access::Write => PAGE_READWRITE,
            };
            let mut before = 0;
            assert_ne!(unsafe { VirtualProtect(page, PAGE, access, &mut before) }, 0);
        }
        page.cast()
    }

    fn look_up() {
        gort::lines::stack();
        gort::lines::entry_line("", "");
    }

    fn fault() {
        gort::native::runtime_debug::setPanicOnFault(true);
        change_a_page(Access::No);
        look_up();
    }

    fn fault_as_another_panics() {
        static LOOKING: AtomicBool = AtomicBool::new(false);
        gort::sched::spawn(|| {
            while !LOOKING.load(SeqCst) {
                std::thread::yield_now();
            }
            std::thread::sleep(Duration::from_millis(1));
            gort::panic::runtime_error("another goroutine's");
        });
        change_a_page(Access::No);
        LOOKING.store(true, SeqCst);
        look_up();
    }

    fn fault_as_a_thread_holds_stderr() {
        let (held, holds) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _stderr = std::io::stderr().lock();
            held.send(()).unwrap();
            loop {
                std::thread::park();
            }
        });
        holds.recv().unwrap();
        change_a_page(Access::No);
        gort::lines::entry_line("", "");
    }

    fn fault_as_the_thread_prints() {
        change_a_page(Access::No);
        eprintln!("{}", std::fmt::from_fn(|f| write!(f, "{}", gort::lines::entry_line("", ""))));
    }

    fn recover_after_a_lookup() {
        look_up();
        assert!(recovers(|| {
            load(8);
        }));
    }

    fn recover_after_a_lookup_that_panicked() {
        unsafe { change_a_page(Access::Write).write_volatile(1) };
        assert!(std::panic::catch_unwind(look_up).is_err());
        assert!(recovers(|| {
            load(8);
        }));
    }

    pub fn child() {
        let body = match std::env::args().nth(1).as_deref() {
            Some(FAULT) => fault,
            Some(FAULT_AS_ANOTHER_PANICS) => fault_as_another_panics,
            Some(FAULT_AS_A_THREAD_HOLDS_STDERR) => fault_as_a_thread_holds_stderr,
            Some(FAULT_AS_THE_THREAD_PRINTS) => fault_as_the_thread_prints,
            Some(RECOVER_AFTER_A_LOOKUP) => recover_after_a_lookup,
            Some(RECOVER_AFTER_A_LOOKUP_THAT_PANICKED) => recover_after_a_lookup_that_panicked,
            _ => return,
        };
        gort::sched::run_main(move || {
            body();
            std::process::exit(0)
        });
    }

    fn run(what: &str) -> (Option<i32>, String) {
        let mut child = Command::new(std::env::current_exe().unwrap()).arg(what).stderr(Stdio::piped()).spawn().unwrap();
        let started = Instant::now();
        while child.try_wait().unwrap().is_none() {
            if started.elapsed() > Duration::from_secs(30) {
                child.kill().unwrap();
                panic!("{what} was still running after 30 seconds: {}", String::from_utf8_lossy(&child.wait_with_output().unwrap().stderr));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let out = child.wait_with_output().unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned())
    }

    pub fn end_the_program_when_they_fault() {
        for what in [FAULT, FAULT_AS_ANOTHER_PANICS, FAULT_AS_THE_THREAD_PRINTS, FAULT_AS_A_THREAD_HOLDS_STDERR] {
            let (code, report) = run(what);
            assert_eq!(code, Some(2), "{what}: {report}");
            for part in ["fatal error: unexpected signal during runtime execution\n[signal ", "]\n\ngo2rust: Go positions are unavailable, because the program crashed while looking them up.\n"] {
                assert!(report.contains(part), "{what}: {report}");
            }
        }
    }

    pub fn leave_later_faults_to_be_recovered() {
        for what in [RECOVER_AFTER_A_LOOKUP, RECOVER_AFTER_A_LOOKUP_THAT_PANICKED] {
            let (code, report) = run(what);
            assert_eq!(code, Some(0), "{what}: {report}");
        }
    }
}

#[cfg(target_os = "linux")]
mod signals_without_room {
    pub const RUN: &str = "--run-out-of-room-for-a-signal";

    extern "C" fn nothing(_: i32) {}

    #[inline(never)]
    fn down(n: usize) -> usize {
        if n == usize::MAX {
            return n;
        }
        let frame = std::hint::black_box([n; 32]);
        unsafe { libc::raise(libc::SIGUSR1) };
        down(n + 1) + std::hint::black_box(frame)[n % 32]
    }

    pub fn run() -> ! {
        unsafe { libc::signal(libc::SIGUSR1, nothing as extern "C" fn(i32) as usize) };
        gort::sched::run_main(|| {
            gort::sched::spawn(|| {
                down(0);
            });
            loop {
                gort::sched::yield_now();
            }
        })
    }

    pub fn are_a_stack_overflow() {
        let out = std::process::Command::new(std::env::current_exe().unwrap()).arg(RUN).output().unwrap();
        let report = String::from_utf8_lossy(&out.stderr);
        assert_eq!((out.status.code(), report.matches("fatal error: stack overflow").count()), (Some(2), 1), "{:?}: {report}", out.status);
    }
}

#[cfg(unix)]
mod stacks_of_finished_goroutines {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;

    pub const RUN: &str = "--finish-goroutines-and-rest";
    const GOROUTINES: usize = 1000;
    const MOST_KEPT: usize = 64;
    const RESTS: usize = 10;

    static STARTED: AtomicUsize = AtomicUsize::new(0);
    static ENDED: AtomicUsize = AtomicUsize::new(0);
    static ON_THEIR_STACKS: [AtomicUsize; GOROUTINES] = [const { AtomicUsize::new(0) }; GOROUTINES];

    fn leave_a_mark() {
        let mut mark = [0u64; 1024];
        unsafe { (&raw mut mark[0]).write_volatile(1) };
        ON_THEIR_STACKS[STARTED.fetch_add(1, SeqCst)].store(std::hint::black_box(&raw const mark[0]) as usize, SeqCst);
        while STARTED.load(SeqCst) < GOROUTINES {
            gort::sched::yield_now();
        }
        ENDED.fetch_add(1, SeqCst);
    }

    fn marks_left() -> usize {
        ON_THEIR_STACKS.iter().filter(|p| unsafe { (p.load(SeqCst) as *const u64).read_volatile() } != 0).count()
    }

    pub fn run() -> ! {
        gort::gc::init();
        gort::sched::run_main(|| {
            for _ in 0..GOROUTINES {
                gort::sched::spawn(leave_a_mark);
            }
            while ENDED.load(SeqCst) < GOROUTINES {
                gort::sched::yield_now();
            }
            let at_first = marks_left();
            let went_back = (0..RESTS).any(|_| {
                gort::sched::sleep(Duration::from_secs(2));
                marks_left() <= MOST_KEPT
            });
            println!("{at_first} marks at first, {} at last", marks_left());
            std::process::exit((at_first <= MOST_KEPT || !went_back) as i32)
        })
    }

    pub fn go_back_to_the_system_once_nothing_runs() {
        let out = std::process::Command::new(std::env::current_exe().unwrap()).arg(RUN).output().unwrap();
        assert!(out.status.success(), "{:?}: {}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }
}

#[cfg(target_os = "linux")]
mod signals_of_the_collector {
    use std::process::{Command, Output};

    pub const COLLECT: &str = "--collect-while-threads-allocate";
    pub const COLLECT_WITHOUT_ROOM: &str = "--collect-with-no-room-for-a-queued-signal";
    pub const COLLECT_AMONG_OTHERS: &str = "--collect-among-signals-without-a-sender";
    pub const SIGNAL_ITSELF_WITHOUT_ROOM: &str = "--signal-itself-with-no-room-while-others-collect";
    const RETRIES: &str = "GC_RETRY_SIGNALS";

    static WITHOUT_A_SENDER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    extern "C" fn signal_this_thread_without_a_sender(_: libc::c_int) {
        for signal in [libc::SIGPWR, libc::SIGXCPU] {
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            (info.si_signo, info.si_code) = (signal, libc::SI_USER);
            let sent = unsafe { libc::syscall(libc::SYS_rt_tgsigqueueinfo, libc::getpid(), libc::gettid(), signal, &info) };
            WITHOUT_A_SENDER.fetch_add((sent == 0) as usize, std::sync::atomic::Ordering::Relaxed);
        }
    }

    static COLLECTING: [std::sync::atomic::AtomicI32; 4] = [const { std::sync::atomic::AtomicI32::new(0) }; 4];

    extern "C" fn signal_the_collecting_threads(_: *mut libc::c_void) -> *mut libc::c_void {
        loop {
            for thread in COLLECTING.iter().map(|t| t.load(std::sync::atomic::Ordering::SeqCst)).filter(|&t| t != 0) {
                unsafe { libc::syscall(libc::SYS_tgkill, libc::getpid(), thread, libc::SIGUSR1) };
            }
            unsafe { libc::usleep(50) };
        }
    }

    pub fn collect_among_others() -> ! {
        use std::sync::atomic::Ordering;
        unsafe { libc::alarm(60) };
        gort::gc::init();
        unsafe { libc::signal(libc::SIGUSR1, signal_this_thread_without_a_sender as extern "C" fn(libc::c_int) as usize) };
        let mut never_stopped = 0;
        assert_eq!(unsafe { libc::pthread_create(&mut never_stopped, std::ptr::null(), signal_the_collecting_threads, std::ptr::null_mut()) }, 0);
        let threads: Vec<_> = COLLECTING
            .iter()
            .map(|thread| {
                gort::gc::spawn(1 << 20, || {
                    thread.store(unsafe { libc::gettid() }, Ordering::SeqCst);
                    while WITHOUT_A_SENDER.load(Ordering::Relaxed) < 10_000 {
                        gort::gc::collect();
                    }
                    thread.store(0, Ordering::SeqCst);
                })
            })
            .collect();
        threads.into_iter().for_each(|t| t.join());
        std::process::exit(0)
    }

    pub fn collect() -> ! {
        unsafe { libc::alarm(60) };
        gort::gc::init();
        let threads: Vec<_> = (0..4)
            .map(|_| {
                gort::gc::spawn(1 << 20, || {
                    for n in 0..2000 {
                        std::hint::black_box(vec![n; 100]);
                        if n % 100 == 0 {
                            gort::gc::collect();
                        }
                    }
                })
            })
            .collect();
        threads.into_iter().for_each(|t| t.join());
        println!("{:?}", std::env::var(RETRIES).ok());
        std::process::exit(0)
    }

    pub fn collect_without_room() -> ! {
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_SIGPENDING, &none) }, 0);
        collect()
    }

    fn signal_this_thread_as_a_program_does() {
        use gort::types::Uintptr;
        let (process, thread) = unsafe { (libc::getpid() as usize, libc::gettid() as usize) };
        let (_, _, error) = gort::native::internal_runtime_syscall_linux::Syscall6(Uintptr(libc::SYS_tgkill as usize), Uintptr(process), Uintptr(thread), Uintptr(libc::SIGPWR as usize), Uintptr(0), Uintptr(0), Uintptr(0));
        assert_eq!(error.0, 0);
    }

    pub fn signal_itself_without_room() -> ! {
        use gort::native::os_signal::{signal_enable, signal_recv};
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        const COLLECTIONS: usize = 2000;
        static COLLECTED: AtomicUsize = AtomicUsize::new(0);
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_SIGPENDING, &none) }, 0);
        unsafe { libc::alarm(60) };
        gort::gc::init();
        signal_enable(libc::SIGPWR as u32);
        let collectors: Vec<_> = (0..3)
            .map(|_| {
                gort::gc::spawn(1 << 20, || {
                    while COLLECTED.fetch_add(1, SeqCst) < COLLECTIONS {
                        gort::gc::collect();
                        std::thread::sleep(std::time::Duration::from_micros(100));
                    }
                })
            })
            .collect();
        while COLLECTED.load(SeqCst) < COLLECTIONS {
            signal_this_thread_as_a_program_does();
        }
        collectors.into_iter().for_each(|t| t.join());
        signal_this_thread_as_a_program_does();
        assert_eq!(signal_recv(), libc::SIGPWR as u32);
        std::process::exit(0)
    }

    fn run(what: &str, told: Option<&str>) -> Output {
        let mut run = Command::new(std::env::current_exe().unwrap());
        run.arg(what).env("GC_PRINT_STATS", "1").env_remove(RETRIES);
        if let Some(told) = told {
            run.env(RETRIES, told);
        }
        run.output().unwrap()
    }

    pub fn are_sent_again_only_when_asked() {
        for told in [None, Some("0"), Some("1")] {
            let out = run(COLLECT, told);
            let retries = String::from_utf8_lossy(&out.stderr).contains("Will retry suspend");
            assert_eq!((out.status.code(), retries, String::from_utf8_lossy(&out.stdout).trim()), (Some(0), told == Some("1"), format!("{told:?}").as_str()));
        }
    }

    pub fn are_told_from_others_without_a_sender() {
        let mut run = Command::new(std::env::current_exe().unwrap());
        let out = run.arg(COLLECT_AMONG_OTHERS).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).as_ref()), (Some(0), ""), "{:?}", out.status);
    }

    pub fn are_told_from_the_program_s_own_without_room() {
        let out = run(SIGNAL_ITSELF_WITHOUT_ROOM, None);
        assert_eq!(out.status.code(), Some(0), "{:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    }

    pub fn arrive_without_room_in_the_queue() {
        let out = run(COLLECT_WITHOUT_ROOM, None);
        assert_eq!(out.status.code(), Some(0), "{:?}", out.status);
    }
}

#[cfg(unix)]
mod registers_a_signal_interrupts {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

    pub const RUN: &str = "--collect-while-signals-arrive";
    const TIMES: usize = 3000;

    static HELD: AtomicBool = AtomicBool::new(false);
    static COLLECTED: AtomicBool = AtomicBool::new(false);
    static ENDED: AtomicBool = AtomicBool::new(false);
    static HOLDER: AtomicUsize = AtomicUsize::new(0);

    #[inline(never)]
    fn object() -> (usize, gort::gc::Weak) {
        let object = Box::into_raw(Box::new([7u64; 57])).cast::<u8>();
        (!(object as usize), gort::gc::Weak::new(object))
    }

    #[inline(never)]
    fn forget() {
        std::hint::black_box(&mut [0u8; 4096]);
        #[cfg(target_arch = "aarch64")]
        unsafe {
            std::arch::asm!(
                "mov x0, xzr", "mov x1, xzr", "mov x2, xzr", "mov x3, xzr", "mov x4, xzr", "mov x5, xzr", "mov x6, xzr", "mov x7, xzr",
                "mov x8, xzr", "mov x9, xzr", "mov x10, xzr", "mov x11, xzr", "mov x12, xzr", "mov x13, xzr", "mov x14, xzr", "mov x15, xzr",
                "mov x16, xzr", "mov x17, xzr",
                "movi v0.2d, #0", "movi v1.2d, #0", "movi v2.2d, #0", "movi v3.2d, #0", "movi v4.2d, #0", "movi v5.2d, #0", "movi v6.2d, #0", "movi v7.2d, #0", "movi v16.2d, #0", "movi v17.2d, #0", "movi v18.2d, #0", "movi v19.2d, #0", "movi v20.2d, #0", "movi v21.2d, #0", "movi v22.2d, #0", "movi v23.2d, #0", "movi v24.2d, #0", "movi v25.2d, #0", "movi v26.2d, #0", "movi v27.2d, #0", "movi v28.2d, #0", "movi v29.2d, #0", "movi v30.2d, #0", "movi v31.2d, #0",
                clobber_abi("C"),
            );
        }
        #[cfg(target_arch = "x86_64")]
        unsafe {
            std::arch::asm!(
                "xor eax, eax", "xor ecx, ecx", "xor edx, edx", "xor r8d, r8d", "xor r9d, r9d", "xor r10d, r10d", "xor r11d, r11d",
                "pxor xmm0, xmm0", "pxor xmm1, xmm1", "pxor xmm2, xmm2", "pxor xmm3, xmm3", "pxor xmm4, xmm4", "pxor xmm5, xmm5", "pxor xmm6, xmm6", "pxor xmm7, xmm7", "pxor xmm8, xmm8", "pxor xmm9, xmm9", "pxor xmm10, xmm10", "pxor xmm11, xmm11", "pxor xmm12, xmm12", "pxor xmm13, xmm13", "pxor xmm14, xmm14", "pxor xmm15, xmm15",
                clobber_abi("C"),
            );
        }
    }

    #[inline(never)]
    fn keep_an_object() -> bool {
        HELD.store(false, SeqCst);
        COLLECTED.store(false, SeqCst);
        let (hidden, weak) = object();
        forget();
        let held: usize;
        #[cfg(target_arch = "x86_64")]
        unsafe {
            std::arch::asm!(
                "not rdi", "mov byte ptr [{held}], 1", "2:", "pause", "cmp byte ptr [{collected}], 0", "je 2b",
                inout("rdi") hidden => held, held = in(reg) HELD.as_ptr(), collected = in(reg) COLLECTED.as_ptr(),
            );
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            std::arch::asm!(
                "mvn x0, x0", "mov {seen:w}, #1", "strb {seen:w}, [{held}]", "2:", "yield", "ldrb {seen:w}, [{collected}]", "cbz {seen:w}, 2b",
                inout("x0") hidden => held, seen = out(reg) _, held = in(reg) HELD.as_ptr(), collected = in(reg) COLLECTED.as_ptr(),
            );
        }
        let kept = !weak.get().is_null();
        std::hint::black_box(held);
        kept
    }

    pub fn run() -> ! {
        gort::gc::init();
        gort::sched::run_main(|| {
            HOLDER.store(unsafe { libc::pthread_self() } as usize, SeqCst);
            let collector = gort::gc::spawn(1 << 20, || {
                while !ENDED.load(SeqCst) {
                    if HELD.swap(false, SeqCst) {
                        gort::gc::collect();
                        COLLECTED.store(true, SeqCst);
                    }
                    std::hint::spin_loop();
                }
            });
            let sender = gort::gc::spawn(1 << 20, || {
                while !ENDED.load(SeqCst) {
                    unsafe { libc::pthread_kill(HOLDER.load(SeqCst) as libc::pthread_t, libc::SIGWINCH) };
                    std::thread::sleep(std::time::Duration::from_micros(5));
                }
            });
            let freed = (0..TIMES).filter(|_| !keep_an_object()).count();
            ENDED.store(true, SeqCst);
            collector.join();
            sender.join();
            println!("{freed} of {TIMES} freed");
            std::process::exit((freed > 0) as i32)
        })
    }

    pub fn stay() {
        let out = std::process::Command::new(std::env::current_exe().unwrap()).arg(RUN).output().unwrap();
        assert!(out.status.success(), "{:?}: {}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }
}

fn main() {
    #[cfg(windows)]
    let initial = windows::threads();

    if std::env::args().nth(1).as_deref() == Some(a_pinned_goroutine::RUN) {
        a_pinned_goroutine::run();
    }
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some(signals_without_room::RUN) {
        signals_without_room::run();
    }
    #[cfg(target_os = "linux")]
    match std::env::args().nth(1).as_deref() {
        Some(signals_of_the_collector::COLLECT) => signals_of_the_collector::collect(),
        Some(signals_of_the_collector::COLLECT_AMONG_OTHERS) => signals_of_the_collector::collect_among_others(),
        Some(signals_of_the_collector::COLLECT_WITHOUT_ROOM) => signals_of_the_collector::collect_without_room(),
        Some(signals_of_the_collector::SIGNAL_ITSELF_WITHOUT_ROOM) => signals_of_the_collector::signal_itself_without_room(),
        _ => {}
    }
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref() == Some(registers_a_signal_interrupts::RUN) {
        registers_a_signal_interrupts::run();
    }
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref() == Some(stacks_of_finished_goroutines::RUN) {
        stacks_of_finished_goroutines::run();
    }
    #[cfg(unix)]
    let at_start = threads();
    gort::gc::init();
    lookups_of_go_positions::child();
    #[cfg(windows)]
    {
        windows::child();
        println!("process thread IDs at entry {initial:?}, after collector initialization {:?}", windows::threads());
    }
    #[cfg(windows)]
    threads_start_when_needed(|| windows::threads().difference(&initial).count());
    #[cfg(unix)]
    threads_start_when_needed(|| threads() - at_start);
    let tests: &[(&str, fn())] = &[
        #[cfg(windows)]
        ("windows_call_arguments", windows_call_arguments),
        #[cfg(windows)]
        ("missing_crash_lines", windows::missing_crash_lines),
        #[cfg(windows)]
        ("collector_errors", windows::collector_errors),
        #[cfg(windows)]
        ("the_collector_starts_again_when_memory_vanishes", windows::the_collector_starts_again_when_memory_vanishes),
        #[cfg(windows)]
        ("the_collector_is_the_version_whose_scan_was_read", windows::the_collector_is_the_version_whose_scan_was_read),
        #[cfg(windows)]
        ("threads_get_no_priority_boosts", windows::threads_get_no_priority_boosts),
        #[cfg(windows)]
        ("crashes_open_no_dialogs", windows::crashes_open_no_dialogs),
        #[cfg(windows)]
        ("the_first_thread_keeps_what_only_it_holds", windows::the_first_thread_keeps_what_only_it_holds),
        #[cfg(windows)]
        ("only_usable_processors_count", windows::only_usable_processors_count),
        #[cfg(windows)]
        ("processors_are_counted_at_the_start", windows::processors_are_counted_at_the_start),
        #[cfg(windows)]
        ("first_io_deadline", windows::first_io_deadline),
        #[cfg(windows)]
        ("a_console_shows_whole_characters", windows::a_console_shows_whole_characters),
        #[cfg(windows)]
        ("a_damaged_stack_ends_its_crash_report", windows::a_damaged_stack_ends_its_crash_report),
        #[cfg(windows)]
        ("a_stack_overflow_is_reported_on_every_processor", windows::a_stack_overflow_is_reported_on_every_processor),
        #[cfg(windows)]
        ("overflows_of_every_kind_of_stack_are_reported", windows::overflows_of_every_kind_of_stack_are_reported),
        #[cfg(windows)]
        ("a_goroutine_keeps_its_stack_when_it_starts_coroutines", windows::a_goroutine_keeps_its_stack_when_it_starts_coroutines),
        #[cfg(windows)]
        ("stacks_that_get_no_memory_end_the_program", windows::stacks_that_get_no_memory_end_the_program),
        #[cfg(windows)]
        ("crashes_in_libraries_are_reported_on_every_stack", windows::crashes_in_libraries_are_reported_on_every_stack),
        #[cfg(windows)]
        ("a_library_may_go_on_after_an_illegal_instruction_on_arm", windows::a_library_may_go_on_after_an_illegal_instruction_on_arm),
        #[cfg(windows)]
        ("a_call_to_nowhere_is_reported", windows::a_call_to_nowhere_is_reported),
        #[cfg(windows)]
        ("faults_are_recovered_under_windows_own_code", windows::faults_are_recovered_under_windows_own_code),
        #[cfg(windows)]
        ("a_debugger_sees_faults_and_lets_them_be_recovered", windows::a_debugger_sees_faults_and_lets_them_be_recovered),
        ("lookups_of_go_positions_end_the_program_when_they_fault", lookups_of_go_positions::end_the_program_when_they_fault),
        ("lookups_of_go_positions_leave_later_faults_to_be_recovered", lookups_of_go_positions::leave_later_faults_to_be_recovered),
        ("aligned_allocations_survive_neighbor_frees", aligned_allocations_survive_neighbor_frees),
        ("the_settings_of_every_go_version_are_go_lists", the_settings_of_every_go_version_are_go_lists),
        ("a_thread_that_ends_keeps_its_state_until_it_drops_it", a_thread_that_ends_keeps_its_state_until_it_drops_it),
        ("arrays_larger_than_the_stack", arrays_larger_than_the_stack), ("append_with_spare_capacity", append_with_spare_capacity), ("append_shared_storage", append_shared_storage), ("grown_slices_are_zero_past_their_length", grown_slices_are_zero_past_their_length), ("collections_wait_for_as_much_garbage_as_gos", collections_wait_for_as_much_garbage_as_gos), ("copying_shared_storage", copying_shared_storage), ("profile_stacks_share_the_record", profile_stacks_share_the_record), ("switches_there_and_back", switches_there_and_back), #[cfg(any(windows, target_arch = "aarch64"))] ("switches_keep_vector_registers", switches_keep_vector_registers), ("thread_locals_hold_objects", thread_locals_hold_objects), #[cfg(target_os = "macos")] ("variadic_c_functions_get_their_arguments", variadic_c_functions_get_their_arguments), ("backtraces_end_at_the_goroutine", backtraces_end_at_the_goroutine), ("many_stacks", many_stacks), #[cfg(unix)] ("stacks_of_finished_goroutines_go_back_to_the_system_once_nothing_runs", stacks_of_finished_goroutines::go_back_to_the_system_once_nothing_runs), ("deep_running_stacks_are_scanned_once", deep_running_stacks_are_scanned_once), ("every_thread_keeps_what_only_it_holds", every_thread_keeps_what_only_it_holds), ("objects_held_only_in_vector_registers_stay", objects_held_only_in_vector_registers_stay), #[cfg(unix)] ("objects_held_only_in_registers_a_signal_interrupts_stay", registers_a_signal_interrupts::stay), ("pointers_that_move_while_others_collect_stay", pointers_that_move_while_others_collect_stay), ("the_windows_collector_is_compiled_file_by_file", the_windows_collector_is_compiled_file_by_file), ("itabs", itabs), ("the_small_printer_prints_only_what_it_prints_as_go_does", the_small_printer_prints_only_what_it_prints_as_go_does), ("coroutines", coroutines), #[cfg(target_os = "linux")] ("signals_without_room_are_a_stack_overflow", signals_without_room::are_a_stack_overflow), #[cfg(target_os = "linux")] ("signals_of_the_collector_are_sent_again_only_when_asked", signals_of_the_collector::are_sent_again_only_when_asked), #[cfg(target_os = "linux")] ("signals_of_the_collector_are_told_from_others_without_a_sender", signals_of_the_collector::are_told_from_others_without_a_sender), #[cfg(target_os = "linux")] ("signals_of_the_collector_are_told_from_the_program_s_own_without_room", signals_of_the_collector::are_told_from_the_program_s_own_without_room), #[cfg(target_os = "linux")] ("signals_of_the_collector_arrive_without_room_in_the_queue", signals_of_the_collector::arrive_without_room_in_the_queue), ("unbuffered_handoff_is_not_a_deadlock", unbuffered_handoff_is_not_a_deadlock), ("a_pinned_goroutine_keeps_running_when_it_hands_over_a_lock", a_pinned_goroutine::keeps_running_when_it_hands_over_a_lock), ("headers_are_gcs", abi_data::headers_are_gcs), ("kinds_point_at_their_parts", abi_data::kinds_point_at_their_parts), ("pointers_are_direct", abi_data::pointers_are_direct), ("methods_are_in_the_uncommon_type", abi_data::methods_are_in_the_uncommon_type), ("threads_agree_on_a_methods_name", abi_data::threads_agree_on_a_methods_name), ("function_objects", function_objects), ("runtime_types_have_their_methods", runtime_types_have_their_methods), ("only_this_thread_rs_reaches_a_thread_directly", only_this_thread_rs_reaches_a_thread_directly), ("no_wait_hides_its_registers_from_the_collector", no_wait_hides_its_registers_from_the_collector), #[cfg(all(unix, target_arch = "x86_64"))] ("objects_held_only_below_the_stack_pointer_stay", objects_held_only_below_the_stack_pointer_stay), ("self_referring_generic_types_are_described", self_referring_generic_types_are_described), ("named_descriptors_keep_their_identity", named_descriptors_keep_their_identity), ("small_values_share_boxes", small_values_share_boxes), ("pointer_free_types_say_so", pointer_free_types_say_so)];
    thread_locals_hold_objects();
    let filter = std::env::args().nth(1).filter(|a| !a.starts_with('-'));
    let args: Vec<String> = std::env::args().collect();
    let skipped: Vec<&str> = args.windows(2).filter(|pair| pair[0] == "--skip").map(|pair| pair[1].as_str()).collect();
    let mut failed = 0;
    hold(|weak| assert!(HELD_BY_MAIN.set(weak).is_ok()), || {
        for (name, f) in tests {
            if filter.as_deref().is_some_and(|w| !name.contains(w)) || skipped.contains(name) {
                continue;
            }
            let f = *f;
            let ok = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let done = ok.clone();
            gort::gc::spawn(64 << 20, move || {
                if std::panic::catch_unwind(f).is_ok() {
                    done.store(true, std::sync::atomic::Ordering::SeqCst);
                }
            })
            .join();
            let ok = ok.load(std::sync::atomic::Ordering::SeqCst);
            println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
            failed += !ok as usize;
        }
    });
    if failed > 0 {
        std::process::exit(1);
    }
    if filter.is_none_or(|w| "sleeps_end_on_time_in_a_background_process".contains(&w)) {
        gort::sched::run_main(|| {
            #[cfg(target_os = "macos")]
            assert_eq!(unsafe { libc::setpriority(libc::PRIO_DARWIN_PROCESS, 0, libc::PRIO_DARWIN_BG) }, 0);
            let ok = sleeps_end_on_time();
            println!("test sleeps_end_on_time_in_a_background_process ... {}", if ok { "ok" } else { "FAILED" });
            std::process::exit(!ok as i32);
        });
    }
}

fn sleeps_end_on_time() -> bool {
    use std::time::{Duration, Instant};
    const LENGTH: Duration = Duration::from_millis(20);
    fn late(wait: impl FnOnce()) -> Duration {
        let start = Instant::now();
        wait();
        start.elapsed().saturating_sub(LENGTH)
    }
    fn median(mut times: Vec<Duration>) -> Duration {
        times.sort();
        times[times.len() / 2]
    }
    #[cfg(unix)]
    fn system_wait() {
        unsafe { libc::poll(std::ptr::null_mut(), 0, LENGTH.as_millis() as i32); }
    }
    #[cfg(windows)]
    fn system_wait() {
        std::thread::sleep(LENGTH);
    }
    let (sleeps, waits) = (0..60)
        .map(|_| (late(|| gort::sched::sleep(LENGTH)), late(system_wait)))
        .unzip();
    let (sleep, wait) = (median(sleeps), median(waits));
    println!("a goroutine's sleep ends {sleep:?} late, and the system's wait {wait:?}");
    sleep < wait * 3 / 2 + Duration::from_millis(1)
}

mod self_referring_generic {
    use gort::prelude::*;

    #[derive(Clone, Copy)]
    #[repr(C)]
    pub struct Node<K: GoType + Zero> {
        pub key: K,
        pub next: Ptr<Node<K>>,
        pub pair: Ptr<[Node<K>; 2]>,
    }

    impl<K: GoType + Zero> Zero for Node<K> {
        fn zero() -> Self {
            Node { key: K::zero(), next: Ptr::zero(), pair: Ptr::zero() }
        }
    }

    impl<K: GoType + Zero> GoType for Node<K> {
        fn go_type() -> &'static gort::Type {
            fn field(name: &'static str, typ: fn() -> &'static gort::Type) -> gort::iface::Field {
                gort::iface::Field { name, typ, offset: 0, embedded: false, pkg: "main", tag: b"" }
            }
            let name = || format!("main.node[{}]", K::go_type().name);
            let fields = gort::Parts::Struct(|| vec![field("key", K::go_type), field("next", <Ptr<Node<K>> as GoType>::go_type), field("pair", <Ptr<[Node<K>; 2]> as GoType>::go_type)]);
            gort::describe_instance::<Self>(name, "main", gort::iface::Kind::Struct, gort::SIZE_FROM_PARTS, || vec![], fields)
        }
    }
}

fn named_descriptors_keep_their_identity() {
    use gort::prelude::*;

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Link {
        next: Ptr<Link>,
    }

    go_metadata! {
        struct Link("main.Link", "main", 8, comparable) {
            private next: Ptr<Link>,
        }
    }

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Record<T> {
        item: T,
    }

    go_metadata! {
        struct Record<T: [GoValue]>(|| format!("main.Record[{}]", T::go_type().name), "main", gort::SIZE_FROM_PARTS, instance) {
            private item: T,
        }
    }

    let link = Link::go_type();
    let (tx, rx) = std::sync::mpsc::channel();
    gort::gc::spawn(1 << 20, move || tx.send(Link::go_type()).unwrap()).join();
    assert!(std::ptr::eq(link, rx.recv().unwrap()));
    let next = (link.fields[0].typ)();
    assert!(std::ptr::eq(next.elem.unwrap()(), link));
    let byte = Record::<u8>::go_type();
    let word = Record::<u64>::go_type();
    assert_eq!((byte.rsize, word.rsize), (1, 8));
    assert_eq!(Iface::new(Record { item: 42u64 }).assert::<Record<u64>>().item, 42);
    assert!(!Iface::new(Record { item: 42u64 }).is::<Record<u8>>());
}

fn self_referring_generic_types_are_described() {
    use gort::prelude::*;
    use self_referring_generic::Node;
    let pointer = <Ptr<[Node<isize>; 2]> as GoType>::go_type();
    assert_eq!(pointer.name, "*[2]main.node[int]");
    let comparable = <Node<isize> as GoType>::go_type();
    assert_eq!(comparable.size(), 24);
    assert!(comparable.eq().is_some() && comparable.hash().is_some());
    assert_eq!(<[Node<isize>; 2] as GoType>::go_type().size(), 48);
    let uncomparable = <Node<gort::Slice<isize>> as GoType>::go_type();
    assert_eq!(uncomparable.size(), 40);
    assert!(uncomparable.eq().is_none() && uncomparable.hash().is_none());
}

fn arrays_larger_than_the_stack() {
    use gort::{go::GoType, GoString, Ptr};
    type Strings = [GoString; 65536];
    let (send, receive) = std::sync::mpsc::channel();
    gort::gc::spawn(512 << 10, move || {
        let t = Strings::go_type();
        let values = (t.ptr.unwrap().new)();
        let src = values.downcast_ref::<Ptr<Strings>>().unwrap();
        let last = src.elem(65535);
        assert!(last.load().as_bytes().is_empty());
        last.store(GoString::lit("last"));
        let copy = unsafe { (t.boxv)(src.raw().cast()) };
        let zero = (t.zero)();
        unsafe { (t.copy)(src.raw().cast(), zero.downcast_ref::<Strings>().unwrap().as_ptr().cast()) };
        assert!(last.load().as_bytes().is_empty());
        assert_eq!(copy.downcast_ref::<Strings>().unwrap()[65535].as_bytes(), b"last");
        send.send(()).unwrap();
    }).join();
    receive.recv().unwrap();
}

#[cfg(windows)]
fn windows_call_arguments() {
    use gort::go::Variadic;
    use gort::native::syscall::syscalln;
    use gort::Slice;

    extern "system" fn odd(a: usize, b: usize, c: usize, d: usize, e: usize, f: usize, g: usize, h: usize, i: usize, j: usize, k: usize) -> usize {
        let words = [a, b, c, d, e, f, g, h, i, j, k];
        let value = words.iter().fold(0usize, |v, x| v.wrapping_mul(13).wrapping_add(*x));
        unsafe { windows_sys::Win32::Foundation::SetLastError(42) };
        value
    }

    extern "system" fn even(a: usize, b: usize, c: usize, d: usize, e: usize, f: usize, g: usize, h: usize, i: usize, j: usize) -> usize {
        odd(a, b, c, d, e, f, g, h, i, j, 0)
    }

    let before = gort::native::runtime::NumCgoCall();
    let args = Slice::from_vec((1usize..=11).map(gort::Uintptr).collect());
    for (f, n, want) in [(odd as *const (), 11, 161792257794u64 as usize), (even as *const (), 10, 161792257783u64 as usize)] {
        let (value, _, error) = syscalln::<usize>(gort::Uintptr(f as usize), gort::Uintptr(n), Variadic(args));
        assert_eq!((value.0, error), (want, 42));
    }
    assert_eq!(gort::native::runtime::NumCgoCall() - before, 2);
}

fn the_settings_of_every_go_version_are_go_lists() {
    use gort::func::Func;
    use gort::string::GoString;
    use std::process::Command;
    use std::sync::Mutex;
    static LINKED: Mutex<Option<GoString>> = Mutex::new(None);
    let linked = || {
        gort::native::internal_godebug::setUpdate(Func::from(|defaults, _| *LINKED.lock().unwrap() = Some(defaults)));
        String::from_utf8(LINKED.lock().unwrap().unwrap().as_bytes().to_vec()).unwrap()
    };
    let go = |dir: &std::path::Path, args: &[&str]| {
        let out = Command::new("go").args(args).current_dir(dir).env("GOWORK", "off").env("GOFLAGS", "").env_remove("GOFIPS140").output().unwrap();
        assert!(out.status.success(), "go {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim_end().to_string()
    };
    let dir = std::env::temp_dir().join(format!("gort-godebug-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.go"), "package main\n\nfunc main() {}\n").unwrap();
    let listed = |go_line: &str| {
        std::fs::write(dir.join("go.mod"), format!("module program\n\n{go_line}\n")).unwrap();
        go(&dir, &["list", "-f", "{{.DefaultGODEBUG}}", "."])
    };
    let newest: u32 = go(&dir, &["env", "GOVERSION"]).split('.').nth(1).unwrap().parse().unwrap();
    for minor in 1..=newest {
        gort::godebug::defaults_of_go(&format!("1.{minor}"));
        assert_eq!(linked(), listed(&format!("go 1.{minor}")), "Go 1.{minor}");
    }
    gort::godebug::defaults_of_go("1.16");
    assert_eq!(linked(), listed(""), "a module without a go line");
    for minor in [20, 23, newest] {
        gort::godebug::defaults_of_go(&format!("1.{minor}")).with("panicnil=0").with("http2client=0").with("x509usepolicies=0");
        assert_eq!(linked(), listed(&format!("go 1.{minor}\n\ngodebug (\n\tx509usepolicies=0\n\tpanicnil=0\n\thttp2client=0\n)")), "Go 1.{minor} with settings of its own");
    }
    gort::godebug::defaults_of_go(&format!("1.{newest}"));
    assert_eq!(linked(), "");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn aligned_allocations_survive_neighbor_frees() {
    use std::alloc::{alloc, dealloc, realloc, Layout};
    let layout = Layout::from_size_align(17, 128).unwrap();
    let grown = Layout::from_size_align(50, 128).unwrap();
    unsafe {
        let mut blocks = Vec::with_capacity(256);
        for _ in 0..256 {
            let p = alloc(layout);
            assert!(!p.is_null() && (p as usize).is_multiple_of(128));
            p.write_bytes(77, layout.size());
            blocks.push(p);
        }
        blocks.sort_unstable();
        for pair in blocks.chunks_exact(2) {
            dealloc(pair[0], layout);
        }
        for pair in blocks.chunks_exact(2) {
            let p = realloc(pair[1], layout, grown.size());
            assert!(!p.is_null() && (p as usize).is_multiple_of(128));
            assert_eq!(std::slice::from_raw_parts(p, 17), &[77; 17]);
            dealloc(p, grown);
        }
    }
}
