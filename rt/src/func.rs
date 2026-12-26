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

/// A function value's object. Its first word is where Go keeps the
/// code: here an address that stands for the closure's code, one per Rust
/// closure type (code_of), so every function value of one named function
/// holds the same. The closure follows the object in its allocation
/// (Whole); a closure that holds nothing has an object that is a
/// constant, as gc makes a function literal that captures nothing a
/// static closure.
#[repr(C)]
struct Obj<F: ?Sized> {
    code: CodeOf,
    /// The function type of the value's signature, for reflect's calls
    /// through the runtime (crate::reflect_call), which have only the
    /// object.
    sig: fn() -> &'static crate::iface::Type,
    /// The function its calls reach first.
    frame: Frame,
    /// The closure: the Whole's, or a closure that holds nothing, which
    /// needs no memory.
    f: *const F,
}

/// The function a function value's calls reach first, read from its
/// object.
///
/// # Safety
///
/// `obj` is a function value's object.
pub(crate) unsafe fn object_frame(obj: *const u8) -> Frame {
    *(obj.add(std::mem::offset_of!(Obj<dyn Fn() + Send + Sync>, frame)) as *const Frame)
}

/// A function value's object with its closure, in one allocation.
#[repr(C)]
struct Whole<F: ?Sized, C> {
    obj: Obj<F>,
    c: C,
}

/// The objects of function values of a closure type `C` that holds
/// nothing, of signature `F`: by the function their calls reach first.
struct Constant<F: ?Sized, C, N>(std::marker::PhantomData<(*const F, C, N)>);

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
static CODES: std::sync::Mutex<Codes> = std::sync::Mutex::new(None);
type Codes = Option<std::collections::HashMap<usize, &'static str>>;

pub(crate) fn lock_codes() -> std::sync::MutexGuard<'static, Codes> {
    CODES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Records a function value's code address, as Go code sees it, with
/// what it stands for.
pub(crate) fn note_code(addr: usize) {
    if addr == 0 {
        return;
    }
    // SAFETY: a function value's code word is a code_of instance.
    let name = unsafe { std::mem::transmute::<usize, CodeOf>(addr) }().1;
    lock_codes().get_or_insert_with(Default::default).insert(addr, name);
}

/// The Rust type a code address that Go code has seen stands for.
pub(crate) fn code_name(addr: usize) -> Option<&'static str> {
    lock_codes().as_ref()?.get(&addr).copied()
}

/// The function a func value's call reaches first, for recover: a deferred
/// call of a func value arms its panic for that function only
/// (gort::panic::deferred_func), as Go's recover stops a panic only in the
/// deferred function's own call.
#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Frame {
    /// The closure's own code, by the Rust type of the closure or of the
    /// named function: a function literal that does not say recover takes
    /// no panic, and a named function's entry check names its own type.
    Code(TypeId, Zeroed<1>),
    /// A method value's method, or a function literal that says recover:
    /// the first function the call reaches that checks takes the panic.
    /// That is the method, or the literal itself, first thing.
    First(Zeroed<3>),
    Method(&'static crate::iface::Type, &'static str),
    Named(&'static str, Zeroed<1>),
}

type Zeroed<const WORDS: usize> = [usize; WORDS];

const _EVERY_FRAME_FILLS_ITS_WORDS: () = {
    let words = std::mem::size_of::<Frame>();
    let tag = std::mem::size_of::<usize>();
    assert!(words == tag + std::mem::size_of::<TypeId>() + std::mem::size_of::<Zeroed<1>>());
    assert!(words == tag + std::mem::size_of::<Zeroed<3>>());
    assert!(words == tag + std::mem::size_of::<&'static crate::iface::Type>() + std::mem::size_of::<&'static str>());
    assert!(words == tag + std::mem::size_of::<&'static str>() + std::mem::size_of::<Zeroed<1>>());
};

impl Frame {
    pub const FIRST: Frame = Frame::First([0; 3]);

    pub const fn code(t: TypeId) -> Frame {
        Frame::Code(t, [0])
    }

    pub const fn named(id: &'static str) -> Frame {
        Frame::Named(id, [0])
    }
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

/// The code words of reflect's stubs as internal/abi.FuncPCABI0 and
/// FuncPCABIInternal gave them out (crate::native::internal_abi):
/// makeFuncStub's, which starts a function reflect.MakeFunc made,
/// methodValueCall's, which starts a method value reflect made, and
/// embeddedIfaceMethStub's, the method of a struct reflect made that an
/// embedded interface has. An object that starts with one of the first
/// two is reflect's, not one of
/// the runtime's; the runtime makes a function value of its own for it
/// (crate::native::reflect::real_object). 0 until given out.
pub static REFLECT_STUBS: [std::sync::atomic::AtomicUsize; 3] = [const { std::sync::atomic::AtomicUsize::new(0) }; 3];

impl<F: ?Sized> Func<F> {
    pub fn is_nil(&self) -> bool {
        self.f.is_none()
    }

    /// The value's object: its own, or for an object reflect made, the
    /// runtime's object that stands for it.
    #[inline]
    fn object(&self) -> Option<&Obj<F>> {
        let b = self.f.as_ref()?;
        let code = b.code as usize;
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
    pub fn get(&self) -> &F
    where
        F: NilCall,
    {
        match self.object() {
            // SAFETY: f is the object's closure, as long-lived as it.
            Some(b) => unsafe { &*b.f },
            None => F::nil(),
        }
    }

    /// The function a call reaches first; nil's call reaches none.
    pub fn frame(&self) -> Option<Frame> {
        self.object().map(|b| b.frame)
    }

    /// A function literal that says recover.
    pub fn recovering<C>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed(Frame::FIRST, c)
    }

    /// A method value or method expression: a closure that calls the
    /// method.
    pub fn any_method<C>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through(Frame::FIRST, c)
    }

    pub fn method<C>(id: &'static str, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through(Frame::named(id), c)
    }

    pub fn interface_method<C>(t: Option<&'static crate::iface::Type>, name: &'static str, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through(t.map_or(Frame::FIRST, |t| Frame::Method(t, name)), c)
    }

    /// A closure that stands for another function value (reflect.MakeFunc
    /// calling it): its calls reach that one's function first.
    pub fn standing_for<C, G: ?Sized>(other: &Func<G>, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through(other.frame().unwrap_or(Frame::FIRST), c)
    }

    /// The address that stands for the function's code, for %p and
    /// reflect's Value.Pointer, as gc's is the code pointer: one for every
    /// function value of one function. Nil's is 0.
    pub fn addr(&self) -> usize {
        let a = self.f.as_ref().map(|a| a.code as usize).unwrap_or(0);
        note_code(a);
        a
    }
}

pub trait NilCall: 'static {
    fn nil() -> &'static Self;
}

/// A function value made from a closure `C`, whose calls reach `frame`
/// first.
pub trait Framed<C> {
    fn framed(frame: Frame, c: C) -> Self;
    fn through(frame: Frame, c: C) -> Self;
}

#[inline]
fn through_method_<R>(call: impl FnOnce() -> R) -> R {
    call()
}

#[macro_export]
macro_rules! func {
    ($constructor:ident, $($closure:tt)+) => {
        $crate::Func::$constructor(#[cfg_attr(windows, inline(never))] $($closure)+)
    };
    ($($closure:tt)+) => {
        $crate::func!(from, $($closure)+)
    };
}

/// A closure or a named function as a Go function value: the closure's
/// signature names the `dyn Fn` type. Its calls reach its own code.
macro_rules! from_arity {
    ($($a:ident),*) => {
        impl<R: 'static $(, $a: 'static)*> NilCall for dyn Fn($($a),*) -> R + Send + Sync {
            #[inline]
            fn nil() -> &'static Self {
                &|$(_: $a),*| -> R { crate::panic::nil_deref() }
            }
        }
        impl<C, R $(, $a)*> Framed<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Self: crate::go::GoType,
        {
            fn framed(frame: Frame, c: C) -> Self {
                Self::named_for::<C, C>(frame, c)
            }

            #[allow(non_snake_case)]
            fn through(frame: Frame, c: C) -> Self {
                Self::named_for::<_, C>(frame, move |$($a: $a),*| through_method_(|| c($($a),*)))
            }
        }
        impl<R $(, $a)*> Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            Self: crate::go::GoType,
        {
            fn named_for<C: Fn($($a),*) -> R + Send + Sync + 'static, N: 'static>(frame: Frame, c: C) -> Self {
                if std::mem::size_of::<C>() == 0 && !std::mem::needs_drop::<C>() {
                    let obj: &'static Obj<dyn Fn($($a),*) -> R + Send + Sync> = match frame {
                        Frame::First(_) => &Constant::<dyn Fn($($a),*) -> R + Send + Sync, C, N>::FIRST,
                        Frame::Code(t, _) if t == TypeId::of::<C>() => &Constant::<dyn Fn($($a),*) -> R + Send + Sync, C, N>::CODE,
                        _ => return Self::whole::<C, N>(frame, c),
                    };
                    std::mem::forget(c);
                    // SAFETY: the object is a constant, never written; a
                    // Gc of it is only read.
                    return Func { f: Some(unsafe { Gc::from_raw(obj as *const _ as *mut _) }) };
                }
                Self::whole::<C, N>(frame, c)
            }

            /// A function value whose object holds its closure.
            fn whole<C: Fn($($a),*) -> R + Send + Sync + 'static, N: 'static>(frame: Frame, c: C) -> Self {
                let f: *const (dyn Fn($($a),*) -> R + Send + Sync) = std::ptr::NonNull::<C>::dangling().as_ptr();
                let w = Gc::new(Whole { obj: Obj { code: code_of::<N>, sig: <Self as crate::go::GoType>::go_type, frame, f }, c });
                let p = Gc::as_ptr(&w) as *mut Whole<dyn Fn($($a),*) -> R + Send + Sync, C>;
                // SAFETY: the object is new, and nothing else holds it yet;
                // its closure lives as long as it, at a fixed address.
                unsafe {
                    (*p).obj.f = std::ptr::addr_of!((*p).c);
                    Func { f: Some(Gc::from_raw(p as *mut Obj<dyn Fn($($a),*) -> R + Send + Sync>)) }
                }
            }
        }
        impl<C, R $(, $a)*, N: 'static> Constant<dyn Fn($($a),*) -> R + Send + Sync, C, N>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Func<dyn Fn($($a),*) -> R + Send + Sync>: crate::go::GoType,
        {
            /// A closure that holds nothing is called through a pointer
            /// to no memory.
            const F: *const (dyn Fn($($a),*) -> R + Send + Sync) = std::ptr::NonNull::<C>::dangling().as_ptr();
            const CODE: Obj<dyn Fn($($a),*) -> R + Send + Sync> =
                Obj { code: code_of::<N>, sig: <Func<dyn Fn($($a),*) -> R + Send + Sync> as crate::go::GoType>::go_type, frame: Frame::code(TypeId::of::<C>()), f: Self::F };
            const FIRST: Obj<dyn Fn($($a),*) -> R + Send + Sync> =
                Obj { code: code_of::<N>, sig: <Func<dyn Fn($($a),*) -> R + Send + Sync> as crate::go::GoType>::go_type, frame: Frame::FIRST, f: Self::F };
        }
        impl<C, R $(, $a)*> From<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Self: crate::go::GoType,
        {
            fn from(c: C) -> Self {
                Self::framed(Frame::code(TypeId::of::<C>()), c)
            }
        }
    };
}
// Go puts no limit on a function's parameters; the runtime describes
// functions of up to 32.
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
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30, A31);
from_arity!(A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13, A14, A15, A16, A17, A18, A19, A20, A21, A22, A23, A24, A25, A26, A27, A28, A29, A30, A31, A32);

/// `go f(...)`: runs `f` on a goroutine of its own.
#[track_caller]
pub fn go_spawn(f: impl FnOnce() + Send + 'static) {
    crate::sched::spawn(f)
}
