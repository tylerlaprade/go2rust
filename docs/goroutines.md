# Goroutines on a scheduler of our own

Status: steps 1 to 4, 6 and 7 done (December 13, 2026): goroutines are
coroutines on GOMAXPROCS workers, timers fire from the monitor's heap,
and `iter.Pull`'s sequences run on coroutines. Finalizers still have a
thread of their own.
This document says why goroutines could not stay threads and how they
changed.

## The current model

`go f()` starts an OS thread (`gc::spawn`, 64 MiB of stack), and the
main goroutine runs on a thread with 1 GiB. A goroutine that waits
sleeps its thread on a condition variable, registered by the address it
waits on (`sched::wait_on`), and what changes that address wakes it
(`sched::notify_key`). Every armed timer has a thread of its own that
sleeps until the timer's time.

## What the current model cannot do

**Many goroutines.** Go programs start goroutines by the hundred
thousand: a goroutine per connection, per request, per cell of a
simulation. A thread costs a kernel task, a kernel stack and two memory
mappings (the stack and its guard page). Linux allows 65,530 mappings
per process (`vm.max_map_count`) and a few tens of thousands of tasks
per user (`ulimit -u`), so a program dies near 30,000 live goroutines
with `cannot start a thread: error 11`. A program with 50,000
goroutines waiting on one channel, which Go runs in 0.2 s (under load,
on two cores), does not run.

**Cheap handoffs.** A channel send to a waiting receiver wakes its
thread through the kernel, and Go switches goroutines in user space. A
ping-pong of 20,000 round trips on unbuffered channels takes 0.25 s
translated (debug build, 12 µs a round trip) and 13 ms in Go.

**Timers.** 100,000 armed timers are 100,000 threads.

## The model

Go's: goroutines are coroutines that a few OS threads run.

- **A goroutine** is a stack, its saved registers and its state: the
  panics it is running and the deferred call it is in (`panic.rs`'s
  thread-locals today), whether it is main, its profiling labels. A
  goroutine that waits saves its registers on its stack and switches to
  its thread's scheduler, which runs the next goroutine ready to run.
- **Workers.** `GOMAXPROCS` threads run goroutines from one run queue.
- **Stacks** are slots in one reserved region of address space
  (`MAP_NORESERVE`): 1 GiB for main and for up to 16,384 goroutines at
  once, as gc allows 1 GB, and 256 MiB for the others, so that more of
  them fit. The large ones take at most an
  eighth of the address space.
  Pages are committed when touched. A goroutine takes its
  slot when it first runs, not when it is started, so goroutines
  waiting to run hold none, and it takes the slot the last goroutine to
  finish gave back, whose pages are still there. A finished goroutine's
  slot goes back to the free list; a slot that was used deep gives its
  pages beyond the first 64 KiB back to the system (`MADV_DONTNEED`),
  and a mapping of 64 slots all free gives back all of its pages,
  unless it is the only such mapping. Where Linux counts all writable
  memory as used (`vm.overcommit_memory` is 2), a stack is mapped
  without access instead, and the fault handler opens it 64 KiB past
  what a goroutine touches. On Windows a stack is reserved, and Windows
  commits it page by page through a guard region, as it does a thread's.
- **The switch** is a dozen instructions of assembly per architecture
  (x86-64 and AArch64): push the callee-saved registers, store the
  stack pointer, load the other, pop. On Windows it also switches the
  thread block's record of the stack. A new goroutine's first frame
  ends unwinding (`.cfi_undefined`, or a zero return address on
  Windows), so `Backtrace` and Go panics stop
  at the goroutine's function.
- **Waiting** stays `sched::wait_on` for the runtime's semaphores and
  sleeps: the goroutine registers under the scheduler's lock and
  switches away, and the scheduler releases the lock on its own stack.
  `notify_key` puts the goroutines it wakes on the run queue. Channels
  wait as gc's do (step 7): each has a lock of its own, a goroutine
  parks in the channel's queue (`sched::park`), and the goroutine that
  completes its operation hands it the value and wakes it
  (`sched::unpark`).
- **Timers** are a heap that one thread serves. `time.Sleep` waits on
  the heap.
- **Deadlock** is exact: the run queue empty, every worker idle, no
  timer active and no goroutine in a call outside the runtime. The
  report names each goroutine's wait (`[chan receive]`, `[select]`,
  `[sync.Mutex.Lock]`), as gc's does.

### Blocking calls and goroutines that never wait

A goroutine in a blocking system call, or in a loop that never waits,
holds its worker. gc preempts such loops with signals, at safe points
its compiler marks. Rust code has no such points: a signal could stop a
goroutine inside `malloc` or holding the runtime's locks.

Instead, a monitor thread starts another worker when goroutines are
ready to run, no worker is idle, and no worker has switched goroutines
for 10 ms, gc's time slice. Time in collections, which stop every
thread, does not count toward the 10 ms; a collection does not count as
a switch either, so a goroutine that allocates or calls `runtime.GC`
without end does not hold the others back. After a collection a
program asks for, its goroutine yields, or sleeps for as long as the
collection took when other workers are running: they wait for the
collector's lock, which a goroutine that collects in a loop would take
again before they wake. The
long-running goroutine keeps its thread, which the OS time-slices, as
today. Workers beyond `GOMAXPROCS` stop when they next find nothing to
run. This needs no change to system calls and no preemption, and every
goroutine that can run gets to.

### The collector

Boehm scans each registered thread's stack from its stack pointer to
the stack's base. A worker's stack pointer is in a goroutine's slot,
so:

- a switch takes the collector's lock (`GC_alloc_lock`), sets the
  thread's stack base to the slot's top (`GC_set_stackbottom`), switches
  and releases it on the other side, so no collection sees a half-done
  switch;
- the stacks of goroutines that are not running are roots that a
  callback pushes (`GC_set_push_other_roots`), from each goroutine's
  saved stack pointer to its slot's top. The list of goroutines changes
  only under the same lock.

With a collector of our own, the scheduler hands it the same ranges.

### Stack overflow

A guard page below each stack is a mapping of its own, and two per
goroutine bring back the limit near 30,000 on Linux. There, guard pages
take at most half the mappings the system allows (the first 16,382
goroutines' slots by default); later slots have guard pages that aren't
mappings (`MADV_GUARD_INSTALL`), which Linux has had since 6.13. On an
older Linux a later slot has its guard page only while its goroutine
runs: `switch_to` makes it before the switch, and the thread that runs
the goroutine lifts it before it leaves. A program that has used up its
mappings stops there with a fatal error. A goroutine reaches the bottom
of its slot only when its Rust frames fill it. Touching a guard page
prints Go's
`fatal error: stack overflow` and exits with status 2, from a signal
handler on a stack of its own. The collector never reads a guard page: a
thread it stopped there is read from the lowest address above it.

## What stays the same

- The generated code. Nothing in the rules changes.
- `sched::wait_on` and `notify_key`, and every `sync` operation written
  over them.
- A program with a data race keeps it: goroutines on different workers
  run in parallel.

## Steps

1. Stacks and the switch: `rt/src/stack.rs` (slots, the free list,
   the switch, contexts the collector scans), tested in
   `rt/tests/runtime.rs`: switching with collections on both sides, a
   backtrace ending at the goroutine, 10,000 stacks at once. Done.
2. Goroutine-local state: move `panic.rs`, `lines.rs`, `runtime_pprof`
   and `crypto/internal/fips140` thread-locals onto the goroutine
   (`sched::Local`). Done.
3. The scheduler: workers, run queue, `wait_on` switching, the monitor,
   `time.Sleep` on the monitor's heap. Done. A program can now hold
   50,000 goroutines waiting at once; 200 workers fed one at a time
   took 0.24 s on threads and take 0.08 s, and 20,000 ping-pong round
   trips 0.25 s and 0.10 s (debug builds).
4. Timers on a heap; `time.Sleep` waiting on it. Done: the monitor
   keeps one heap of wake-ups and timer firings on the runtime's clock,
   and calls a timer's function (sending on its channel, or starting
   an `AfterFunc` goroutine) itself. 40,000 armed timers no longer
   need 40,000 threads.
   A goroutine woken by the running goroutine runs next on the same
   worker, as gc's `runnext` does: in a ping-pong over channels the
   goroutine that woke it waits right after, and the handoff stays on
   one thread. The monitor, which looks every millisecond while any
   worker is busy, moves it to the run queue if the waker keeps
   running. 20,000 round trips on two workers took 0.4 to 0.6 s
   without it and take 0.07 s.
5. Exact deadlock reports with each goroutine's wait.
6. `iter.Pull`'s coroutines on the same switch. A coroutine
   (`sched::Coro`, gc's `runtime.coro`) is a goroutine that runs only
   when the goroutine holding it hands over its worker, with
   `coroswitch`, and that hands the worker back the same way: the
   worker switches stacks and runs the other side at once, with no run
   queue between. The two sides count as one goroutine in the deadlock
   check, since one always waits for the other, and a switch between
   them leaves the worker held for the monitor, as gc's time slice
   stays with the pair. When the coroutine's function returns it hands
   back for good, and the side it returns to frees its stack. Go code
   outside the workers, a finalizer's, switches from its thread's own
   stack, and the coroutine runs on that thread until it hands back.
   `iter.Pull` follows iter.go's Pull on top: thirty thousand sequences
   pulled and left running hold no threads, and take 0.46 s in a debug
   build where threads did not finish in 30 s.

7. Channels with locks of their own. Every channel used to share the
   scheduler's lock, and a change to a channel woke every goroutine
   waiting on it to look again: a send to a pool of 32 workers woke all
   32, and two workers fought over the one lock at every operation.
   Each channel now has a lock, and queues of parked receivers and
   senders, first to wait first, as gc's hchan has. A send hands its
   value to the first parked receiver and wakes it alone; a receive
   takes a parked sender's value; close wakes them all. A select takes
   its channels' locks in the order of their addresses, parks a case
   in each channel's queue, and the first goroutine to complete one of
   them chooses it for the select, as gc's selectgo does. 200,000 jobs
   through a pool of 32 workers took 1.6 s on one worker and 5.1 s on
   two, and take 54 ms and 200 ms (gc: 57 ms and 88 ms); a pipeline of
   five channels, 1.9 s on two workers, takes 0.28 s (gc: 74 ms).
   A buffered channel's values sit in slots allocated when it is made,
   and a slot is cleared when its value is received, as gc clears it:
   the collector scans the slots and would keep the value alive.
8. The sync primitives off the scheduler's lock. Mutex, RWMutex,
   WaitGroup and Cond waited on the scheduler's lock, which every
   switch of every worker takes. They now wait in gc's semaphore table
   (`rt/src/sema.rs`): 251 buckets, each with its own lock and queue,
   chosen by the address waited on. sync.Mutex follows gc's algorithm
   (internal/sync/mutex.go): a waiter spins while the holder likely runs
   on another worker (gc's canSpin), Unlock wakes one waiter and no
   other until it has tried again, and a waiter that has waited a
   millisecond puts the mutex in starvation mode, where Unlock hands it
   to the longest waiter. A million Lock/Unlock pairs shared by four
   goroutines on two workers took 0.25 to 0.31 s, and take 45 ms (gc:
   85 ms). RWMutex follows gc's too (sync/rwmutex.go): readers count
   themselves with one atomic add, and a writer turns new ones away and
   waits for those in on a semaphore; a million mostly-read locks shared
   by four goroutines took 35 ms on one worker and 0.09 to 0.35 s on two,
   and take 16 ms and 36 to 100 ms (gc: 20 ms and 24 to 47 ms). A worker runs the goroutine woken to run next on it
   without taking the scheduler's lock: the five-channel pipeline on two
   workers took 0.22 to 0.33 s and takes 0.21 to 0.29 s.

Each step ends with every fixture passing and self-hosting identical.
