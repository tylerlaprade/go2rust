//! Function values and goroutines.

use std::any::TypeId;
use crate::mem::{Gc, Zero};

/// A Go function value of type `F`, a `dyn Fn(..) -> .. + Send + Sync`:
/// one word, the address of its object, as Go's is. Copies share the
/// closure. The zero value is nil: a null word.
#[repr(transparent)]
pub struct Func<F: ?Sized> {
    f: Option<Gc<Obj<F>>>,
}

/// A function value's object on the collector's heap. Its first word is
/// where Go keeps the code: here an address that stands for the
/// closure's code, one per Rust closure type (code_of), so every function
/// value of one named function holds the same. The closure, a fat
/// pointer, follows.
#[repr(C)]
struct Obj<F: ?Sized> {
    code: usize,
    body: Box<Body<F>>,
}

/// A function of its own for each closure type `C`, whose address stands
/// for `C`'s code. It returns `C`'s TypeId, so that no two are the same
/// code and none is folded into another.
fn code_of<C: 'static>() -> TypeId {
    TypeId::of::<C>()
}

/// A function value's closure, with the function its calls reach first.
struct Body<F: ?Sized> {
    frame: Frame,
    f: F,
}

/// The function a func value's call reaches first, for recover: a deferred
/// call of a func value arms its panic for that function only
/// (gort::panic::deferred_func), as Go's recover stops a panic only in the
/// deferred function's own call.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frame {
    /// The closure's own code, by the Rust type of the closure or of the
    /// named function: a function literal that does not say recover takes
    /// no panic, and a named function's entry check names its own type.
    Code(TypeId),
    /// A method value's method, or a function literal that says recover:
    /// the first function the call reaches that checks takes the panic.
    /// That is the method, or the literal itself, first thing.
    First,
}

impl<F: ?Sized> Clone for Func<F> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<F: ?Sized> Copy for Func<F> {}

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
            Some(b) => &b.body.f,
            None => crate::panic::nil_deref(),
        }
    }

    /// The function a call reaches first; nil's call reaches none.
    pub fn frame(&self) -> Option<Frame> {
        self.f.as_ref().map(|b| b.body.frame)
    }

    /// A function literal that says recover.
    pub fn recovering<C>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed(Frame::First, c)
    }

    /// A method value or method expression: a closure that calls the
    /// method.
    pub fn method<C>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed(Frame::First, c)
    }

    /// A closure that stands for another function value (reflect.MakeFunc
    /// calling it): its calls reach that one's function first.
    pub fn standing_for<C, G: ?Sized>(other: &Func<G>, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed(other.frame().unwrap_or(Frame::First), c)
    }

    /// The address that stands for the function's code, for %p and
    /// reflect's Value.Pointer, as gc's is the code pointer: one for every
    /// function value of one function. Nil's is 0.
    pub fn addr(&self) -> usize {
        self.f.as_ref().map(|a| a.code).unwrap_or(0)
    }
}

/// A function value made from a closure `C`, whose calls reach `frame`
/// first.
pub trait Framed<C> {
    fn framed(frame: Frame, c: C) -> Self;
}

/// A closure or a named function as a Go function value: the closure's
/// signature names the `dyn Fn` type. Its calls reach its own code.
macro_rules! from_arity {
    ($($a:ident),*) => {
        impl<C, R $(, $a)*> Framed<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
        {
            fn framed(frame: Frame, c: C) -> Self {
                let body: Box<Body<dyn Fn($($a),*) -> R + Send + Sync>> = Box::new(Body { frame, f: c });
                Func { f: Some(Gc::new(Obj { code: code_of::<C> as fn() -> TypeId as usize, body })) }
            }
        }
        impl<C, R $(, $a)*> From<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
        {
            fn from(c: C) -> Self {
                Self::framed(Frame::Code(TypeId::of::<C>()), c)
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

/// `go f(...)`: runs `f` on a goroutine of its own.
pub fn go_spawn(f: impl FnOnce() + Send + 'static) {
    crate::sched::spawn(f)
}
