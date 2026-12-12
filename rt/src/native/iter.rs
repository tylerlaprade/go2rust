//! iter: the sequence types, and Pull, which runs a sequence as a
//! coroutine: here, a goroutine that hands values over one at a time.

use crate::func::Func;
use crate::mem::Zero;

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
pub fn Pull<V: Clone + Zero + Send + Sync + 'static>(seq: Seq<V>) -> (Func<dyn Fn() -> (V, bool) + Send + Sync>, Func<dyn Fn() + Send + Sync>) {
    let pull = crate::native::coro::Pull::start(move |y: crate::native::coro::Yield<(V, ())>| {
        seq.0.get()(Func::from(move |v: V| y.call((v, ()))));
    });
    let p2 = pull.clone();
    let next = Func::from(move || {
        let (kv, ok) = pull.next();
        (kv.map(|(v, _)| v).unwrap_or_else(V::zero), ok)
    });
    let stop = Func::from(move || p2.stop());
    (next, stop)
}

/// iter.Pull2.
pub fn Pull2<K: Clone + Zero + Send + Sync + 'static, V: Clone + Zero + Send + Sync + 'static>(seq: Seq2<K, V>) -> (Func<dyn Fn() -> (K, V, bool) + Send + Sync>, Func<dyn Fn() + Send + Sync>) {
    let pull = crate::native::coro::Pull::start(move |y: crate::native::coro::Yield<(K, V)>| {
        seq.0.get()(Func::from(move |k: K, v: V| y.call((k, v))));
    });
    let p2 = pull.clone();
    let next = Func::from(move || {
        let (kv, ok) = pull.next();
        match kv {
            Some((k, v)) => (k, v, ok),
            None => (K::zero(), V::zero(), false),
        }
    });
    let stop = Func::from(move || p2.stop());
    (next, stop)
}
