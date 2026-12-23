
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::func::Func;
use crate::iface::Iface;
use crate::sched::{self, Guards, Parked};
use crate::string::GoString;

const START: i64 = 946_684_800_000_000_000;

const FIRST_ID: u32 = 1;
static NEXT_ID: AtomicU32 = AtomicU32::new(FIRST_ID);

pub struct Bubble {
    pub(crate) id: u32,
    now: AtomicI64,
    state: Mutex<State>,
}

struct State {
    total: isize,
    running: isize,
    active: isize,
    done: bool,
    root: Option<Parked>,
    waiter: Option<Parked>,
    due: BTreeMap<(i64, u64, u64), Due>,
    added: u64,
}

enum Due {
    Sleeper(Parked),
    Timer(usize, u64),
}

impl State {
    fn blocked(&mut self, now: i64) -> Option<Parked> {
        if self.running > 0 || self.active > 0 {
            return None;
        }
        let overdue = self.next().is_some_and(|when| when <= now);
        let who = match &self.waiter {
            Some(w) if !overdue => w,
            _ => self.root.as_ref()?,
        };
        self.active += 1;
        Some(who.clone_ref())
    }

    fn next(&self) -> Option<i64> {
        self.due.first_key_value().map(|(&(when, ..), _)| when)
    }

    fn add(&mut self, when: i64, due: Due) {
        self.added += 1;
        self.due.insert((when, crate::native::rand64(), self.added), due);
    }
}

impl Bubble {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn now(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }

    fn change(&self, f: impl FnOnce(&mut State)) {
        let who = {
            let mut st = self.state();
            f(&mut st);
            st.blocked(self.now())
        };
        if let Some(who) = who {
            sched::unpark(who);
        }
    }

    pub(crate) fn started(&self) {
        let mut st = self.state();
        st.total += 1;
        st.running += 1;
    }

    pub(crate) fn finished(&self) {
        self.change(|st| {
            st.total -= 1;
            st.running -= 1;
        });
    }

    pub(crate) fn coroutines(&self, d: isize) {
        self.state().total += d;
    }

    pub(crate) fn blocking(&self) {
        let mut st = self.state();
        st.running -= 1;
        st.active += 1;
    }

    pub(crate) fn left(&self) {
        self.release();
    }

    pub(crate) fn woken(&self) {
        self.state().running += 1;
    }

    pub(crate) fn acquire(&self) {
        self.state().active += 1;
    }

    pub(crate) fn release(&self) {
        self.change(|st| st.active -= 1);
    }

    pub(crate) fn sleep(&self, ns: i64) {
        self.state().add(self.now().saturating_add(ns), Due::Sleeper(sched::parker()));
        sched::park_idle(Guards::None);
    }

    pub(crate) fn add_timer(&self, when: i64, key: usize, gen: u64) {
        self.state().add(when, Due::Timer(key, gen));
    }

    fn run_due(&self) {
        loop {
            let due = {
                let mut st = self.state();
                match st.due.first_entry() {
                    Some(e) if e.key().0 <= self.now() => e.remove(),
                    _ => return,
                }
            };
            match due {
                Due::Sleeper(who) => sched::unpark(who),
                Due::Timer(key, gen) => crate::native::time::fire(key, gen),
            }
        }
    }
}

#[inline]
pub(crate) fn any() -> bool {
    NEXT_ID.load(Ordering::Relaxed) != FIRST_ID
}

#[inline]
pub(crate) fn current() -> Option<&'static Bubble> {
    if any() {
        sched::local().bubble.get()
    } else {
        None
    }
}

#[inline]
pub(crate) fn current_id() -> u32 {
    current().map_or(0, |b| b.id)
}

fn go_panic(msg: &'static str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::lit(msg)))
}

pub(crate) fn run(f: Func<dyn Fn() + Send + Sync>) {
    let own = &sched::local().bubble;
    if own.get().is_some() {
        go_panic("synctest.Run called from within a synctest bubble")
    }
    let state = State { total: 1, running: 1, active: 1, done: false, root: None, waiter: None, due: BTreeMap::new(), added: 0 };
    let b: &'static Bubble = Box::leak(Box::new(Bubble { id: NEXT_ID.fetch_add(1, Ordering::Relaxed), now: AtomicI64::new(START), state: Mutex::new(state) }));
    own.set(Some(b));
    struct Done(&'static Bubble);
    impl Drop for Done {
        fn drop(&mut self) {
            self.0.state().done = true;
        }
    }
    sched::spawn(move || {
        let _done = Done(b);
        f.get()()
    });
    let (left, done) = loop {
        b.run_due();
        {
            let mut st = b.state();
            st.root = Some(sched::parker());
            st.active -= 1;
        }
        sched::park_idle(Guards::None);
        let mut st = b.state();
        match st.next() {
            Some(next) if !st.done => b.now.store(next.max(b.now()), Ordering::SeqCst),
            _ => {
                st.root = None;
                break (st.total, st.done);
            }
        }
    };
    own.set(None);
    if left != 1 {
        crate::panic::bubble_deadlock(if done { "deadlock: main bubble goroutine has exited but blocked goroutines remain" } else { "deadlock: all goroutines in bubble are blocked" })
    }
}

pub(crate) fn wait() {
    let Some(b) = current() else { go_panic("goroutine is not in a bubble") };
    {
        let mut st = b.state();
        if st.waiter.is_some() {
            drop(st);
            go_panic("wait already in progress")
        }
        st.waiter = Some(sched::parker());
    }
    sched::park_idle(Guards::None);
    let mut st = b.state();
    st.active -= 1;
    st.waiter = None;
}

pub(crate) fn within(b: &'static Bubble, f: Func<dyn Fn() + Send + Sync>) {
    let own = &sched::local().bubble;
    if own.get().is_some() {
        go_panic("goroutine is already bubbled")
    }
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            sched::local().bubble.set(None);
        }
    }
    own.set(Some(b));
    let _leave = Leave;
    f.get()()
}
