//! iter: the sequence types, and Pull, which runs a sequence on a
//! coroutine (sched::Coro) as iter.go's Pull does. iter stays here, not
//! translated from source, while the native reflect's Value.Seq returns
//! its Seq; newcoro and coroswitch are the runtime's hooks for iter.go.

use crate::func::Func;
use crate::mem::{Ptr, Zero};
use crate::sched::Coro;
use std::sync::{Arc, Mutex};

/// iter.Seq[V], a named function type: a newtype, as every named type
/// that is not a struct is.
#[repr(transparent)]
pub struct Seq<V>(pub Func<dyn Fn(Func<dyn Fn(V) -> bool + Send + Sync>) + Send + Sync>);

#[repr(transparent)]
pub struct Seq2<K, V>(pub Func<dyn Fn(Func<dyn Fn(K, V) -> bool + Send + Sync>) + Send + Sync>);

impl<V> Copy for Seq<V> {}
impl<K, V> Copy for Seq2<K, V> {}

impl<V> Clone for Seq<V> {
    fn clone(&self) -> Self {
        Seq(self.0.clone())
    }
}
impl<K, V> Clone for Seq2<K, V> {
    fn clone(&self) -> Self {
        Seq2(self.0.clone())
    }
}

impl<V> Zero for Seq<V> {
    fn zero() -> Self {
        Seq(Zero::zero())
    }
}
impl<K, V> Zero for Seq2<K, V> {
    fn zero() -> Self {
        Seq2(Zero::zero())
    }
}
impl<V: 'static> crate::go::GoUnder for Seq<V> {
    type Under = Func<dyn Fn(Func<dyn Fn(V) -> bool + Send + Sync>) + Send + Sync>;
    fn under(self) -> Self::Under {
        self.0
    }
    fn wrap(u: Self::Under) -> Self {
        Seq(u)
    }
    fn under_mut(&mut self) -> &mut Self::Under {
        &mut self.0
    }
}
impl<K: 'static, V: 'static> crate::go::GoUnder for Seq2<K, V> {
    type Under = Func<dyn Fn(Func<dyn Fn(K, V) -> bool + Send + Sync>) + Send + Sync>;
    fn under(self) -> Self::Under {
        self.0
    }
    fn wrap(u: Self::Under) -> Self {
        Seq2(u)
    }
    fn under_mut(&mut self) -> &mut Self::Under {
        &mut self.0
    }
}
impl<V: crate::go::GoType + Send + Sync + 'static> crate::go::GoType for Seq<V> {
    fn go_type() -> &'static crate::iface::Type {
        let name = || format!("iter.Seq[{}]", V::go_type().name);
        crate::go::describe::<Self>(name, "iter", crate::iface::Kind::Func, 8, || vec![], crate::go::Parts::None)
    }
}
impl<K: crate::go::GoType + Send + Sync + 'static, V: crate::go::GoType + Send + Sync + 'static> crate::go::GoType for Seq2<K, V> {
    fn go_type() -> &'static crate::iface::Type {
        let name = || format!("iter.Seq2[{},{}]", K::go_type().name, V::go_type().name);
        crate::go::describe::<Self>(name, "iter", crate::iface::Kind::Func, 8, || vec![], crate::go::Parts::None)
    }
}

/// iter.Pull: next() yields the sequence's values one at a time; stop()
/// ends it early.
pub fn Pull<V: crate::go::GoType + Clone + Zero + Send + Sync + 'static>(seq: Seq<V>) -> (Func<dyn Fn() -> (V, bool) + Send + Sync>, Func<dyn Fn() + Send + Sync>) {
    let pull = Puller::start(move |y: Yield<V>| {
        seq.0.get()(Func::from(move |v: V| y.call(v)));
    });
    let p2 = pull.clone();
    let next = Func::from(move || match pull.next() {
        Some(v) => (v, true),
        None => (V::zero(), false),
    });
    let stop = Func::from(move || p2.stop());
    (next, stop)
}

/// iter.Pull2.
pub fn Pull2<K: crate::go::GoType + Clone + Zero + Send + Sync + 'static, V: crate::go::GoType + Clone + Zero + Send + Sync + 'static>(seq: Seq2<K, V>) -> (Func<dyn Fn() -> (K, V, bool) + Send + Sync>, Func<dyn Fn() + Send + Sync>) {
    let pull = Puller::start(move |y: Yield<(K, V)>| {
        seq.0.get()(Func::from(move |k: K, v: V| y.call((k, v))));
    });
    let p2 = pull.clone();
    let next = Func::from(move || match pull.next() {
        Some((k, v)) => (k, v, true),
        None => (K::zero(), V::zero(), false),
    });
    let stop = Func::from(move || p2.stop());
    (next, stop)
}

/// What iter.go's Pull keeps in the variables its functions share.
struct State<T> {
    /// The value yield handed over, if it handed one.
    v: Option<T>,
    done: bool,
    yield_next: bool,
    /// The sequence's panic or Goexit, which next and stop raise again.
    panicked: Option<Box<dyn std::any::Any + Send>>,
}

/// The puller's side of a sequence running on a coroutine.
pub struct Puller<T> {
    st: Arc<Mutex<State<T>>>,
    c: &'static Coro,
}

impl<T> Clone for Puller<T> {
    fn clone(&self) -> Self {
        Puller { st: self.st.clone(), c: self.c }
    }
}

/// The sequence's yield: hands one value over and waits for the next
/// call of next.
pub struct Yield<T> {
    st: Arc<Mutex<State<T>>>,
    c: &'static Coro,
}

fn lock<T>(st: &Mutex<State<T>>) -> std::sync::MutexGuard<'_, State<T>> {
    st.lock().unwrap_or_else(|e| e.into_inner())
}

fn panic_str(s: &'static str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit(s)))
}

impl<T: Send + 'static> Puller<T> {
    /// A coroutine that runs `body` with a yield once first switched to.
    pub fn start(body: impl FnOnce(Yield<T>) + Send + 'static) -> Puller<T> {
        let st = Arc::new(Mutex::new(State { v: None, done: false, yield_next: false, panicked: None }));
        let shared = st.clone();
        let c = crate::sched::new_coro(move |c| {
            if lock(&shared).done {
                // Stopped before the first next.
                return;
            }
            let y = Yield { st: shared.clone(), c };
            // A panic or Goexit in the sequence ends it; next or stop
            // raises it again.
            let r = crate::panic::catch(move || body(y));
            let mut s = lock(&shared);
            match r {
                Ok(()) => s.v = None,
                Err(p) => s.panicked = Some(p),
            }
            s.done = true;
        });
        Puller { st, c }
    }

    /// The next value, if the sequence yields one.
    pub fn next(&self) -> Option<T> {
        {
            let mut s = lock(&self.st);
            if s.done {
                return None;
            }
            if s.yield_next {
                drop(s);
                panic_str("iter.Pull: next called again reentrantly");
            }
            s.yield_next = true;
        }
        crate::sched::coroswitch(self.c);
        let mut s = lock(&self.st);
        if let Some(p) = s.panicked.take() {
            drop(s);
            std::panic::resume_unwind(p);
        }
        s.v.take()
    }

    /// Ends the sequence: its yield returns false, and it runs to its
    /// end.
    pub fn stop(&self) {
        {
            let mut s = lock(&self.st);
            if s.done {
                return;
            }
            s.done = true;
        }
        crate::sched::coroswitch(self.c);
        let p = lock(&self.st).panicked.take();
        if let Some(p) = p {
            std::panic::resume_unwind(p);
        }
    }
}

impl<T> Yield<T> {
    /// Hands a value to the puller; false once the puller stopped.
    pub fn call(&self, v: T) -> bool {
        {
            let mut s = lock(&self.st);
            if s.done {
                return false;
            }
            if !s.yield_next {
                drop(s);
                panic_str("iter.Pull: yield called again before next");
            }
            s.yield_next = false;
            s.v = Some(v);
        }
        crate::sched::coroswitch(self.c);
        !lock(&self.st).done
    }
}

/// runtime.newcoro, for iter.go: a coroutine that runs `f` with its
/// handle, a pointer to it, once first switched to.
pub fn newcoro<C: 'static>(f: Func<dyn Fn(Ptr<C>) + Send + Sync>) -> Ptr<C> {
    let c = crate::sched::new_coro(move |c| f.get()(handle(c)));
    handle(c)
}

/// runtime.coroswitch, for iter.go.
pub fn coroswitch<C>(c: Ptr<C>) {
    // SAFETY: newcoro made the handle, and the coroutine is collected
    // only with the last handle.
    crate::sched::coroswitch(unsafe { &*(c.raw() as *const Coro) })
}

fn handle<C>(c: &'static Coro) -> Ptr<C> {
    Ptr::from_raw(c as *const Coro as *mut C)
}
