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
/// code: here a word that stands for it (Code). The closure follows the
/// object in its allocation (Whole); a closure that holds nothing has an
/// object that is a constant, as gc makes a function literal that
/// captures nothing a static closure.
#[repr(C)]
struct Obj<F: ?Sized> {
    code: *const Code,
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

/// What a function value's first word points to, where gc has the
/// function's code: one for each Rust type that stands for a function in
/// each crate that makes values of it. Go code sees them all as one
/// address for each Go function (address_of).
#[repr(C)]
pub(crate) struct Code {
    mark: [u64; 2],
    what: fn() -> What,
}

const MARK: [u64; 2] = [0x8c5f_1e0b_d3a9_4726, 0x61d8_f7a2_0c4e_b395];

/// The Go function a code word stands for.
#[derive(Clone, Copy)]
pub(crate) enum What {
    /// A declared function, by its Rust item's path, or a closure of the
    /// runtime's own.
    Item(TypeId, &'static str),
    /// A function literal, or a method of a type that depends on type
    /// parameters, which gc writes a literal for: by the path of its
    /// closure and the line it starts at.
    Literal(TypeId, &'static str, u32),
    MethodValue(&'static crate::iface::Type, &'static str),
    MethodExpression(&'static crate::iface::Type, &'static str),
}

pub trait Coded: 'static {
    #[doc(hidden)]
    const CODE: *const Code;
}

struct CodeOf<N>(std::marker::PhantomData<N>);

macro_rules! coded {
    ($([$($generics:tt)*] $name:ty => $what:expr;)*) => {$(
        impl<$($generics)*> CodeOf<$name> {
            const CODE: &'static Code = &Code { mark: MARK, what: || $what };
        }
        impl<$($generics)*> Coded for $name {
            const CODE: *const Code = CodeOf::<$name>::CODE;
        }
    )*};
}

pub struct Itself<C>(std::marker::PhantomData<C>);
pub struct Literal<C, const LINE: u32>(std::marker::PhantomData<C>);
pub struct MethodValue<R, M>(std::marker::PhantomData<(R, M)>);
pub struct MethodExpression<F, M>(std::marker::PhantomData<(F, M)>);

/// The method a method value or method expression names: as frames name
/// it, "(*pkg.T).M", or an interface's by its key's name.
pub trait MethodName: 'static {
    const NAME: &'static str;
}

coded! {
    [C: 'static] Itself<C> => What::Item(TypeId::of::<C>(), std::any::type_name::<C>());
    [C: 'static, const LINE: u32] Literal<C, LINE> => What::Literal(TypeId::of::<C>(), std::any::type_name::<C>(), LINE);
    [R: crate::go::GoType, M: MethodName] MethodValue<R, M> => What::MethodValue(R::go_type(), method_key(M::NAME));
    [F: crate::go::GoType, M: MethodName] MethodExpression<F, M> => What::MethodExpression(F::go_type().sig().params[0], method_key(M::NAME));
}

/// A method's name as its key has it, with its package's path when it is
/// unexported, from the name frames have for it.
fn method_key(name: &'static str) -> &'static str {
    let Some((receiver, method)) = name.strip_prefix('(').and_then(|n| n.rsplit_once(").")) else { return name };
    if method.chars().next().is_some_and(char::is_uppercase) {
        return method;
    }
    let receiver = receiver.trim_start_matches('*');
    let receiver = receiver.split('[').next().unwrap_or(receiver);
    match receiver.rsplit_once('.') {
        Some((package, _)) => crate::lines::kept(format!("{package}.{method}")),
        None => method,
    }
}

/// The addresses Go code has seen functions have, which stay the same
/// for as long as the program runs.
static ADDRESSES: std::sync::Mutex<Addresses> = std::sync::Mutex::new(None);
type Addresses = Option<std::collections::HashMap<Known, usize>>;

#[derive(PartialEq, Eq, Hash)]
pub(crate) enum Known {
    Rust(TypeId),
    MethodValue(TypeId, &'static str),
    MethodExpression(TypeId, &'static str),
}

pub(crate) fn lock_addresses() -> std::sync::MutexGuard<'static, Addresses> {
    ADDRESSES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where the program's constants are, code words among them: the first
/// address and how many can start one. Until it is known, all can.
static CONSTANTS: [std::sync::atomic::AtomicUsize; 2] = [std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(usize::MAX)];

#[inline]
fn may_be_code(address: usize) -> bool {
    use std::sync::atomic::Ordering::Acquire;
    let room = CONSTANTS[1].load(Acquire);
    address.wrapping_sub(CONSTANTS[0].load(Acquire)) < room && (room != usize::MAX || may_be_code_once_known(address))
}

#[cold]
fn may_be_code_once_known(address: usize) -> bool {
    use std::sync::atomic::Ordering::Release;
    let part = crate::platform::constants_around(<Itself<()> as Coded>::CODE as usize);
    let room = part.len().saturating_sub(std::mem::size_of::<Code>() - 1);
    assert!(room != 0, "go2rust: the program's constants are not in its memory");
    CONSTANTS[0].store(part.start, Release);
    CONSTANTS[1].store(room, Release);
    address.wrapping_sub(part.start) < room
}

/// What an unsafe.Pointer Go code reads holds: a function's address when
/// it is a code word.
#[inline]
pub(crate) fn as_go_sees(word: usize) -> usize {
    if may_be_code(word) {
        address_of(word)
    } else {
        word
    }
}

/// The Go function a code word stands for, when it is one.
pub(crate) fn what(code: usize) -> Option<What> {
    if !may_be_code(code) || code % std::mem::align_of::<Code>() != 0 {
        return None;
    }
    let code = code as *const Code;
    // SAFETY: the bytes are in the program's constants, and a Code among
    // them starts with a mark that nothing else has.
    unsafe { ((*code).mark == MARK).then(|| ((*code).what)()) }
}

/// The one address Go code sees a function at, whichever of its code
/// words this is.
pub(crate) fn address_of(code: usize) -> usize {
    let Some(what) = what(code) else { return code };
    let known = match what {
        What::Item(t, _) | What::Literal(t, _, _) => Known::Rust(t),
        What::MethodValue(t, name) => Known::MethodValue(t.rust, name),
        What::MethodExpression(t, name) => Known::MethodExpression(t.rust, name),
    };
    let entry = match what {
        What::MethodExpression(t, name) => crate::abi::expression_of_method(t, name),
        What::Item(..) | What::Literal(..) | What::MethodValue(..) => None,
    };
    *lock_addresses().get_or_insert_with(Default::default).entry(known).or_insert(entry.unwrap_or(code))
}

/// The path of the Rust item a code word stands for.
pub(crate) fn item_of(code: usize) -> Option<&'static str> {
    match what(code)? {
        What::Item(_, path) | What::Literal(_, path, _) => Some(path),
        What::MethodValue(..) | What::MethodExpression(..) => None,
    }
}

/// The entry of the Go function an address stands for (Value.Pointer).
pub(crate) fn entry_at(address: usize) -> Option<crate::lines::GoFrame> {
    if let Some((of, method, _)) = crate::abi::method_of_text(address) {
        return Some(crate::lines::method_expression(of, crate::iface::method_name(method.name)));
    }
    if let Some(stub) = REFLECT_STUBS.iter().position(|s| address != 0 && s.load(std::sync::atomic::Ordering::Relaxed) == address) {
        return crate::lines::reflect_stub(stub);
    }
    match what(address)? {
        What::Item(_, path) => crate::lines::func_of_item(path),
        What::Literal(_, path, line) => crate::lines::literal_at(path, line),
        What::MethodValue(of, method) => Some(crate::lines::method_value(of, method)),
        What::MethodExpression(of, method) => Some(crate::lines::method_expression(of, method)),
    }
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

    pub fn of<C: 'static>(_: C) -> Frame {
        Frame::code(TypeId::of::<C>())
    }

    pub const fn named(id: &'static str) -> Frame {
        Frame::Named(id, [0])
    }

    /// The method an interface value's dynamic type has, by its key's
    /// name.
    pub fn method(t: Option<&'static crate::iface::Type>, name: &'static str) -> Frame {
        t.map_or(Frame::FIRST, |t| Frame::Method(t, crate::iface::bare_method_name(name)))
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

    /// A function literal, by the line it starts at.
    pub fn literal<const LINE: u32, C: 'static>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed::<Literal<C, LINE>>(Frame::code(TypeId::of::<C>()), c)
    }

    /// A function literal that says recover.
    pub fn recovering<const LINE: u32, C: 'static>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed::<Literal<C, LINE>>(Frame::FIRST, c)
    }

    /// A method value, a method expression or a generic function's value
    /// that gc writes a function literal for.
    pub fn literal_for<const LINE: u32, C: 'static>(frame: Frame, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through::<Literal<C, LINE>>(frame, c)
    }

    /// A method value `x.M`: a closure that calls the method on x, its
    /// receiver.
    pub fn method_value<R: crate::go::GoType, M: MethodName, C>(_receiver: R, _method: M, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through::<MethodValue<R, M>>(Frame::named(M::NAME), c)
    }

    /// A method value of an interface value, whose dynamic type is
    /// `dynamic`.
    pub fn interface_method_value<R: crate::go::GoType, M: MethodName, C>(_receiver: R, dynamic: Option<&'static crate::iface::Type>, _method: M, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through::<MethodValue<R, M>>(Frame::method(dynamic, M::NAME), c)
    }

    /// A method expression `T.M`: a closure that calls the method on its
    /// first argument.
    pub fn method_expression<M: MethodName, C>(_method: M, c: C) -> Self
    where
        Self: Framed<C> + crate::go::GoType,
    {
        Self::through::<MethodExpression<Self, M>>(Frame::named(M::NAME), c)
    }

    /// A method expression of an interface type.
    pub fn interface_method_expression<M: MethodName, C>(_method: M, c: C) -> Self
    where
        Self: Framed<C> + crate::go::GoType,
    {
        Self::through::<MethodExpression<Self, M>>(Frame::FIRST, c)
    }

    /// A function reflect made, whose calls reach `frame` first.
    pub fn made<C: 'static>(frame: Frame, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::framed::<Itself<C>>(frame, c)
    }

    /// A method an interface value has, as reflect binds it.
    pub fn any_method<C: 'static>(c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through::<Itself<C>>(Frame::FIRST, c)
    }

    /// A closure that stands for another function value (reflect.MakeFunc
    /// calling it): its calls reach that one's function first.
    pub fn standing_for<C: 'static, G: ?Sized>(other: &Func<G>, c: C) -> Self
    where
        Self: Framed<C>,
    {
        Self::through::<Itself<C>>(other.frame().unwrap_or(Frame::FIRST), c)
    }

    /// The address that stands for the function's code, for %p and
    /// reflect's Value.Pointer, as gc's is the code pointer: one for every
    /// function value of one function. Nil's is 0.
    pub fn addr(&self) -> usize {
        self.f.as_ref().map_or(0, |f| address_of(f.code as usize))
    }
}

pub trait NilCall: 'static {
    fn nil() -> &'static Self;
}

/// A function value made from a closure `C`, whose calls reach `frame`
/// first.
pub trait Framed<C> {
    fn framed<N: Coded>(frame: Frame, c: C) -> Self;
    fn through<N: Coded>(frame: Frame, c: C) -> Self;
}

#[inline]
fn through_method_<R>(call: impl FnOnce() -> R) -> R {
    call()
}

/// The method a method value or method expression names (MethodName).
#[doc(hidden)]
#[macro_export]
macro_rules! method {
    ($name:literal) => {{
        struct Method;
        impl $crate::func::MethodName for Method {
            const NAME: &'static str = $name;
        }
        Method
    }};
}

#[macro_export]
macro_rules! method_value {
    ($receiver:expr, $closure:expr, $name:literal $(,)?) => {
        $crate::Func::method_value($receiver, $crate::method!($name), $closure)
    };
}

#[macro_export]
macro_rules! interface_method_value {
    ($receiver:expr, $closure:expr, $name:literal $(,)?) => {
        $crate::Func::interface_method_value($receiver, $receiver.ty(), $crate::method!($name), $closure)
    };
}

#[macro_export]
macro_rules! method_expression {
    ($closure:expr, $name:literal $(,)?) => {
        $crate::Func::method_expression($crate::method!($name), $closure)
    };
}

#[macro_export]
macro_rules! interface_method_expression {
    ($closure:expr, $name:literal $(,)?) => {
        $crate::Func::interface_method_expression($crate::method!($name), $closure)
    };
}

/// A method value, a method expression or a generic function's value that
/// gc writes a function literal for.
#[macro_export]
macro_rules! literal_for {
    ($frame:expr, $closure:expr $(,)?) => {
        $crate::Func::literal_for::<{ line!() }, _>($frame, $closure)
    };
}

#[macro_export]
macro_rules! func {
    (recovering, $($closure:tt)+) => {
        $crate::Func::recovering::<{ line!() }, _>(#[cfg_attr(windows, inline(never))] $($closure)+)
    };
    ($($closure:tt)+) => {
        $crate::Func::literal::<{ line!() }, _>(#[cfg_attr(windows, inline(never))] $($closure)+)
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
            fn framed<N: Coded>(frame: Frame, c: C) -> Self {
                Self::named_for::<C, N>(frame, c)
            }

            #[allow(non_snake_case)]
            fn through<N: Coded>(frame: Frame, c: C) -> Self {
                Self::named_for::<_, N>(frame, move |$($a: $a),*| through_method_(|| c($($a),*)))
            }
        }
        impl<R $(, $a)*> Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            Self: crate::go::GoType,
        {
            fn named_for<C: Fn($($a),*) -> R + Send + Sync + 'static, N: Coded>(frame: Frame, c: C) -> Self {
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
            fn whole<C: Fn($($a),*) -> R + Send + Sync + 'static, N: Coded>(frame: Frame, c: C) -> Self {
                let f: *const (dyn Fn($($a),*) -> R + Send + Sync) = std::ptr::NonNull::<C>::dangling().as_ptr();
                let w = Gc::new(Whole { obj: Obj { code: N::CODE, sig: <Self as crate::go::GoType>::go_type, frame, f }, c });
                let p = Gc::as_ptr(&w) as *mut Whole<dyn Fn($($a),*) -> R + Send + Sync, C>;
                // SAFETY: the object is new, and nothing else holds it yet;
                // its closure lives as long as it, at a fixed address.
                unsafe {
                    (*p).obj.f = std::ptr::addr_of!((*p).c);
                    Func { f: Some(Gc::from_raw(p as *mut Obj<dyn Fn($($a),*) -> R + Send + Sync>)) }
                }
            }
        }
        impl<C, R $(, $a)*, N: Coded> Constant<dyn Fn($($a),*) -> R + Send + Sync, C, N>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Func<dyn Fn($($a),*) -> R + Send + Sync>: crate::go::GoType,
        {
            /// A closure that holds nothing is called through a pointer
            /// to no memory.
            const F: *const (dyn Fn($($a),*) -> R + Send + Sync) = std::ptr::NonNull::<C>::dangling().as_ptr();
            const CODE: Obj<dyn Fn($($a),*) -> R + Send + Sync> =
                Obj { code: N::CODE, sig: <Func<dyn Fn($($a),*) -> R + Send + Sync> as crate::go::GoType>::go_type, frame: Frame::code(TypeId::of::<C>()), f: Self::F };
            const FIRST: Obj<dyn Fn($($a),*) -> R + Send + Sync> =
                Obj { code: N::CODE, sig: <Func<dyn Fn($($a),*) -> R + Send + Sync> as crate::go::GoType>::go_type, frame: Frame::FIRST, f: Self::F };
        }
        impl<C, R $(, $a)*> From<C> for Func<dyn Fn($($a),*) -> R + Send + Sync>
        where
            C: Fn($($a),*) -> R + Send + Sync + 'static,
            Self: crate::go::GoType,
        {
            fn from(c: C) -> Self {
                Self::framed::<Itself<C>>(Frame::code(TypeId::of::<C>()), c)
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

#[cfg(test)]
mod tests {
    #[test]
    fn the_constants_around_one_hold_every_page_of_it() {
        static PAGES: [u64; 1 << 14] = [7; 1 << 14];
        let around = |word: usize| crate::platform::constants_around(&raw const PAGES[word] as usize);
        let last = PAGES.len() - 1;
        for word in [0, last / 2, last] {
            assert!(around(word).contains(&(&raw const PAGES[0] as usize)));
            assert!(around(word).contains(&(&raw const PAGES[last] as usize)));
        }
    }
}
