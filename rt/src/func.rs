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
    /// The function type of the value's signature, for reflect's calls
    /// through the runtime (crate::reflect_call), which have only the
    /// object.
    sig: fn() -> &'static crate::iface::Type,
    body: Box<Body<F>>,
}

/// A function of its own for each closure type `C`, whose address stands
/// for `C`'s code. It returns `C`'s TypeId, so that no two are the same
/// code and none is folded into another, and its name, which for a
/// function item is the function's path (runtime.FuncForPC).
fn code_of<C: 'static>() -> (TypeId, &'static str) {
    (TypeId::of::<C>(), std::any::type_name::<C>())
}

type CodeOf = fn() -> (TypeId, &'static str);

/// The code addresses Go code has seen (Value.Pointer, %p), and the names
/// of the closure types they stand for: FuncForPC looks an address up
/// here, since an address it is given may be anything.
static CODES: std::sync::Mutex<Option<std::collections::HashMap<usize, &'static str>>> = std::sync::Mutex::new(None);

/// Records a function value's code address, as Go code sees it, with
/// what it stands for.
pub(crate) fn note_code(addr: usize) {
    if addr == 0 {
        return;
    }
    // SAFETY: a function value's code word is a code_of instance.
    let name = unsafe { std::mem::transmute::<usize, CodeOf>(addr) }().1;
    CODES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(addr, name);
}

/// The Rust type a code address that Go code has seen stands for.
pub(crate) fn code_name(addr: usize) -> Option<&'static str> {
    CODES.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&addr).copied()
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

/// The code words of reflect's stubs as internal/abi.FuncPCABI0 gave
/// them out (crate::native::internal_abi): makeFuncStub's, which starts a
/// function reflect.MakeFunc made, and methodValueCall's, which starts a
/// method value reflect made. Such an object is reflect's, not one of
/// the runtime's; the runtime makes a function value of its own for it
/// (crate::native::reflect::real_object). 0 until given out.
pub static REFLECT_STUBS: [std::sync::atomic::AtomicUsize; 2] = [std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0)];

impl<F: ?Sized> Func<F> {
    pub fn is_nil(&self) -> bool {
        self.f.is_none()
    }

    /// The value's object: its own, or for an object reflect made, the
    /// runtime's object that stands for it.
    #[inline]
    fn object(&self) -> Option<&Obj<F>> {
        let b = self.f.as_ref()?;
        let code = b.code;
        use std::sync::atomic::Ordering::Relaxed;
        // An odd code word may be a method expression's entry
        // (crate::abi::method_of_text), which reflect's Method.Func holds;
        // functions' addresses are even but at the smallest code sizes.
        if (code & 1 != 0 && crate::abi::method_of_text(code).is_some()) || code == REFLECT_STUBS[0].load(Relaxed) || code == REFLECT_STUBS[1].load(Relaxed) {
            let real = crate::native::reflect::real_object(Gc::as_ptr(b) as *const u8);
            // SAFETY: the runtime made that object for this one, of the
            // function type reflect made this one of, which is F.
            return Some(unsafe { &*(real as *const Obj<F>) });
        }
        Some(b)
    }

    /// The closure, to call. Calling nil panics as Go does.
    #[inline]
    pub fn get(&self) -> &F {
        match self.object() {
            Some(b) => &b.body.f,
            None => crate::panic::nil_deref(),
        }
    }

    /// The function a call reaches first; nil's call reaches none.
    pub fn frame(&self) -> Option<Frame> {
        self.object().map(|b| b.body.frame)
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
        let a = self.f.as_ref().map(|a| a.code).unwrap_or(0);
        note_code(a);
        a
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
            Self: crate::go::GoType,
        {
            fn framed(frame: Frame, c: C) -> Self {
                let body: Box<Body<dyn Fn($($a),*) -> R + Send + Sync>> = Box::new(Body { frame, f: c });
                Func { f: Some(Gc::new(Obj { code: code_of::<C> as CodeOf as usize, sig: <Self as crate::go::GoType>::go_type, body })) }
            }
        }
        impl<C, R $(, $a)*> From<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Self: crate::go::GoType,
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
