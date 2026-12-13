//! iter's functions declared without a body: gc's runtime.newcoro and
//! runtime.coroswitch, which iter.go's Pull runs a sequence on, over the
//! scheduler's coroutines (crate::sched::Coro). iter itself is translated
//! from its source; its coro type is a handle the runtime hands out, a
//! pointer to the coroutine.

use crate::func::Func;
use crate::mem::Ptr;
use crate::sched::Coro;

/// A coroutine that runs `f` with its handle once first switched to.
pub fn newcoro<C: 'static>(f: Func<dyn Fn(Ptr<C>) + Send + Sync>) -> Ptr<C> {
    let c = crate::sched::new_coro(move |c| f.get()(handle(c)));
    handle(c)
}

/// Switches to the side blocked on `c`, blocking this one on it.
pub fn coroswitch<C>(c: Ptr<C>) {
    // SAFETY: newcoro made the handle, and the coroutine is collected
    // only with the last handle.
    crate::sched::coroswitch(unsafe { &*(c.raw() as *const Coro) })
}

fn handle<C>(c: &'static Coro) -> Ptr<C> {
    Ptr::from_raw(c as *const Coro as *mut C)
}
