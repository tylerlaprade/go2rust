//! Channels and select. Each channel has a lock of its own. A goroutine
//! that waits on a channel parks in the channel's queue of senders or
//! receivers, and the goroutine that completes its operation hands it
//! the value and wakes it, as gc's channels do (chan.go, select.go): a
//! send wakes one receiver, the first to wait.

use std::cell::{Cell, UnsafeCell};
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::native::time::TimerChannel;

use crate::mem::Gc;

use crate::mem::Zero;
use crate::panic::plain_runtime_error;
use crate::sched::{self, Guards, Parked};

struct State<T> {
    buf: Ring<T>,
    closed: bool,
    bubble: u32,
    /// The receivers and senders parked on the channel, first to wait
    /// first: a sender only when no receiver waits and the buffer, if
    /// any, is full; a receiver only when no sender waits and the buffer
    /// is empty.
    recvq: WaitQ<T>,
    sendq: WaitQ<T>,
}

/// A buffered channel's values, oldest first, in slots allocated when
/// the channel is made, as gc's are. The slot a value leaves is cleared,
/// as gc clears it: the collector scans the slots, and would keep a
/// received value alive from its old one.
struct Ring<T> {
    slots: Box<[MaybeUninit<T>]>,
    head: usize,
    len: usize,
}

impl<T> Ring<T> {
    fn new(cap: usize) -> Ring<T> {
        Ring { slots: Box::new_uninit_slice(cap), head: 0, len: 0 }
    }

    fn len(&self) -> usize {
        self.len
    }

    /// Puts v behind the rest, in a free slot.
    fn push(&mut self, v: T) {
        let mut i = self.head + self.len;
        if i >= self.slots.len() {
            i -= self.slots.len();
        }
        self.slots[i].write(v);
        self.len += 1;
    }

    /// Takes the oldest value out.
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let slot = &mut self.slots[self.head];
        // SAFETY: the len slots from head hold values.
        let v = unsafe { slot.assume_init_read() };
        *slot = MaybeUninit::zeroed();
        self.head += 1;
        if self.head == self.slots.len() {
            self.head = 0;
        }
        self.len -= 1;
        Some(v)
    }
}

impl<T> Drop for Ring<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

/// A goroutine parked on a channel, gc's sudog. It lives in the frame of
/// the operation that waits, or in its select case, until it is off the
/// channel's queue.
pub struct Sudog<T> {
    who: Parked,
    /// A send's value; a receive's, once a sender hands it over.
    elem: UnsafeCell<Option<T>>,
    /// Whether a send or receive completed it, rather than close.
    success: AtomicBool,
    /// The select it is a case of, and the case's index.
    sel: Option<(*const SelectWait, usize)>,
    /// Its neighbors in the channel's queue, and whether it is in it:
    /// changed under the channel's lock.
    prev: Cell<*const Sudog<T>>,
    next: Cell<*const Sudog<T>>,
    queued: Cell<bool>,
}

/// A channel's parked senders or receivers, first to wait first: a list
/// through their sudogs, as gc's waitq, so that a select's case leaves
/// the queue of a channel it did not choose at once, however long.
struct WaitQ<T> {
    first: *const Sudog<T>,
    last: *const Sudog<T>,
}

impl<T> WaitQ<T> {
    fn new() -> WaitQ<T> {
        WaitQ { first: std::ptr::null(), last: std::ptr::null() }
    }

    /// Puts `sg` at the back.
    ///
    /// # Safety
    ///
    /// The channel's lock is held, and `sg` stays where it is until it is
    /// off the queue.
    unsafe fn push_back(&mut self, sg: *const Sudog<T>) {
        let s = &*sg;
        s.prev.set(self.last);
        s.next.set(std::ptr::null());
        s.queued.set(true);
        if self.last.is_null() {
            self.first = sg;
        } else {
            (*self.last).next.set(sg);
        }
        self.last = sg;
    }

    /// Takes `sg` out, if it is in the queue.
    ///
    /// # Safety
    ///
    /// As push_back.
    unsafe fn remove(&mut self, sg: *const Sudog<T>) {
        let s = &*sg;
        if !s.queued.replace(false) {
            return;
        }
        let (prev, next) = (s.prev.get(), s.next.get());
        if prev.is_null() {
            self.first = next;
        } else {
            (*prev).next.set(next);
        }
        if next.is_null() {
            self.last = prev;
        } else {
            (*next).prev.set(prev);
        }
    }

    /// Takes the first out.
    ///
    /// # Safety
    ///
    /// As push_back.
    unsafe fn pop_front(&mut self) -> Option<*const Sudog<T>> {
        let sg = self.first;
        if sg.is_null() {
            return None;
        }
        self.remove(sg);
        Some(sg)
    }
}

/// What a select's parked cases share: whether one has been chosen, and
/// which.
pub struct SelectWait {
    done: AtomicBool,
    fired: AtomicUsize,
}

impl<T> Sudog<T> {
    fn new(elem: Option<T>, sel: Option<(*const SelectWait, usize)>) -> Sudog<T> {
        Sudog { who: sched::parker(), elem: UnsafeCell::new(elem), success: AtomicBool::new(false), sel, prev: Cell::new(std::ptr::null()), next: Cell::new(std::ptr::null()), queued: Cell::new(false) }
    }
}

/// Takes the first waiter off a queue that is not a case of a select
/// another of whose cases was chosen, and chooses its case.
///
/// # Safety
///
/// The channel's lock is held; the queue's sudogs are alive.
unsafe fn dequeue<'a, T>(q: &mut WaitQ<T>) -> Option<&'a Sudog<T>> {
    while let Some(p) = q.pop_front() {
        let sg = &*p;
        if let Some((sel, i)) = sg.sel {
            let sel = &*sel;
            if sel.done.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
                continue;
            }
            sel.fired.store(i, Ordering::Release);
        }
        return Some(sg);
    }
    None
}

/// Completes a parked sudog: wakes its goroutine, which reads what was
/// handed over. Called after the channel's lock is released, with what
/// the caller took from the sudog under it.
fn wake(who: Parked) {
    sched::unpark(who);
}

/// A channel's object. Its first word is its element type's operations
/// on it, which reflect's hooks call whatever the element type, as gc's
/// hchan knows its element type.
#[repr(C)]
pub struct ChanImpl<T> {
    ops: &'static ChanOps,
    cap: usize,
    timer: OnceLock<Gc<TimerChannel>>,
    lock: Mutex<()>,
    st: UnsafeCell<State<T>>,
}

impl<T> ChanImpl<T> {
    /// Takes the channel's lock. The guard lives as long as the caller
    /// keeps the channel, which keeps its object.
    fn lock(&self) -> MutexGuard<'static, ()> {
        let g = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: the object outlives the guard: whoever holds the guard
        // holds the channel.
        unsafe { std::mem::transmute::<MutexGuard<'_, ()>, MutexGuard<'static, ()>>(g) }
    }

    fn check_bubble(&self, g: &MutexGuard<'static, ()>, op: &str) {
        let bubble = self.st(g).bubble;
        if bubble != 0 && bubble != crate::bubble::current_id() {
            wrong_bubble(op)
        }
    }

    fn park(&self, g: MutexGuard<'static, ()>) {
        if self.st(&g).bubble == 0 {
            sched::park(Guards::One(g))
        } else {
            sched::park_idle(Guards::One(g))
        }
    }

    /// The state, under the lock.
    #[allow(clippy::mut_from_ref)]
    fn st(&self, _g: &MutexGuard<'static, ()>) -> &mut State<T> {
        // SAFETY: the lock is held.
        unsafe { &mut *self.st.get() }
    }
}

#[cold]
fn wrong_bubble(op: &str) -> ! {
    crate::native::fatal(&crate::string::GoString::from_str(&format!("{op} synctest channel from outside bubble")))
}

/// A channel's operations on its object, with values passed by address:
/// its length and capacity; a send of the value at an address, and a
/// receive into one (when not null), each waiting or not; close; and
/// the cases of a select.
pub struct ChanOps {
    pub(crate) set_timer: unsafe fn(*const u8, Gc<TimerChannel>),
    pub(crate) drain_timer: unsafe fn(*const u8) -> bool,
    pub len: unsafe fn(*const u8) -> usize,
    pub cap: unsafe fn(*const u8) -> usize,
    /// Whether the value was sent; a send that waits always is.
    pub send: unsafe fn(*const u8, *const u8, bool) -> bool,
    /// Whether a value was taken, and whether it was a sent value rather
    /// than the zero value of a closed channel.
    pub recv: unsafe fn(*const u8, *mut u8, bool) -> (bool, bool),
    pub close: unsafe fn(*const u8),
    pub send_case: unsafe fn(*const u8, *const u8) -> Box<dyn SelectCase>,
    pub recv_case: unsafe fn(*const u8) -> Box<dyn RecvInto>,
}

/// A receive case of a select whose value goes to an address.
pub trait RecvInto: SelectCase {
    /// Stores the value received, if the case was chosen.
    ///
    /// # Safety
    ///
    /// `out` is null or holds a value of the channel's element type.
    unsafe fn store(&mut self, out: *mut u8);
}

impl<T: Clone + Zero + Send + 'static> RecvInto for RecvCase<T> {
    unsafe fn store(&mut self, out: *mut u8) {
        if let (Some(v), false) = (self.v.take(), out.is_null()) {
            *(out as *mut T) = v;
        }
    }
}

/// The channel whose object is at `p`.
unsafe fn chan_at<T>(p: *const u8) -> Chan<T> {
    Chan { c: (!p.is_null()).then(|| Gc::from_raw(p as *mut ChanImpl<T>)) }
}

impl<T: Clone + Zero + Send + 'static> ChanImpl<T> {
    const OPS: ChanOps = ChanOps {
        set_timer: |p, timer| unsafe {
            let c = &*p.cast::<ChanImpl<T>>();
            assert!(c.timer.set(timer).is_ok());
        },
        drain_timer: |p| unsafe {
            let c = &*p.cast::<ChanImpl<T>>();
            let g = c.lock();
            c.st(&g).buf.pop().is_some()
        },
        len: |p| unsafe { chan_at::<T>(p).len() as usize },
        cap: |p| unsafe { chan_at::<T>(p).cap() as usize },
        send: |p, v, nb| unsafe {
            let ch = chan_at::<T>(p);
            let v = (*(v as *const T)).clone();
            if nb {
                let mut c = SendCase::new(ch, v);
                select(&mut [&mut c], false).0 == 0
            } else {
                ch.send(v);
                true
            }
        },
        recv: |p, out, nb| unsafe {
            let ch = chan_at::<T>(p);
            let (v, ok) = if nb {
                let mut c = RecvCase::new(ch);
                let (i, ok) = select(&mut [&mut c], false);
                if i != 0 {
                    return (false, false);
                }
                (c.v.take().unwrap_or_else(T::zero), ok)
            } else {
                ch.recv2()
            };
            if !out.is_null() {
                *(out as *mut T) = v;
            }
            (true, ok)
        },
        close: |p| unsafe { chan_at::<T>(p).close() },
        send_case: |p, v| unsafe { Box::new(SendCase::new(chan_at::<T>(p), (*(v as *const T)).clone())) },
        recv_case: |p| unsafe { Box::new(RecvCase::new(chan_at::<T>(p))) },
    };
}

/// The operations of the channel whose object is at `p`, not null.
///
/// # Safety
///
/// `p` is a channel's object.
pub unsafe fn ops_of_object(p: *const u8) -> &'static ChanOps {
    *(p as *const &'static ChanOps)
}

/// The number of elements queued in the channel whose object is at
/// `p`; 0 for nil.
pub fn len_of_object(p: *const u8) -> isize {
    if p.is_null() {
        return 0;
    }
    // SAFETY: a channel's object starts with its operations.
    unsafe { (ops_of_object(p).len)(p) as isize }
}

// The state is only touched while holding the channel's lock.
unsafe impl<T> Sync for ChanImpl<T> {}
unsafe impl<T> Send for ChanImpl<T> {}

/// `chan T`, or with a direction `D`, `<-chan T` (RecvChan) or `chan<- T`
/// (SendChan): a type of its own, as Go's are, for the same channel. The
/// zero value is the nil channel: a null first word.
#[repr(transparent)]
pub struct Chan<T, const D: u8 = BOTH> {
    c: Option<Gc<ChanImpl<T>>>,
}

/// The directions, as reflect.ChanDir numbers them.
pub const RECV: u8 = 1;
pub const SEND: u8 = 2;
pub const BOTH: u8 = 3;

/// `<-chan T`.
pub type RecvChan<T> = Chan<T, RECV>;
/// `chan<- T`.
pub type SendChan<T> = Chan<T, SEND>;

unsafe impl<T, const D: u8> Send for Chan<T, D> {}
unsafe impl<T, const D: u8> Sync for Chan<T, D> {}

impl<T, const D: u8> Chan<T, D> {
    pub fn nil() -> Self {
        Self::zero()
    }

    /// Whether the channel is nil.
    pub fn is_nil(&self) -> bool {
        self.c.is_none()
    }

    /// The channel's address, for print and %p; 0 for nil.
    pub fn addr(&self) -> usize {
        self.c.as_ref().map(|a| Gc::as_ptr(a) as usize).unwrap_or(0)
    }

    /// The same channel as `<-chan T`.
    pub fn recv_only(self) -> RecvChan<T> {
        Chan { c: self.c }
    }

    /// The same channel as `chan<- T`.
    pub fn send_only(self) -> SendChan<T> {
        Chan { c: self.c }
    }

    /// The same channel without its direction, for select's cases.
    pub(crate) fn both(&self) -> Chan<T> {
        Chan { c: self.c.clone() }
    }
}

impl<T, const D: u8> Clone for Chan<T, D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T, const D: u8> Copy for Chan<T, D> {}

impl<T, const D: u8> Zero for Chan<T, D> {
    fn zero() -> Self {
        Chan { c: None }
    }
}

impl<T, const D: u8> Default for Chan<T, D> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<T, const D: u8> PartialEq for Chan<T, D> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        match (&self.c, &o.c) {
            (None, None) => true,
            (Some(a), Some(b)) => Gc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<T, const D: u8> crate::iface::GoHash for Chan<T, D> {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.c.as_ref().map(|a| Gc::as_ptr(a) as usize).unwrap_or(0))
    }
}

fn rand_index(n: usize) -> usize {
    static SEED: AtomicU64 = AtomicU64::new(0x9E3779B97F4A7C15);
    let mut x = SEED.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    SEED.store(x, Ordering::Relaxed);
    (x % n as u64) as usize
}

impl<T: Clone + Zero + Send + 'static> Chan<T> {
    /// `make(chan T, n)`.
    pub fn make(n: isize) -> Self {
        // As makechan: a buffer larger than the heap can hold panics too
        // (maxAlloc is 1<<48 on amd64).
        let bytes = (n.max(0) as u128) * (std::mem::size_of::<T>() as u128);
        if n < 0 || bytes > 1u128 << 48 {
            plain_runtime_error("makechan: size out of range")
        }
        let st = State { buf: Ring::new(n as usize), closed: false, bubble: crate::bubble::current_id(), recvq: WaitQ::new(), sendq: WaitQ::new() };
        Chan { c: Some(Gc::new(ChanImpl { ops: &ChanImpl::<T>::OPS, cap: n as usize, timer: OnceLock::new(), lock: Mutex::new(()), st: UnsafeCell::new(st) })) }
    }
}

/// What a case could do at once, under its channel's lock.
pub enum Now {
    NotReady,
    /// Done: for a receive, whether it got a sent value; the goroutine
    /// to wake, if it completed a parked one.
    Done(bool, Option<Parked>),
    /// A send on a closed channel, which panics.
    Closed,
}

impl<T: Clone + Zero + Send + 'static, const D: u8> Chan<T, D> {
    fn obj(&self) -> Option<&ChanImpl<T>> {
        self.c.as_deref()
    }

    fn run_timer(&self) {
        if let Some(timer) = self.obj().and_then(|c| c.timer.get()) {
            timer.before_receive();
        }
    }

    pub fn len(&self) -> isize {
        let Some(c) = self.obj().filter(|c| c.timer.get().is_none()) else { return 0 };
        let g = c.lock();
        c.st(&g).buf.len() as isize
    }

    pub fn cap(&self) -> isize {
        self.obj().filter(|c| c.timer.get().is_none()).map_or(0, |c| c.cap as isize)
    }

    /// A send, if it can be done now, under the lock: to a parked
    /// receiver, or into the buffer.
    fn send_now(c: &ChanImpl<T>, g: &MutexGuard<'static, ()>, v: &mut Option<T>) -> Now {
        let s = c.st(g);
        if s.closed {
            return Now::Closed;
        }
        // SAFETY: the lock is held, and a queued sudog is alive.
        if let Some(sg) = unsafe { dequeue(&mut s.recvq) } {
            // SAFETY: the receiver is parked; only the lock holder writes it.
            unsafe { *sg.elem.get() = v.take() };
            sg.success.store(true, Ordering::Release);
            return Now::Done(false, Some(sg.who.clone_ref()));
        }
        if s.buf.len() < c.cap {
            s.buf.push(v.take().unwrap());
            return Now::Done(false, None);
        }
        Now::NotReady
    }

    /// A receive, if it can be done now, under the lock: from a parked
    /// sender, from the buffer, or the zero value of a closed channel.
    fn recv_now(c: &ChanImpl<T>, g: &MutexGuard<'static, ()>, out: &mut Option<T>) -> Now {
        let s = c.st(g);
        // SAFETY: as send_now.
        if let Some(sg) = unsafe { dequeue(&mut s.sendq) } {
            // SAFETY: the sender is parked; only the lock holder takes its value.
            let sent = unsafe { (*sg.elem.get()).take() };
            *out = if c.cap == 0 {
                sent
            } else {
                // A full buffer: the oldest value comes out, and the
                // sender's goes in behind the rest.
                let v = s.buf.pop();
                s.buf.push(sent.unwrap());
                v
            };
            sg.success.store(true, Ordering::Release);
            return Now::Done(true, Some(sg.who.clone_ref()));
        }
        if let Some(v) = s.buf.pop() {
            *out = Some(v);
            return Now::Done(true, None);
        }
        if s.closed {
            *out = Some(T::zero());
            return Now::Done(false, None);
        }
        Now::NotReady
    }

    /// `ch <- v`.
    pub fn send(&self, v: T) {
        let Some(c) = self.obj() else { crate::sema::wait_forever() };
        if !Self::sent(c, v) {
            plain_runtime_error("send on closed channel")
        }
    }

    #[inline]
    fn sent(c: &ChanImpl<T>, v: T) -> bool {
        let g = c.lock();
        c.check_bubble(&g, "send on");
        let mut v = Some(v);
        match Self::send_now(c, &g, &mut v) {
            Now::Done(_, who) => {
                drop(g);
                if let Some(who) = who {
                    wake(who);
                }
                return true;
            }
            Now::Closed => return false,
            Now::NotReady => {}
        }
        let sg = Sudog::new(v, None);
        // SAFETY: the lock is held, and sg stays in this frame until a
        // receiver or close takes it off the queue and wakes it.
        unsafe { c.st(&g).sendq.push_back(&sg) };
        c.park(g);
        sg.success.load(Ordering::Acquire)
    }

    /// `v, ok := <-ch`.
    pub fn recv2(&self) -> (T, bool) {
        self.run_timer();
        let Some(c) = self.obj() else { crate::sema::wait_forever() };
        let g = c.lock();
        c.check_bubble(&g, "receive on");
        let mut out = None;
        if let Now::Done(ok, who) = Self::recv_now(c, &g, &mut out) {
            drop(g);
            if let Some(who) = who {
                wake(who);
            }
            return (out.unwrap_or_else(T::zero), ok);
        }
        let sg = Sudog::new(None, None);
        // SAFETY: as send's.
        unsafe { c.st(&g).recvq.push_back(&sg) };
        c.park(g);
        if sg.success.load(Ordering::Acquire) {
            // SAFETY: the sender that woke it handed the value over.
            (unsafe { (*sg.elem.get()).take() }.unwrap_or_else(T::zero), true)
        } else {
            (T::zero(), false)
        }
    }

    /// `close(ch)`: the parked receivers get the zero value, and the
    /// parked senders panic.
    pub fn close(&self) {
        let Some(c) = self.obj() else { plain_runtime_error("close of nil channel") };
        if !Self::closed_now(c) {
            plain_runtime_error("close of closed channel")
        }
    }

    fn closed_now(c: &ChanImpl<T>) -> bool {
        let g = c.lock();
        c.check_bubble(&g, "close of");
        let s = c.st(&g);
        if s.closed {
            return false;
        }
        s.closed = true;
        let mut woken = Vec::new();
        // SAFETY: as send_now.
        unsafe {
            while let Some(sg) = dequeue(&mut s.recvq) {
                woken.push(sg.who.clone_ref());
            }
            while let Some(sg) = dequeue(&mut s.sendq) {
                woken.push(sg.who.clone_ref());
            }
        }
        drop(g);
        for who in woken {
            wake(who);
        }
        true
    }
}

/// One case of a select, on a channel that is not nil.
pub trait SelectCase {
    fn before_select(&self) {}
    /// The channel's lock, which orders the locks a select takes.
    fn lock_of(&self) -> Option<&'static Mutex<()>>;
    fn bubble(&self, g: &MutexGuard<'static, ()>) -> u32;
    /// Does the case's operation if it can be done now, under the lock.
    fn now(&mut self, g: &MutexGuard<'static, ()>) -> Now;
    /// Parks the case in its channel's queue, under the lock.
    fn enqueue(&mut self, g: &MutexGuard<'static, ()>, sel: &SelectWait, i: usize);
    /// Takes the case off its channel's queue, if it is still there,
    /// under the lock.
    fn dequeue_self(&mut self, g: &MutexGuard<'static, ()>);
    fn finish(&mut self) -> Option<bool>;
}

pub struct SendCase<T> {
    pub ch: Chan<T>,
    pub v: Option<T>,
    sg: Option<Sudog<T>>,
}

pub struct RecvCase<T> {
    pub ch: Chan<T>,
    pub v: Option<T>,
    sg: Option<Sudog<T>>,
}

impl<T> SendCase<T> {
    pub fn new(ch: Chan<T>, v: T) -> SendCase<T> {
        SendCase { ch, v: Some(v), sg: None }
    }
}

impl<T> RecvCase<T> {
    pub fn new(ch: Chan<T>) -> RecvCase<T> {
        RecvCase { ch, v: None, sg: None }
    }
}

/// The channel's lock, for a select's order of locks.
fn lock_ref<T>(ch: &Chan<T>) -> Option<&'static Mutex<()>> {
    // SAFETY: the select's case holds the channel while the reference is
    // used.
    ch.c.as_ref().map(|c| unsafe { &*(&c.lock as *const Mutex<()>) })
}

/// Takes a select case's sudog off its channel's queue, if it is there.
/// The channel's lock is held.
fn remove<T>(q: &mut WaitQ<T>, sg: &Option<Sudog<T>>) {
    if let Some(sg) = sg {
        // SAFETY: the lock is held, and the case keeps its sudog.
        unsafe { q.remove(sg) };
    }
}

impl<T: Clone + Zero + Send + 'static> SelectCase for SendCase<T> {
    fn lock_of(&self) -> Option<&'static Mutex<()>> {
        lock_ref(&self.ch)
    }
    fn bubble(&self, g: &MutexGuard<'static, ()>) -> u32 {
        self.ch.obj().unwrap().st(g).bubble
    }
    fn now(&mut self, g: &MutexGuard<'static, ()>) -> Now {
        Chan::<T>::send_now(self.ch.obj().unwrap(), g, &mut self.v)
    }
    fn enqueue(&mut self, g: &MutexGuard<'static, ()>, sel: &SelectWait, i: usize) {
        let sg = self.sg.insert(Sudog::new(self.v.take(), Some((sel as *const SelectWait, i))));
        let p = sg as *const Sudog<T>;
        // SAFETY: the lock is held, and the case keeps its sudog in place
        // until it is off the queue.
        unsafe { self.ch.obj().unwrap().st(g).sendq.push_back(p) };
    }
    fn dequeue_self(&mut self, g: &MutexGuard<'static, ()>) {
        remove(&mut self.ch.obj().unwrap().st(g).sendq, &self.sg);
    }
    fn finish(&mut self) -> Option<bool> {
        self.sg.as_ref().is_some_and(|sg| sg.success.load(Ordering::Acquire)).then_some(false)
    }
}

impl<T: Clone + Zero + Send + 'static> SelectCase for RecvCase<T> {
    fn before_select(&self) {
        self.ch.run_timer();
    }
    fn lock_of(&self) -> Option<&'static Mutex<()>> {
        lock_ref(&self.ch)
    }
    fn bubble(&self, g: &MutexGuard<'static, ()>) -> u32 {
        self.ch.obj().unwrap().st(g).bubble
    }
    fn now(&mut self, g: &MutexGuard<'static, ()>) -> Now {
        Chan::<T>::recv_now(self.ch.obj().unwrap(), g, &mut self.v)
    }
    fn enqueue(&mut self, g: &MutexGuard<'static, ()>, sel: &SelectWait, i: usize) {
        let sg = self.sg.insert(Sudog::new(None, Some((sel as *const SelectWait, i))));
        let p = sg as *const Sudog<T>;
        // SAFETY: as SendCase's.
        unsafe { self.ch.obj().unwrap().st(g).recvq.push_back(p) };
    }
    fn dequeue_self(&mut self, g: &MutexGuard<'static, ()>) {
        remove(&mut self.ch.obj().unwrap().st(g).recvq, &self.sg);
    }
    fn finish(&mut self) -> Option<bool> {
        let Some(sg) = &self.sg else { return Some(false) };
        Some(if sg.success.load(Ordering::Acquire) {
            // SAFETY: the sender that chose this case handed the value over.
            self.v = unsafe { (*sg.elem.get()).take() };
            true
        } else {
            self.v = Some(T::zero());
            false
        })
    }
}

/// Takes the locks of a select's channels, each once, in the order of
/// their addresses, so that two selects never wait for each other.
fn lock_all(locks: &[&'static Mutex<()>]) -> Vec<MutexGuard<'static, ()>> {
    locks.iter().map(|l| l.lock().unwrap_or_else(|e| e.into_inner())).collect()
}

/// The guard of the lock `l` among `locks`' guards.
fn guard_of<'a>(guards: &'a [MutexGuard<'static, ()>], locks: &[&'static Mutex<()>], l: &'static Mutex<()>) -> &'a MutexGuard<'static, ()> {
    let i = locks.iter().position(|x| std::ptr::eq(*x, l)).unwrap();
    &guards[i]
}

/// `select`: returns the index of the case chosen, -1 for default, and
/// for a receive whether it received a value. A case on a nil channel
/// is never chosen.
pub fn select(cases: &mut [&mut dyn SelectCase], blocking: bool) -> (isize, bool) {
    chosen(cases, blocking).unwrap_or_else(|| plain_runtime_error("send on closed channel"))
}

fn chosen(cases: &mut [&mut dyn SelectCase], blocking: bool) -> Option<(isize, bool)> {
    let mut locks: Vec<&'static Mutex<()>> = cases.iter().filter_map(|c| c.lock_of()).collect();
    locks.sort_by_key(|l| *l as *const Mutex<()> as usize);
    locks.dedup_by_key(|l| *l as *const Mutex<()> as usize);
    if locks.is_empty() {
        if blocking {
            crate::sema::wait_forever()
        }
        return Some((-1, false));
    }
    // The cases are looked at in a random order, as Go chooses among the
    // ready ones at random.
    let mut order: Vec<usize> = (0..cases.len()).filter(|&i| cases[i].lock_of().is_some()).collect();
    for k in (1..order.len()).rev() {
        order.swap(k, rand_index(k + 1));
    }
    for &i in &order {
        cases[i].before_select();
    }
    let guards = lock_all(&locks);
    let mut bubbled = 0;
    if crate::bubble::any() {
        for &i in &order {
            let bubble = cases[i].bubble(guard_of(&guards, &locks, cases[i].lock_of().unwrap()));
            if bubble != 0 && bubble != crate::bubble::current_id() {
                wrong_bubble("select on")
            }
            bubbled += usize::from(bubble != 0);
        }
    }
    for &i in &order {
        let l = cases[i].lock_of().unwrap();
        match cases[i].now(guard_of(&guards, &locks, l)) {
            Now::NotReady => {}
            Now::Done(ok, who) => {
                drop(guards);
                if let Some(who) = who {
                    wake(who);
                }
                return Some((i as isize, ok));
            }
            Now::Closed => return None,
        }
    }
    if !blocking {
        return Some((-1, false));
    }
    let sel = SelectWait { done: AtomicBool::new(false), fired: AtomicUsize::new(usize::MAX) };
    for &i in &order {
        let l = cases[i].lock_of().unwrap();
        cases[i].enqueue(guard_of(&guards, &locks, l), &sel, i);
    }
    if bubbled == order.len() {
        sched::park_idle(Guards::Many(guards));
    } else {
        sched::park(Guards::Many(guards));
    }
    // Chosen: the other cases come off their queues.
    let guards = lock_all(&locks);
    for &i in &order {
        let l = cases[i].lock_of().unwrap();
        cases[i].dequeue_self(guard_of(&guards, &locks, l));
    }
    drop(guards);
    let i = sel.fired.load(Ordering::Acquire);
    cases[i].finish().map(|ok| (i as isize, ok))
}
