//! Function values and goroutines.

use std::sync::Arc;

use crate::mem::Zero;

/// A Go function value of type `F`, a `dyn Fn(..) -> .. + Send + Sync`.
/// Copies share the closure. The zero value is nil: a null first word.
#[repr(transparent)]
pub struct Func<F: ?Sized> {
    f: Option<Arc<F>>,
}

impl<F: ?Sized> Clone for Func<F> {
    fn clone(&self) -> Self {
        Func { f: self.f.clone() }
    }
}

impl<F: ?Sized> Zero for Func<F> {
    fn zero() -> Self {
        Func { f: None }
    }
}

impl<F: ?Sized> PartialEq for Func<F> {
    /// Functions compare only with nil.
    fn eq(&self, o: &Self) -> bool {
        self.f.is_none() && o.f.is_none()
    }
}

impl<F: ?Sized> Func<F> {
    pub fn is_nil(&self) -> bool {
        self.f.is_none()
    }

    /// The closure, to call. Calling nil panics as Go does.
    #[inline]
    pub fn get(&self) -> &F {
        match &self.f {
            Some(f) => f,
            None => crate::panic::nil_deref(),
        }
    }

    /// An address standing for the function, for %p and reflect.
    pub fn addr(&self) -> usize {
        self.f.as_ref().map(|a| Arc::as_ptr(a) as *const u8 as usize).unwrap_or(0)
    }
}

/// A closure or a named function as a Go function value: the closure's
/// signature names the `dyn Fn` type.
macro_rules! from_arity {
    ($($a:ident),*) => {
        impl<C, R $(, $a)*> From<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
        {
            fn from(c: C) -> Self {
                Func { f: Some(Arc::new(c)) }
            }
        }
    };
}
from_arity!();
from_arity!(A1);
from_arity!(A1, A2);
from_arity!(A1, A2, A3);
from_arity!(A1, A2, A3, A4);
from_arity!(A1, A2, A3, A4, A5);
from_arity!(A1, A2, A3, A4, A5, A6);
from_arity!(A1, A2, A3, A4, A5, A6, A7);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13);

/// `go f(...)`: runs `f` on a thread of its own.
pub fn go_spawn(f: impl FnOnce() + Send + 'static) {
    crate::sched::goroutine_started();
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            crate::panic::run_goroutine(f);
            crate::sched::goroutine_finished();
        })
        .expect("go2rust: cannot start a goroutine");
}
