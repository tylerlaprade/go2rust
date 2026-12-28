// Translated from Go by go2rust.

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
            sync::Mutex::Lock(addr!(s.mu));
            {
                let r_ = addr!(s.mu);
                defers.push("(*sync.Mutex).Unlock", move || {
                    sync::Mutex::Unlock(r_);
                });
            }
            set!(s.finished += 1isize);
            if !err.is_nil() {
                set!(s.failed += 1isize);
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
                variadic![Iface::new(n), errOdd().load().to_any()],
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
            defers.push_any(move || {
                gort::panic::deferred_func(&f1);
                f1.get()();
            });
        }
        let mut jobs: Chan<Job> = Chan::<Job>::new(0);
        let mut results: Chan<Result> = Chan::<Result>::new(workers);
        let mut stats: Ptr<Stats> = Ptr::new(Stats { ..Zero::zero() });
        let wg: Ptr<sync::WaitGroup> = Ptr::new_zero();
        for k2 in 0..workers {
            sync::WaitGroup::Add(wg, 1isize);
            {
                go_spawn(move || {
                    defer_scope(|defers| {
                        {
                            let r_ = wg;
                            defers.push("(*sync.WaitGroup).Done", move || {
                                sync::WaitGroup::Done(r_);
                            });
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
                        defers.push_any(move || {
                            arg4.close();
                        });
                    }
                    for (mut i, mut input) in inputs.range() {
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
            let ch9 = results;
            while let Some(k7) = ch9.recv_until_closed() {
                let mut result: Result = k7;
                set!(ordered[result.Job.ID] = result);
            }
        }
        result0_.store(ordered);
        result1_.store(stats);
        return;
    });
    (result0_.load(), result1_.load())
}

pub fn main_go() {
    let (mut results, mut stats): (gort::Slice<Result>, Ptr<Stats>) = run(
        gort::Slice::from(vec![4isize, 7isize, 10isize, 3isize, 0isize]),
        3isize,
    );
    for (_, mut r) in results.range() {
        if errors::Is(r.Err, errOdd().load()) {
            fmt::Printf(
                GoString::lit("job %d failed: %v\n"),
                variadic![Iface::new(r.Job.ID), r.Err.to_any()],
            );
            continue;
        }
        fmt::Printf(
            GoString::lit("job %d: %d -> %d\n"),
            args![r.Job.ID, r.Job.Input, r.Output],
        );
    }
    fmt::Println(args![
        get!(stats.finished),
        GoString::lit("finished,"),
        get!(stats.failed),
        GoString::lit("failed")
    ]);
    let mut quit: Chan<()> = Chan::<()>::new(0);
    let mut ticks: Chan<isize> = Chan::<isize>::new(0);
    {
        go_spawn(move || {
            defer_scope(|defers| {
                {
                    let arg3 = ticks;
                    defers.push_any(move || {
                        arg3.close();
                    });
                }
                {
                    let mut n: isize = 1isize;
                    loop {
                        {
                            let v4 = n;
                            match select(vec![ticks.send_case(v4), quit.recv_case()], false) {
                                (0, _) => {}
                                (1, got5) => {
                                    return;
                                }
                                _ => unreachable!(),
                            }
                        }
                        n += 1isize;
                    }
                }
            });
        });
    }
    fmt::Println(args![ticks.recv(), ticks.recv(), ticks.recv()]);
    quit.close();
    {
        let ch6 = time::After(time::Millisecond);
        let ch8 = Chan::<isize>::new(0);
        match select(vec![ch6.recv_case(), ch8.recv_case()], false) {
            (0, got7) => {
                fmt::Println(args![GoString::lit("timed out")]);
            }
            (1, got9) => {
                fmt::Println(args![GoString::lit("never")]);
            }
            _ => unreachable!(),
        }
    }
}
