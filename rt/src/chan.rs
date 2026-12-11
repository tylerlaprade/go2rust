//! Channels and select, under the runtime's one lock.

use std::cell::UnsafeCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, MutexGuard};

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

pub struct ChanImpl<T> {
    cap: usize,
    st: UnsafeCell<State<T>>,
}

// The state is only touched while holding the runtime's lock.
unsafe impl<T> Sync for ChanImpl<T> {}
unsafe impl<T> Send for ChanImpl<T> {}

/// `chan T`. The zero value is the nil channel: a null first word.
#[repr(transparent)]
pub struct Chan<T> {
    c: Option<Arc<ChanImpl<T>>>,
}

unsafe impl<T> Send for Chan<T> {}
unsafe impl<T> Sync for Chan<T> {}

impl<T> Chan<T> {
    /// Whether the channel is nil.
    pub fn is_nil(&self) -> bool {
        self.c.is_none()
    }

    /// The channel's address, for print and %p; 0 for nil.
    pub fn addr(&self) -> usize {
        self.c.as_ref().map(|a| Arc::as_ptr(a) as usize).unwrap_or(0)
    }
}

impl<T> Clone for Chan<T> {
    fn clone(&self) -> Self {
        Chan { c: self.c.clone() }
    }
}

impl<T> Zero for Chan<T> {
    fn zero() -> Self {
        Chan { c: None }
    }
}

impl<T> Default for Chan<T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<T> PartialEq for Chan<T> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.c, &o.c) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<T> crate::iface::GoHash for Chan<T> {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.c.as_ref().map(|a| Arc::as_ptr(a) as usize).unwrap_or(0))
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
        Chan { c: Some(Arc::new(ChanImpl { cap: n as usize, st: UnsafeCell::new(State { buf: VecDeque::new(), closed: false, sendq: VecDeque::new(), recv_waiting: 0 }) })) }
    }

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
                g = sched::wait(g);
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
                sched::notify();
                return;
            }
            // The buffer is full: the send waits in line, and a receive
            // moves the oldest waiting value into the buffer it frees.
        }
        let ticket = TICKET.fetch_add(1, Ordering::Relaxed);
        self.st(&g).unwrap().sendq.push_back((ticket, v));
        sched::notify();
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
            g = sched::wait(g);
        }
    }

    /// Takes a value if one is ready: Some((v, ok)).
    fn try_recv(&self, g: &MutexGuard<'static, World>) -> Option<(T, bool)> {
        let s = self.st(g)?;
        if let Some(v) = s.buf.pop_front() {
            if let Some((_, w)) = s.sendq.pop_front() {
                s.buf.push_back(w);
            }
            sched::notify();
            return Some((v, true));
        }
        if let Some((_, v)) = s.sendq.pop_front() {
            sched::notify();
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
        if let Some(r) = self.try_recv(&g) {
            return r;
        }
        // A waiting receiver makes a select's send on the channel ready:
        // that select must look again. Once, so that two receivers
        // waiting on different channels do not wake each other forever.
        if let Some(s) = self.st(&g) {
            s.recv_waiting += 1;
            sched::notify();
        }
        loop {
            g = sched::wait(g);
            if let Some(r) = self.try_recv(&g) {
                if let Some(s) = self.st(&g) {
                    s.recv_waiting -= 1;
                }
                return r;
            }
        }
    }

    /// `close(ch)`.
    pub fn close(&self) {
        let g = sched::lock();
        let Some(s) = self.st(&g) else {
            drop(g);
            plain_runtime_error("close of nil channel")
        };
        if s.closed {
            drop(g);
            plain_runtime_error("close of closed channel")
        }
        s.closed = true;
        sched::notify();
    }
}

/// One case of a select.
pub trait SelectCase {
    fn ready(&self, g: &MutexGuard<'static, World>) -> bool;
    /// Does the case's operation; returns for a receive whether a value
    /// was received. May wait, for an unbuffered send.
    fn commit(&mut self, g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool);
    fn waiting(&self, g: &MutexGuard<'static, World>, d: isize);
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
    fn commit(&mut self, g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool) {
        let s = self.ch.st(&g).unwrap();
        if s.closed {
            drop(g);
            plain_runtime_error("send on closed channel")
        }
        let v = self.v.take().unwrap();
        if self.ch.cap_() > 0 {
            s.buf.push_back(v);
            sched::notify();
            return (g, false);
        }
        let ticket = TICKET.fetch_add(1, Ordering::Relaxed);
        s.sendq.push_back((ticket, v));
        sched::notify();
        self.ch.await_taken(g, ticket);
        (sched::lock(), false)
    }
    fn waiting(&self, _g: &MutexGuard<'static, World>, _d: isize) {}
}

impl<T: Clone + Zero + Send + 'static> SelectCase for RecvCase<T> {
    fn ready(&self, g: &MutexGuard<'static, World>) -> bool {
        let Some(s) = self.ch.st(g) else { return false };
        !s.buf.is_empty() || !s.sendq.is_empty() || s.closed
    }
    fn commit(&mut self, g: MutexGuard<'static, World>) -> (MutexGuard<'static, World>, bool) {
        let (v, ok) = self.ch.try_recv(&g).unwrap();
        self.v = Some(v);
        (g, ok)
    }
    fn waiting(&self, g: &MutexGuard<'static, World>, d: isize) {
        if let Some(s) = self.ch.st(g) {
            s.recv_waiting = (s.recv_waiting as isize + d) as usize;
        }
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
            sched::notify();
        }
        g = sched::wait(g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A send handed to a waiting receiver is not a deadlock: the
    /// receiver, woken, is no longer waiting while the sender waits for
    /// it to take the value. Counting it as waiting made every such
    /// program die with "all goroutines are asleep".
    #[test]
    fn unbuffered_handoff_is_not_a_deadlock() {
        for _ in 0..200 {
            let c: Chan<bool> = Chan::make(0);
            let c2 = c.clone();
            crate::func::go_spawn(move || c2.send(true));
            assert!(c.recv2().0);
        }
    }
}
