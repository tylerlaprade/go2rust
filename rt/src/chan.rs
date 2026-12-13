//! Channels and select, under the runtime's one lock.

use std::cell::UnsafeCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::MutexGuard;

use crate::mem::Gc;

use crate::mem::Zero;
use crate::panic::plain_runtime_error;
use crate::sched::{self, World};

struct State<T> {
    buf: VecDeque<T>,
    closed: bool,
    /// Senders waiting, oldest first, each with its ticket: on an
    /// unbuffered channel for a receiver to take their value, on a
    /// buffered one for room in the buffer.
    sendq: VecDeque<(u64, T)>,
    /// Receivers blocked on the channel, which make a send in a select
    /// ready.
    recv_waiting: usize,
}

/// A channel's object. Its first word is its element type's operations
/// on it, which reflect's hooks call whatever the element type, as gc's
/// hchan knows its element type.
#[repr(C)]
pub struct ChanImpl<T> {
    ops: &'static ChanOps,
    cap: usize,
    st: UnsafeCell<State<T>>,
}

/// A channel's operations on its object, with values passed by address:
/// its length and capacity; a send of the value at an address, and a
/// receive into one (when not null), each waiting or not; close; and
/// the cases of a select.
pub struct ChanOps {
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
        len: queued::<T>,
        cap: |p| unsafe { (*(p as *const ChanImpl<T>)).cap },
        send: |p, v, nb| unsafe {
            let ch = chan_at::<T>(p);
            let v = (*(v as *const T)).clone();
            if nb {
                let mut c = SendCase { ch, v: Some(v) };
                select(&mut [&mut c], false).0 == 0
            } else {
                ch.send(v);
                true
            }
        },
        recv: |p, out, nb| unsafe {
            let ch = chan_at::<T>(p);
            let (v, ok) = if nb {
                let mut c = RecvCase { ch, v: None };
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
        send_case: |p, v| unsafe { Box::new(SendCase { ch: chan_at::<T>(p), v: Some((*(v as *const T)).clone()) }) },
        recv_case: |p| unsafe { Box::new(RecvCase { ch: chan_at::<T>(p), v: None }) },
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

/// The number of elements queued in a channel's object.
unsafe fn queued<T>(p: *const u8) -> usize {
    let _g = sched::lock();
    (*(*(p as *const ChanImpl<T>)).st.get()).buf.len()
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

// The state is only touched while holding the runtime's lock.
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

static TICKET: AtomicU64 = AtomicU64::new(1);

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
        Chan { c: Some(Gc::new(ChanImpl { ops: &ChanImpl::<T>::OPS, cap: n as usize, st: UnsafeCell::new(State { buf: VecDeque::new(), closed: false, sendq: VecDeque::new(), recv_waiting: 0 }) })) }
    }
}

impl<T: Clone + Zero + Send + 'static, const D: u8> Chan<T, D> {
    #[allow(clippy::mut_from_ref)]
    fn st(&self, _g: &MutexGuard<'static, World>) -> Option<&mut State<T>> {
        self.c.as_ref().map(|c| unsafe { &mut *c.st.get() })
    }

    fn cap_(&self) -> usize {
        self.c.as_ref().map(|c| c.cap).unwrap_or(0)
    }

    pub fn len(&self) -> isize {
        let g = sched::lock();
        self.st(&g).map(|s| s.buf.len() as isize).unwrap_or(0)
    }

    pub fn cap(&self) -> isize {
        self.cap_() as isize
    }

    /// `ch <- v`.
    pub fn send(&self, v: T) {
        let mut g = sched::lock();
        if self.c.is_none() {
            loop {
                g = sched::wait_on(g, 0);
            }
        }
        let cap = self.cap_();
        if self.st(&g).unwrap().closed {
            drop(g);
            plain_runtime_error("send on closed channel")
        }
        if cap > 0 {
            let s = self.st(&g).unwrap();
            if s.buf.len() < cap {
                s.buf.push_back(v);
                sched::notify_key(&mut g, self.addr());
                return;
            }
            // The buffer is full: the send waits in line, and a receive
            // moves the oldest waiting value into the buffer it frees.
        }
        let ticket = TICKET.fetch_add(1, Ordering::Relaxed);
        self.st(&g).unwrap().sendq.push_back((ticket, v));
        sched::notify_key(&mut g, self.addr());
        self.await_taken(g, ticket);
    }

    fn await_taken(&self, mut g: MutexGuard<'static, World>, ticket: u64) {
        loop {
            let s = self.st(&g).unwrap();
            if !s.sendq.iter().any(|(t, _)| *t == ticket) {
                return;
            }
            if s.closed {
                s.sendq.retain(|(t, _)| *t != ticket);
                drop(g);
                plain_runtime_error("send on closed channel")
            }
            g = sched::wait_on(g, self.addr());
        }
    }

    /// Takes a value if one is ready: Some((v, ok)).
    fn try_recv(&self, g: &mut MutexGuard<'static, World>) -> Option<(T, bool)> {
        let s = self.st(g)?;
        if let Some(v) = s.buf.pop_front() {
            if let Some((_, w)) = s.sendq.pop_front() {
                s.buf.push_back(w);
            }
            sched::notify_key(g, self.addr());
            return Some((v, true));
        }
        if let Some((_, v)) = s.sendq.pop_front() {
            sched::notify_key(g, self.addr());
            return Some((v, true));
        }
        if s.closed {
            return Some((T::zero(), false));
        }
        None
    }

    /// `v, ok := <-ch`.
    pub fn recv2(&self) -> (T, bool) {
        let mut g = sched::lock();
        if let Some(r) = self.try_recv(&mut g) {
            return r;
        }
        // A waiting receiver makes a select's send on the channel ready:
        // that select must look again. Once, so that two receivers
        // waiting on different channels do not wake each other forever.
        if let Some(s) = self.st(&g) {
            s.recv_waiting += 1;
            sched::notify_key(&mut g, self.addr());
        }
        loop {
            g = sched::wait_on(g, self.addr());
            if let Some(r) = self.try_recv(&mut g) {
                if let Some(s) = self.st(&g) {
                    s.recv_waiting -= 1;
                }
                return r;
            }
        }
    }

    /// `close(ch)`.
    pub fn close(&self) {
        let mut g = sched::lock();
        let Some(s) = self.st(&g) else {
            drop(g);
            plain_runtime_error("close of nil channel")
        };
        if s.closed {
            drop(g);
            plain_runtime_error("close of closed channel")
        }
        s.closed = true;
        sched::notify_key(&mut g, self.addr());
    }
}

/// One case of a select.
pub trait SelectCase {
    fn ready(&self, g: &MutexGuard<'static, World>) -> bool;
    /// Does the case's operation; returns for a receive whether a value
    /// was received. May wait, for an unbuffered send.
    fn commit(&mut self, g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool);
    fn waiting(&self, g: &MutexGuard<'static, World>, d: isize);
    /// The address its channel's waiters wait on.
    fn key(&self) -> usize;
}

pub struct SendCase<T> {
    pub ch: Chan<T>,
    pub v: Option<T>,
}

pub struct RecvCase<T> {
    pub ch: Chan<T>,
    pub v: Option<T>,
}

impl<T: Clone + Zero + Send + 'static> SelectCase for SendCase<T> {
    fn ready(&self, g: &MutexGuard<'static, World>) -> bool {
        let Some(s) = self.ch.st(g) else { return false };
        if s.closed {
            return true;
        }
        let cap = self.ch.cap_();
        if cap > 0 {
            s.buf.len() < cap
        } else {
            s.recv_waiting > s.sendq.len()
        }
    }
    fn commit(&mut self, mut g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool) {
        let s = self.ch.st(&g).unwrap();
        if s.closed {
            drop(g);
            plain_runtime_error("send on closed channel")
        }
        let v = self.v.take().unwrap();
        if self.ch.cap_() > 0 {
            s.buf.push_back(v);
            sched::notify_key(&mut g, self.ch.addr());
            return (g, false);
        }
        let ticket = TICKET.fetch_add(1, Ordering::Relaxed);
        s.sendq.push_back((ticket, v));
        sched::notify_key(&mut g, self.ch.addr());
        self.ch.await_taken(g, ticket);
        (sched::lock(), false)
    }
    fn waiting(&self, _g: &MutexGuard<'static, World>, _d: isize) {}
    fn key(&self) -> usize {
        self.ch.addr()
    }
}

impl<T: Clone + Zero + Send + 'static> SelectCase for RecvCase<T> {
    fn ready(&self, g: &MutexGuard<'static, World>) -> bool {
        let Some(s) = self.ch.st(g) else { return false };
        !s.buf.is_empty() || !s.sendq.is_empty() || s.closed
    }
    fn commit(&mut self, mut g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool) {
        let (v, ok) = self.ch.try_recv(&mut g).unwrap();
        self.v = Some(v);
        (g, ok)
    }
    fn waiting(&self, g: &MutexGuard<'static, World>, d: isize) {
        if let Some(s) = self.ch.st(g) {
            s.recv_waiting = (s.recv_waiting as isize + d) as usize;
        }
    }
    fn key(&self) -> usize {
        self.ch.addr()
    }
}

/// `select`: returns the index of the case chosen, -1 for default, and
/// for a receive whether it received a value.
pub fn select(cases: &mut [&mut dyn SelectCase], blocking: bool) -> (isize, bool) {
    let mut g = sched::lock();
    let mut registered = false;
    loop {
        let ready: Vec<usize> = (0..cases.len()).filter(|&i| cases[i].ready(&g)).collect();
        if !ready.is_empty() {
            if registered {
                for c in cases.iter() {
                    c.waiting(&g, -1);
                }
            }
            let i = ready[rand_index(ready.len())];
            let (g2, ok) = cases[i].commit(g);
            drop(g2);
            return (i as isize, ok);
        }
        if !blocking {
            return (-1, false);
        }
        if !registered {
            // Its receives, waiting, make selects' sends on those
            // channels ready: they look again, once per select.
            for c in cases.iter() {
                c.waiting(&g, 1);
            }
            registered = true;
            for c in cases.iter() {
                sched::notify_key(&mut g, c.key());
            }
        }
        let keys: Vec<usize> = cases.iter().map(|c| c.key()).collect();
        g = sched::wait_on_any(g, &keys);
    }
}
