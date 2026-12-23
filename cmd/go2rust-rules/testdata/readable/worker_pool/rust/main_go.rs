// Translated from Go by go2rust.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_mut,
    unused_variables,
    unused_parens,
    unreachable_code,
    arithmetic_overflow,
    unconditional_panic,
    dead_code,
    unused_imports,
    clippy::all
)]

use super::*;
use go_context as context;
use go_errors as errors;
use go_fmt as fmt;
use go_sync as sync;
use go_time as time;
use gort::prelude::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Job {
    pub ID: isize,
    pub Input: isize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Result {
    pub Job: Job,
    pub Output: isize,
    pub Err: error,
}

pub fn errOdd() -> Ptr<error> {
    static V: std::sync::OnceLock<Ptr<error>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<error>::new_zero())
}
pub(crate) fn init_errOdd_() {
    errOdd().store(errors::New(GoString::lit("odd input")));
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Stats {
    pub mu: sync::Mutex,
    pub finished: isize,
    pub failed: isize,
}

impl Stats {
    pub fn record(mut s: Ptr<Stats>, mut err: error) {
        defer_scope(|defers| {
            sync::Mutex::Lock(s.project(|v_| &mut v_.mu));
            {
                let r_ = s.project(|v_| &mut v_.mu);
                defers.push(std::boxed::Box::new(move || {
                    gort::panic::deferred(Some("(*sync.Mutex).Unlock"));
                    sync::Mutex::Unlock(r_);
                }));
            }
            {
                let value = (s.with(|v_| v_.finished) + 1isize);
                s.with_mut(|v_| v_.finished = value);
            }
            if !err.is_nil() {
                {
                    let value = (s.with(|v_| v_.failed) + 1isize);
                    s.with_mut(|v_| v_.failed = value);
                }
            }
        });
    }
}

pub fn halve(mut n: isize) -> (isize, error) {
    if go_rem(n, 2isize) != 0isize {
        return (
            0isize,
            fmt::Errorf(
                GoString::lit("halve %d: %w"),
                Variadic(gort::Slice::from(vec![
                    Iface::new(n),
                    errOdd().load().to_any(),
                ])),
            ),
        );
    }
    return (go_div(n, 2isize), <error as Zero>::zero());
}

/// worker halves inputs until jobs is closed or ctx is done.
pub fn worker(
    mut ctx: context::Context,
    mut jobs: RecvChan<Job>,
    mut results: SendChan<Result>,
    mut stats: Ptr<Stats>,
) {
    {
        loop {
            {
                let ch1 = context::Context::Done(&ctx);
                match select(vec![ch1.recv_case(), jobs.recv_case()], false) {
                    (0, got2) => {
                        return;
                    }
                    (1, got3) => {
                        let mut job: Job = got3.0.downcast::<Job>();
                        let mut ok: bool = got3.1;
                        if !ok {
                            return;
                        }
                        let (mut output, mut err): (isize, error) = halve(job.Input);
                        Stats::record(stats, err);
                        results.send(Result {
                            Job: job,
                            Output: output,
                            Err: err,
                        });
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

pub fn run(
    mut inputs: gort::Slice<isize>,
    mut workers: isize,
) -> (gort::Slice<Result>, Ptr<Stats>) {
    let result0_ = Ptr::<gort::Slice<Result>>::new_zero();
    let result1_ = Ptr::<Ptr<Stats>>::new_zero();
    defer_scope(|defers| {
        let (mut ctx, mut cancel): (context::Context, context::CancelFunc) =
            context::WithTimeout(context::Background(), time::Minute);
        {
            let f1 = cancel.0;
            defers.push(std::boxed::Box::new(move || {
                gort::panic::deferred_func(&f1);
                f1.get()();
            }));
        }
        let mut jobs: Chan<Job> = Chan::<Job>::new(0);
        let mut results: Chan<Result> = Chan::<Result>::new(workers);
        let mut stats: Ptr<Stats> = Ptr::new(Stats { ..Zero::zero() });
        let wg: Ptr<sync::WaitGroup> = Ptr::new_zero();
        for k2 in 0..(workers) {
            sync::WaitGroup::Add(wg, 1isize);
            {
                go_spawn(move || {
                    defer_scope(|defers| {
                        {
                            let r_ = wg;
                            defers.push(std::boxed::Box::new(move || {
                                gort::panic::deferred(Some("(*sync.WaitGroup).Done"));
                                sync::WaitGroup::Done(r_);
                            }));
                        }
                        worker(ctx, jobs.recv_only(), results.send_only(), stats);
                    });
                });
            }
        }
        {
            go_spawn(move || {
                defer_scope(|defers| {
                    {
                        let arg4 = jobs;
                        defers.push(std::boxed::Box::new(move || {
                            arg4.close();
                        }));
                    }
                    for (k5, v6) in inputs.range() {
                        let mut i: isize = k5;
                        let mut input: isize = v6;
                        jobs.send(Job {
                            ID: i,
                            Input: input,
                        });
                    }
                });
            });
        }
        // Close results once every worker has returned, which ends the loop below.
        {
            go_spawn(move || {
                sync::WaitGroup::Wait(wg);
                results.close();
            });
        }
        let mut ordered: gort::Slice<Result> = gort::Slice::<Result>::make_len(inputs.len());
        {
            let ch10 = results;
            while let Some(k7) = ch10.recv_until_closed() {
                let mut result: Result = k7;
                {
                    let t9 = ordered;
                    let value = result;
                    t9.elem_ptr(result.Job.ID).store(value);
                }
            }
        }
        {
            let r11 = ordered;
            let r12 = stats;
            result0_.store(r11);
            result1_.store(r12);
            return;
        }
    });
    (result0_.load(), result1_.load())
}

pub fn main_go() {
    let (mut results, mut stats): (gort::Slice<Result>, Ptr<Stats>) = run(
        gort::Slice::from(vec![4isize, 7isize, 10isize, 3isize, 0isize]),
        3isize,
    );
    for (k1, v2) in results.range() {
        let mut r: Result = v2;
        if {
            let a3 = errOdd().load();
            errors::Is(r.Err, a3)
        } {
            {
                let a4 = Iface::new(r.Job.ID);
                let a5 = r.Err.to_any();
                fmt::Printf(
                    GoString::lit("job %d failed: %v\n"),
                    Variadic(gort::Slice::from(vec![a4, a5])),
                )
            };
            continue;
        }
        {
            let a6 = Iface::new(r.Job.ID);
            let a7 = Iface::new(r.Job.Input);
            let a8 = Iface::new(r.Output);
            fmt::Printf(
                GoString::lit("job %d: %d -> %d\n"),
                Variadic(gort::Slice::from(vec![a6, a7, a8])),
            )
        };
    }
    {
        let a9 = Iface::new(stats.with(|v_| v_.finished));
        let a10 = Iface::new(stats.with(|v_| v_.failed));
        fmt::Println(Variadic(gort::Slice::from(vec![
            a9,
            Iface::new(GoString::lit("finished,")),
            a10,
            Iface::new(GoString::lit("failed")),
        ])))
    };
    let mut quit: Chan<()> = Chan::<()>::new(0);
    let mut ticks: Chan<isize> = Chan::<isize>::new(0);
    {
        go_spawn(move || {
            defer_scope(|defers| {
                {
                    let arg11 = ticks;
                    defers.push(std::boxed::Box::new(move || {
                        arg11.close();
                    }));
                }
                {
                    let mut n: isize = 1isize;
                    loop {
                        {
                            let v12 = n;
                            match select(vec![ticks.send_case(v12), quit.recv_case()], false) {
                                (0, _) => {}
                                (1, got13) => {
                                    {
                                        return;
                                    }
                                }
                                _ => unreachable!(),
                            }
                        }
                        n = (n + 1isize);
                    }
                }
            });
        });
    }
    {
        let a14 = Iface::new(ticks.recv());
        let a15 = Iface::new(ticks.recv());
        let a16 = Iface::new(ticks.recv());
        fmt::Println(Variadic(gort::Slice::from(vec![a14, a15, a16])))
    };
    quit.close();
    {
        let ch17 = time::After(time::Millisecond);
        let ch19 = Chan::<isize>::new(0);
        match select(vec![ch17.recv_case(), ch19.recv_case()], false) {
            (0, got18) => {
                fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(
                    GoString::lit("timed out"),
                )])));
            }
            (1, got20) => {
                fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(
                    GoString::lit("never"),
                )])));
            }
            _ => unreachable!(),
        }
    }
}

go_metadata! {
    struct Job("main.Job", "main", 16, comparable) {
        exported ID: isize,
        exported Input: isize,
    }
}

go_metadata! {
    struct Result("main.Result", "main", 40, comparable) {
        exported Job: Job,
        exported Output: isize,
        exported Err: error,
    }
}

go_metadata! {
    struct Stats("main.Stats", "main", 24, comparable) {
        private mu: sync::Mutex,
        private finished: isize,
        private failed: isize,
    }
    pointer record(a0_: error) -> () = "main.record(error)";
}
