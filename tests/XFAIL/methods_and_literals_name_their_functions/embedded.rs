use go2rust_stdlib_stubs::*;

use crate::{
    GoFuncValue,
    GoMutex,
    GoReflectBoolGetter,
    GoReflectBoolSetter,
    GoReflectField,
    GoReflectStructTag,
    GoReflectType,
    GoReflectValue,
    format_slice,
    format_slice_values,
    format_slice_wrapped,
    go_any_clone,
    go_any_try_clone,
    go_recover,
    go_reflect_tag_get,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
};

use crate::{getter, name};

use std::any::Any;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug, Clone)]
pub struct inner {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl inner {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for inner {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for inner {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait reader: std::fmt::Display + Any {
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn reader + Send + Sync> {
    fn clone(&self) -> Self {
        reader::__go_clone_box_reader(self.as_ref())
    }
}

#[derive(Clone)]
pub struct readerAsAnonymousInterface1(pub Box<dyn reader + Send + Sync>);

impl std::fmt::Display for readerAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for readerAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn reader + Send + Sync>>()) {
            return (*self.0).__go_eq_reader(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct readerAsgetter(pub Box<dyn reader + Send + Sync>);

impl std::fmt::Display for readerAsgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for readerAsgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn reader + Send + Sync>>()) {
            return (*self.0).__go_eq_reader(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait wider: reader + std::fmt::Display + Any {
    fn __go_clone_box_wider(&self) -> Box<dyn wider + Send + Sync>;
    fn __go_eq_wider(&self, other: &(dyn wider + Send + Sync)) -> bool;
    fn set(&mut self, __arg0: Arc<GoCell<Option<i64>>>);
}

impl Clone for Box<dyn wider + Send + Sync> {
    fn clone(&self) -> Self {
        wider::__go_clone_box_wider(self.as_ref())
    }
}

impl reader for Box<dyn wider + Send + Sync> {
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        reader::__go_eq_reader(&(**self), other)
    }
    fn get(&self) -> i64 {
        (**self).get()
    }
}

#[derive(Clone)]
pub struct widerAsAnonymousInterface1(pub Box<dyn wider + Send + Sync>);

impl std::fmt::Display for widerAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for widerAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn wider + Send + Sync>>()) {
            return (*self.0).__go_eq_wider(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct widerAsgetter(pub Box<dyn wider + Send + Sync>);

impl std::fmt::Display for widerAsgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for widerAsgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn wider + Send + Sync>>()) {
            return (*self.0).__go_eq_wider(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone, Default)]
pub struct holds {
    pub reader: Arc<GoCell<Option<Box<dyn reader + Send + Sync>>>>,
}

impl holds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.reader.clone();
        Self {
            reader: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for holds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.reader.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct deep {
    pub holds: Arc<GoCell<Option<holds>>>,
}

impl deep {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.holds.clone();
        Self {
            holds: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for deep {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.holds.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct both__string {
    pub a: Arc<GoCell<Option<String>>>,
    pub b: Arc<GoCell<Option<String>>>,
}

impl both__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for both__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for both__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct both__int {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}

impl both__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for both__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for both__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct both__inner {
    pub a: Arc<GoCell<Option<inner>>>,
    pub b: Arc<GoCell<Option<inner>>>,
}

impl both__inner {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for both__inner {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(inner::default())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(inner::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for both__inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct two {
    pub both__string: Arc<GoCell<Option<both__string>>>,
}

impl two {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.both__string.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            both__string: __go_clone_0_0,
        }
    }
}


impl Default for two {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(both__string::default())));
        Self {
            both__string: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for two {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.both__string.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct row__int {
    pub both__int: Arc<GoCell<Option<both__int>>>,
}

impl row__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.both__int.clone();
        Self {
            both__int: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for row__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.both__int.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct locked {
    pub mutex: GoMutex,
    pub buffer: Arc<GoCell<Option<bytes::buffer::Buffer>>>,
}

impl locked {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mutex.clone();
        let __go_clone_1_0 = { let __guard = self.buffer.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            mutex: __go_clone_0_0,
            buffer: __go_clone_1_0,
        }
    }
}


impl Default for locked {
    fn default() -> Self {
        let __go_default_0_0 = GoMutex::new();
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            mutex: __go_default_0_0,
            buffer: __go_default_1_0,
        }
    }
}

impl locked {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}

impl std::fmt::Display for locked {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.buffer.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub type alias = Arc<GoCell<Option<inner>>>;


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface1Asgetter(pub Box<dyn AnonymousInterface1 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface1Asgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for AnonymousInterface1Asgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface1 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface1(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct AnonymousInterface1Asreader(pub Box<dyn AnonymousInterface1 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface1Asreader {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl reader for AnonymousInterface1Asreader {
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface1 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface1(__other.as_ref());
        }
        if reader::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to reader from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_reader(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

impl inner {
    pub fn get(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn set(&mut self, n: Arc<GoCell<Option<i64>>>) {
        { let new_val = n.lock().unwrap().as_ref().unwrap().clone(); *self.n.lock().unwrap() = Some(new_val); };
    }
}

impl AnonymousInterface1 for inner {
    fn get(&self) -> i64 {
        inner::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<inner>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct innerPtr(pub Arc<GoCell<Option<inner>>>);

impl std::fmt::Display for innerPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for innerPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const inner = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const inner };
        let __recv = unsafe { &*__recv_ptr };
        inner::get(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<innerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for inner {
    fn get(&self) -> i64 {
        inner::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<inner>() {
            self == __other
        } else {
            false
        }
    }
}

impl getter for innerPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const inner = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const inner };
        let __recv = unsafe { &*__recv_ptr };
        inner::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<innerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl reader for inner {
    fn get(&self) -> i64 {
        inner::get(self)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<inner>() {
            self == __other
        } else {
            false
        }
    }
}

impl reader for innerPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const inner = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const inner };
        let __recv = unsafe { &*__recv_ptr };
        inner::get(__recv)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<innerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wider for inner {
    fn set(&mut self, __arg0: Arc<GoCell<Option<i64>>>) {
        inner::set(self, __arg0)
    }
    fn __go_clone_box_wider(&self) -> Box<dyn wider + Send + Sync> {
        Box::new(self.clone()) as Box<dyn wider + Send + Sync>
    }
    fn __go_eq_wider(&self, other: &(dyn wider + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<inner>() {
            self == __other
        } else {
            false
        }
    }
}

impl wider for innerPtr {
    fn set(&mut self, __arg0: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *mut inner = { let mut __recv_guard = self.0.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut inner };
        let __recv = unsafe { &mut *__recv_ptr };
        inner::set(__recv, __arg0)
    }
    fn __go_clone_box_wider(&self) -> Box<dyn wider + Send + Sync> {
        Box::new(self.clone()) as Box<dyn wider + Send + Sync>
    }
    fn __go_eq_wider(&self, other: &(dyn wider + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<innerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl both__inner {
    pub fn left(&self) -> Arc<GoCell<Option<inner>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.a.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = __selector_guard.as_ref().unwrap().__go_value_clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl both__int {
    pub fn left(&self) -> i64 {
        return (*self.a.lock().unwrap().as_ref().unwrap());
    }
}

impl both__string {
    pub fn left(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.a.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }
}

impl deep {
    pub fn get(&self) -> i64 {
        let embedded = self.holds.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.get()
    }
}

impl AnonymousInterface1 for deep {
    fn get(&self) -> i64 {
        deep::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deep>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct deepPtr(pub Arc<GoCell<Option<deep>>>);

impl std::fmt::Display for deepPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for deepPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const deep = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep };
        let __recv = unsafe { &*__recv_ptr };
        deep::get(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deepPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for deep {
    fn get(&self) -> i64 {
        deep::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deep>() {
            false
        } else {
            false
        }
    }
}

impl getter for deepPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const deep = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep };
        let __recv = unsafe { &*__recv_ptr };
        deep::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deepPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl reader for deep {
    fn get(&self) -> i64 {
        deep::get(self)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deep>() {
            false
        } else {
            false
        }
    }
}

impl reader for deepPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const deep = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep };
        let __recv = unsafe { &*__recv_ptr };
        deep::get(__recv)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deepPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl holds {
    pub fn get(&self) -> i64 {
        let embedded = self.reader.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.get()
    }
}

impl AnonymousInterface1 for holds {
    fn get(&self) -> i64 {
        holds::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct holdsPtr(pub Arc<GoCell<Option<holds>>>);

impl std::fmt::Display for holdsPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for holdsPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::get(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for holds {
    fn get(&self) -> i64 {
        holds::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl getter for holdsPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl reader for holds {
    fn get(&self) -> i64 {
        holds::get(self)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holds>() {
            false
        } else {
            false
        }
    }
}

impl reader for holdsPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const holds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const holds };
        let __recv = unsafe { &*__recv_ptr };
        holds::get(__recv)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<holdsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl locked {
    pub fn available(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available()
    }

    pub fn available_buffer(&self) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available_buffer()
    }

    pub fn bytes(&self) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.bytes()
    }

    pub fn cap(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cap()
    }

    pub fn grow(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.grow(_arg0)
    }

    pub fn len(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.len()
    }

    pub fn next(&self, _arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.next(_arg0)
    }

    pub fn peek(&self, _arg0: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.peek(_arg0)
    }

    pub fn read(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read(_arg0)
    }

    pub fn read_byte(&self) -> (u8, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_byte()
    }

    pub fn read_bytes(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_bytes(_arg0)
    }

    pub fn read_from(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_from(_arg0)
    }

    pub fn read_rune(&self) -> (i32, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_rune()
    }

    pub fn read_string(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_string(_arg0)
    }

    pub fn reset(&self) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.reset()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn truncate(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.truncate(_arg0)
    }

    pub fn unread_byte(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_byte()
    }

    pub fn unread_rune(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_rune()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }

    pub fn write_to(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_to(_arg0)
    }
}

impl row__int {
    pub fn left(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.both__int.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.left()
    }
}

impl two {
    pub fn left(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.both__string.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.left()
    }
}

pub fn embedded_in__inner(v: Arc<GoCell<Option<inner>>>) {
    name(Arc::new(GoCell::new(Some("T.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<inner>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<inner>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("v.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("both[T].left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<both__inner>>>
        | -> Arc<GoCell<Option<inner>>> {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *const both__inner = {
                    let __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_ref().unwrap() as *const both__inner
                };
                let __result = unsafe { &*__recv_ptr }.left();
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<both__inner>>>) -> Arc<GoCell<Option<inner>>> + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn embedded() {
    let mut i = Arc::new(GoCell::new(Some(inner { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
    let mut h = Arc::new(GoCell::new(Some(holds { reader: Arc::new(GoCell::new(Some(Box::new((*i.lock().unwrap().as_ref().unwrap()).__go_value_clone()) as Box<dyn reader + Send + Sync>))), ..Default::default() })));
    let mut d = Arc::new(GoCell::new(Some(deep { holds: h.clone().clone(), ..Default::default() })));
    let mut w: Arc<GoCell<Option<Box<dyn wider + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(innerPtr(i.clone().clone())) as Box<dyn wider + Send + Sync>)));
    let mut r: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(bytes::buffer::BufferPtr(Arc::new(GoCell::new(Some(bytes::buffer::Buffer { ..Default::default() }))).clone())) as Box<dyn io::r#mod::Reader + Send + Sync>)));
    let mut e: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = { let __err_source = { let __field = io::EOF.clone(); __field }; let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) };
    name(Arc::new(GoCell::new(Some("holds.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<holds>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<holds>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("(*holds).get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<holds>>>
        | -> i64 {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *const holds = {
                    let __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_ref().unwrap() as *const holds
                };
                let __result = unsafe { &*__recv_ptr }.get();
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<holds>>>) -> i64 + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("deep.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<deep>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<deep>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("h.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("d.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*d.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("wider.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn wider + Send + Sync>>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn wider + Send + Sync>>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("w.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("w.set".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { let mut __recv = __recv.clone(); __recv.set(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("io.Reader.Read".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>, __arg1: Arc<GoCell<Option<Vec<u8>>>>| -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_mut().unwrap()).read(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>, Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("r.Read".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<Vec<u8>>>>| -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) { let mut __recv = __recv.clone(); __recv.read(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("error.Error".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).error(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("e.Error".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.error() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("two.left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<two>>>
        | -> Arc<GoCell<Option<String>>> {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *const two = {
                    let __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_ref().unwrap() as *const two
                };
                let __result = unsafe { &*__recv_ptr }.left();
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<two>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("t.left".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = Arc::new(GoCell::new(Some(two::default()))); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut two = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut two }; unsafe { &mut *__recv_ptr }.left() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    name(Arc::new(GoCell::new(Some("row.left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<row__int>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).left(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<row__int>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("l.left".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = row__int {
            both__int: Arc::new(GoCell::new(Some(both__int { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(0))) }))).clone(),
            ..Default::default()
        }; Arc::new(move || -> i64 { let __recv_ptr: *mut row__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut row__int }; unsafe { &mut *__recv_ptr }.left() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    name(Arc::new(GoCell::new(Some("(*both).left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<both__int>>>
        | -> i64 {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *const both__int = {
                    let __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_ref().unwrap() as *const both__int
                };
                let __result = unsafe { &*__recv_ptr }.left();
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<both__int>>>) -> i64 + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("locked.Lock".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<locked>>>
        | {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *mut locked = {
                    let mut __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_mut().unwrap() as *mut locked
                };
                let __result = unsafe { &mut *__recv_ptr }.lock();
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<locked>>>) -> () + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("l.Lock".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = Arc::new(GoCell::new(Some(locked::default()))); Arc::new(move || { let __recv_ptr: *mut locked = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut locked }; unsafe { &mut *__recv_ptr }.lock() }) as Arc<dyn Fn() -> () + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    name(Arc::new(GoCell::new(Some("alias.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<inner>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<inner>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    type local = AnonymousStruct1;
    name(Arc::new(GoCell::new(Some("local.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<local>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<local>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("(*local).set".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<local>>>,
            __arg1: Arc<GoCell<Option<i64>>>
        | {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *mut local = {
                    let mut __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_mut().unwrap() as *mut local
                };
                let __result = unsafe { &mut *__recv_ptr }.set(__arg1);
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<local>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("struct.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<AnonymousStruct1>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<AnonymousStruct1>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("(*struct).set".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<AnonymousStruct1>>>,
            __arg1: Arc<GoCell<Option<i64>>>
        | {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *mut AnonymousStruct1 = {
                    let mut __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_mut().unwrap() as *mut AnonymousStruct1
                };
                let __result = unsafe { &mut *__recv_ptr }.set(__arg1);
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<AnonymousStruct1>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("interface.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    let mut u: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn AnonymousInterface1 + Send + Sync>)));
    name(Arc::new(GoCell::new(Some("u.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*u.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    embedded_in__inner(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))));
    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        type local = AnonymousStruct2;
        name(Arc::new(GoCell::new(Some("second local.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<local>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<local>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub inner: Arc<GoCell<Option<inner>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.inner.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            inner: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn get(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.inner.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.get()
    }

    pub fn set(&mut self, n: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.inner.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.set(n)
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(inner::default())));
        Self {
            inner: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.inner.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct2 {
    pub reader: Arc<GoCell<Option<Box<dyn reader + Send + Sync>>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.reader.clone();
        Self {
            reader: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct2 {
    pub fn get(&self) -> i64 {
        let embedded = self.reader.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.get()
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.reader.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl reader for AnonymousStruct2 {
    fn get(&self) -> i64 {
        let embedded = self.reader.clone();
        let guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_ref().unwrap();
        embedded_ref.get()
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AnonymousStruct2>() {
            false
        } else {
            false
        }
    }
}

impl GoValueClone for inner {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for holds {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for deep {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for both__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for both__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for both__inner {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for two {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for row__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for locked {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
