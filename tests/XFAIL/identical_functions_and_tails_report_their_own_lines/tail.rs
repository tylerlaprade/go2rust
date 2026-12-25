use crate::{
    GoAnyTypeMetadata,
    GoCell,
    GoCellGuard,
    GoNilAny,
    GoSlice,
    GoSliceAppendBoxed,
    GoSliceFromSlice,
    GoSliceHeader,
    Vec,
    __go_type_name,
    go_any_type_metadata,
    go_box_any_with_metadata,
    go_cell_check_none_held,
    go_hint_receiver,
    go_hint_receiver_mut,
    go_lookup_embedded_owner,
    go_receiver_ptr,
    go_receiver_ptr_mut,
    go_recover,
    go_register_any_type,
    go_register_any_type_with_elem,
    go_register_any_value_metadata,
    go_register_embedded_owner,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_set_receiver_handle,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
    go_take_receiver_handle,
};

use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
#[derive(Debug, Clone)]
pub struct runtime_Frame {
    pub function: Arc<GoCell<Option<String>>>,
    pub line: Arc<GoCell<Option<i64>>>,
}

impl Default for runtime_Frame {
    fn default() -> Self {
        Self {
            function: Arc::new(GoCell::new(Some(String::new()))),
            line: Arc::new(GoCell::new(Some(0))),
        }
    }
}

impl std::fmt::Display for runtime_Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Frame>")
    }
}


impl runtime_Frame {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_Frames;

impl std::fmt::Display for runtime_Frames {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Frames>")
    }
}


impl runtime_Frames {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn next(&self) -> (Arc<GoCell<Option<runtime_Frame>>>, bool) {
        panic!("runtime_Frames.next bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod runtime {
    use super::*;
    pub fn callers<T0, T1>(_arg0: T0, _arg1: T1) -> i64 {
        panic!("callers bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn callers_frames<T0>(_arg0: T0) -> Arc<GoCell<Option<runtime_Frames>>> {
        panic!("callers_frames bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub trait speaker: std::fmt::Display + Any {
    fn __go_clone_box_speaker(&self) -> Box<dyn speaker + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_speaker(&self, other: &(dyn speaker + Send + Sync)) -> bool;
    fn speak(&self, n: Arc<GoCell<Option<i64>>>);
}

impl Clone for Box<dyn speaker + Send + Sync> {
    fn clone(&self) -> Self {
        speaker::__go_clone_box_speaker(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct dog {
    pub name: Arc<GoCell<Option<String>>>,
}

impl dog {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
        }
    }
}


impl Default for dog {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for dog {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for dog {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct r#box {
    pub dog: Arc<GoCell<Option<dog>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.dog.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            dog: __go_clone_0_0,
        }
    }
}


impl Default for r#box {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(dog::default())));
        Self {
            dog: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.dog.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl dog {
    ///go:noinline
    pub fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        chain(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    }
}

impl speaker for dog {
    fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        dog::speak(self, n)
    }
    fn __go_clone_box_speaker(&self) -> Box<dyn speaker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn speaker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_speaker(&self, other: &(dyn speaker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<dog>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct dogPtr(pub Arc<GoCell<Option<dog>>>);

impl std::fmt::Display for dogPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl speaker for dogPtr {
    fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const dog = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const dog };
        let __recv = unsafe { &*__recv_ptr };
        dog::speak(__recv, n)
    }
    fn __go_clone_box_speaker(&self) -> Box<dyn speaker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn speaker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_speaker(&self, other: &(dyn speaker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<dogPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl r#box {
    pub fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.dog.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.speak(n)
    }
}

impl speaker for r#box {
    fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        r#box::speak(self, n)
    }
    fn __go_clone_box_speaker(&self) -> Box<dyn speaker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn speaker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_speaker(&self, other: &(dyn speaker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<r#box>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct boxPtr(pub Arc<GoCell<Option<r#box>>>);

impl std::fmt::Display for boxPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl speaker for boxPtr {
    fn speak(&self, n: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const r#box = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __recv = unsafe { &*__recv_ptr };
        r#box::speak(__recv, n)
    }
    fn __go_clone_box_speaker(&self) -> Box<dyn speaker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn speaker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_speaker(&self, other: &(dyn speaker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<boxPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

///go:noinline
pub fn chain(skip: Arc<GoCell<Option<i64>>>) {
    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (30) as usize])));
    let mut frames = runtime::callers_frames(Arc::new(GoCell::new(Some({
        let __seq_holder = pcs.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (runtime::callers(2, pcs.clone())) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))));
    loop {
        let (mut f, mut more) = { let __recv = frames.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result };
        if { let __tmp_x = (({ let __len = (*(*f.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 5; __tmp_x > __tmp_y } && { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __s = &((*(*f.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).clone()); let __high = (5) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "main.".to_string(); __tmp_x == __tmp_y } {
        print!("{}{}{}{}", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", ":".to_string()), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", " ".to_string()));
    }
        if !more {
        break
    }
    }
    println!("{}", format!("{}", { let __v = (*skip.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

///go:noinline
pub fn outer(n: Arc<GoCell<Option<i64>>>) {
    middle(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))));
}

///go:noinline
pub fn middle(n: Arc<GoCell<Option<i64>>>) {
    chain(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }))));
}

///go:noinline
pub fn count(n: Arc<GoCell<Option<i64>>>) {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        chain(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return;
    }
    count(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))));
}

///go:noinline
pub fn even(n: Arc<GoCell<Option<i64>>>) -> bool {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        chain(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return true;
    }
    odd(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))))
}

///go:noinline
pub fn odd(n: Arc<GoCell<Option<i64>>>) -> bool {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } {
        return false;
    }
    even(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))))
}

///go:noinline
pub fn say(s: Arc<GoCell<Option<Box<dyn speaker + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>) {
    { let __recv = (*s.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.speak(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
}

///go:noinline
pub fn apply(f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>, n: Arc<GoCell<Option<i64>>>) {
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
        )
    };
}

///go:noinline
pub fn sum(n: Arc<GoCell<Option<i64>>>, acc: Arc<GoCell<Option<i64>>>) -> i64 {
    if { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x < __tmp_y } {
        chain(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        return { let __v = (*acc.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }
    sum(
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }))),
        Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*acc.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y })))
    )
}

pub fn tails(n: Arc<GoCell<Option<i64>>>) {
    outer(Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    count(Arc::new(GoCell::new(Some(3))));
    even(Arc::new(GoCell::new(Some(4))));
    say(
        Arc::new(GoCell::new(Some(Box::new(dog { name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }) as Box<dyn speaker + Send + Sync>))),
        Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
    );
    say(
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(boxPtr({
            let __owner = Arc::new(GoCell::new(Some(r#box { dog: Arc::new(GoCell::new(Some(dog { name: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }))), ..Default::default() })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().dog.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        }.clone())) as Box<dyn speaker + Send + Sync>; __arg_value }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
    );
    apply(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { chain(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))), Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
    apply(
        Arc::new(GoCell::new(Some({ let mut __recv = dog { name: Arc::new(GoCell::new(Some("c".to_string()))), ..Default::default() }; Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { let mut __recv = __recv.clone(); __recv.speak(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))
    );
    println!("{}", format!("{}", sum(Arc::new(GoCell::new(Some(3))), Arc::new(GoCell::new(Some(0))))));
}